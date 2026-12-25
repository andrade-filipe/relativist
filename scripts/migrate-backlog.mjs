#!/usr/bin/env node
// Backlog migration: reads docs/_archive/backlog/migration-manifest.yaml and
// prints (DRY-RUN, the default) the exact GitHub issue plan.
//
//   node scripts/migrate-backlog.mjs                      dry-run, offline, deterministic
//   node scripts/migrate-backlog.mjs --check-existing     dry-run + read-only `gh issue list` to mark CREATE/SKIP
//   MIGRATE_APPROVED=yes node scripts/migrate-backlog.mjs --apply [--with-types]
//                                                         creates issues; refuses without the env var
//
// Options: --manifest <path>  --repo <owner/name>  (default andrade-filipe/relativist)
// --check-existing and --apply call the GitHub CLI and need its absolute path: GH_BIN="$(command -v gh)"
//
// Idempotency: every body ends with `<!-- src: <src> -->`. Before creating, the
// script lists all issues (any state) and scans their bodies for that marker;
// an existing marker means SKIP. (GitHub search does not reliably index HTML
// comments, so the scan is done locally.) Relationships (sub-issue, blocked
// by) are re-attempted on every apply and a "already exists" answer is fine.
//
// Node >= 20, no npm dependencies. Never run --apply without the maintainer's
// approval of the manifest.

import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, isAbsolute, resolve } from 'node:path';

const KINDS = ['epic', 'sub-issue', 'spike', 'feature'];
const HORIZONS = ['Now', 'Next', 'Later', 'Someday'];
const LABELS = ['needs-triage', 'needs-clarification', 'agent-ready', 'agent-wip', 'agent-blocked', 'human-only', 'security', 'breaking-change', 'good first issue', 'help wanted'];
const TYPE_BY_KIND = { epic: 'Epic', 'sub-issue': 'Task', spike: 'Spike', feature: 'Feature' };

// ---- manifest parsing (YAML subset: `key: <JSON>` lines, `- "<JSON>"` lists) ----

export function parseManifest(text) {
  const items = [];
  let cur = null;
  let listKey = null;
  const lines = text.split('\n');
  for (let n = 0; n < lines.length; n++) {
    const raw = lines[n];
    if (/^\s*(#.*)?$/.test(raw) || raw.trim() === 'items:') continue;
    const fail = (msg) => { throw new Error(`manifest line ${n + 1}: ${msg}: ${raw}`); };
    let m;
    if ((m = raw.match(/^ {2}- src: (.*)$/))) {
      cur = { src: json(m[1], fail) };
      items.push(cur);
      listKey = null;
    } else if ((m = raw.match(/^ {6}- (.*)$/))) {
      if (!cur || !listKey) fail('list item outside a list');
      cur[listKey].push(json(m[1], fail));
    } else if ((m = raw.match(/^ {4}([a-z_]+):\s*$/))) {
      if (!cur) fail('key before first item');
      listKey = m[1];
      cur[listKey] = [];
    } else if ((m = raw.match(/^ {4}([a-z_]+): (.*)$/))) {
      if (!cur) fail('key before first item');
      listKey = null;
      cur[m[1]] = json(m[2], fail);
    } else {
      fail('unrecognised line');
    }
  }
  return items;
}

function json(s, fail) {
  try { return JSON.parse(s); } catch { return fail('value is not valid JSON'); }
}

// ---- validation ----

export function validate(items) {
  const errs = [];
  const bySrc = new Map();
  for (const it of items) {
    if (bySrc.has(it.src)) errs.push(`duplicate src ${it.src}`);
    bySrc.set(it.src, it);
  }
  for (const it of items) {
    const w = `[${it.src}]`;
    if (!KINDS.includes(it.kind)) errs.push(`${w} bad kind ${it.kind}`);
    if (!it.title) errs.push(`${w} missing title`);
    if (!HORIZONS.includes(it.horizon)) errs.push(`${w} bad horizon ${it.horizon}`);
    if (!['migrate', 'drop'].includes(it.decision)) errs.push(`${w} bad decision ${it.decision}`);
    if (it.decision === 'drop' && !it.drop_reason) errs.push(`${w} drop without drop_reason`);
    if (!Array.isArray(it.body_summary) || it.body_summary.length === 0 || it.body_summary.length > 3) errs.push(`${w} body_summary must have 1..3 lines`);
    for (const l of it.labels || []) if (!LABELS.includes(l)) errs.push(`${w} unknown label ${l}`);
    for (const r of [it.parent, ...(it.blocked_by || [])].filter(Boolean)) if (!bySrc.has(r)) errs.push(`${w} dangling reference ${r}`);
    if (it.decision === 'migrate' && it.parent && bySrc.get(it.parent)?.decision !== 'migrate') errs.push(`${w} migrates but its parent is dropped`);
    if (it.decision === 'migrate' && it.kind === 'sub-issue' && !it.parent) errs.push(`${w} sub-issue without parent`);
    if (/<!--|-->/.test(it.src)) errs.push(`${w} src contains a comment delimiter`);
  }
  // cycles among migrated blocked_by
  const state = new Map();
  const visit = (s, path) => {
    if (state.get(s) === 2) return;
    if (state.get(s) === 1) { errs.push(`blocked_by cycle: ${[...path, s].join(' -> ')}`); return; }
    state.set(s, 1);
    for (const b of bySrc.get(s)?.blocked_by || []) if (bySrc.get(b)?.decision === 'migrate') visit(b, [...path, s]);
    state.set(s, 2);
  };
  for (const it of items) if (it.decision === 'migrate') visit(it.src, []);
  return errs;
}

// ---- plan ----

export const marker = (src) => `<!-- src: ${src} -->`;

export function buildBody(it, bySrc) {
  const parts = [...it.body_summary, ''];
  parts.push(`Horizon (proposed): ${it.horizon}`);
  parts.push(`Source (archived, read-only): \`${it.src}\``);
  if (it.parent) parts.push(`Parent: ${bySrc.get(it.parent).title}`);
  const blockers = (it.blocked_by || []).filter((b) => bySrc.get(b)?.decision === 'migrate');
  if (blockers.length) parts.push(`Blocked by: ${blockers.map((b) => bySrc.get(b).title).join('; ')}`);
  parts.push('', marker(it.src));
  return parts.join('\n');
}

// Order: parents and blockers before dependants (stable otherwise).
export function orderForCreate(items) {
  const bySrc = new Map(items.map((i) => [i.src, i]));
  const out = [];
  const seen = new Set();
  const visit = (it) => {
    if (seen.has(it.src) || it.decision !== 'migrate') return;
    seen.add(it.src);
    for (const d of [it.parent, ...(it.blocked_by || [])].filter(Boolean)) visit(bySrc.get(d));
    out.push(it);
  };
  for (const it of items) visit(it);
  return out;
}

function printPlan(items, existing, repo) {
  const bySrc = new Map(items.map((i) => [i.src, i]));
  const ordered = orderForCreate(items);
  const out = [];
  out.push(`DRY-RUN backlog migration plan for ${repo} (nothing is created)`);
  out.push(`manifest entries: ${items.length}  migrate: ${ordered.length}  drop: ${items.length - ordered.length}`);
  out.push(`existing-issue check: ${existing ? `on (${existing.size} marker(s) found)` : 'off (use --check-existing for a read-only check)'}`);
  out.push('');
  ordered.forEach((it, idx) => {
    const status = existing ? (existing.has(it.src) ? 'SKIP (marker already on an issue)' : 'CREATE') : 'CREATE';
    out.push(`[${String(idx + 1).padStart(2, '0')}] ${status}  ${it.kind.toUpperCase()}  ${it.title}`);
    out.push(`     type:       ${TYPE_BY_KIND[it.kind]}`);
    out.push(`     labels:     ${(it.labels || []).join(', ') || '(none)'}`);
    out.push(`     horizon:    ${it.horizon}`);
    out.push(`     parent:     ${it.parent ? bySrc.get(it.parent).title : '(none)'}`);
    const bl = (it.blocked_by || []).filter((b) => bySrc.get(b).decision === 'migrate');
    out.push(`     blocked_by: ${bl.length ? bl.map((b) => bySrc.get(b).title).join(' | ') : '(none)'}`);
    out.push(`     marker:     ${marker(it.src)}`);
    out.push('     body:');
    for (const l of buildBody(it, bySrc).split('\n')) out.push(`       | ${l}`);
    out.push('');
  });
  const dropped = items.filter((i) => i.decision === 'drop');
  out.push(`DROPPED (${dropped.length}), not created:`);
  for (const it of dropped) out.push(`  - ${it.src}\n      ${it.title}\n      reason: ${it.drop_reason}`);
  out.push('');
  const kinds = {};
  for (const it of ordered) kinds[it.kind] = (kinds[it.kind] || 0) + 1;
  out.push(`SUMMARY: would create ${ordered.length} issue(s) (${Object.entries(kinds).map(([k, v]) => `${k}: ${v}`).join(', ')}); ${dropped.length} dropped.`);
  console.log(out.join('\n'));
}

// ---- gh access (read-only except in apply) ----

function gh(args, input) {
  const bin = process.env.GH_BIN || '';
  if (!isAbsolute(bin)) throw new Error('set GH_BIN to the absolute path of the GitHub CLI: GH_BIN="$(command -v gh)"');
  return execFileSync(bin, args, { encoding: 'utf8', input, stdio: ['pipe', 'pipe', 'pipe'] });
}

// Map src -> {number, id} for every issue (any state) whose body carries one of our markers. Only issues opened by the
// repository owner or by the account that runs the script count: anyone can open an issue and paste a marker in it.
export function listExisting(repo) {
  const trusted = [repo.split('/')[0], gh(['api', 'user', '--jq', '.login']).trim()];
  const raw = gh(['issue', 'list', '-R', repo, '--state', 'all', '--limit', '5000', '--json', 'number,body,author']);
  const found = new Map();
  for (const issue of JSON.parse(raw)) {
    if (!trusted.includes(issue.author?.login)) continue;
    for (const m of (issue.body || '').matchAll(/<!-- src: (.+?) -->/g)) found.set(m[1], { number: issue.number });
  }
  return found;
}

function apply(items, repo, withTypes) {
  if (process.env.MIGRATE_APPROVED !== 'yes') {
    console.error('Refusing to apply: set MIGRATE_APPROVED=yes after the maintainer has approved the manifest.');
    process.exit(2);
  }
  const bySrc = new Map(items.map((i) => [i.src, i]));
  const existing = listExisting(repo);
  const created = new Map(); // src -> number
  for (const [src, v] of existing) created.set(src, v.number);
  const dbId = (n) => Number(gh(['api', `repos/${repo}/issues/${n}`, '--jq', '.id']).trim());
  for (const it of orderForCreate(items)) {
    if (created.has(it.src)) { console.log(`skip   #${created.get(it.src)}  ${it.title}`); continue; }
    const payload = { title: it.title, body: buildBody(it, bySrc), labels: it.labels || [] };
    if (withTypes) payload.type = TYPE_BY_KIND[it.kind];
    const res = JSON.parse(gh(['api', '-X', 'POST', `repos/${repo}/issues`, '--input', '-'], JSON.stringify(payload)));
    created.set(it.src, res.number);
    console.log(`create #${res.number}  ${it.title}`);
  }
  const link = (path, field, id) => {
    try { gh(['api', '-X', 'POST', path, '-F', `${field}=${id}`]); return true; } catch (e) {
      // Only "this link exists" is fine; any other refusal (a 422 has many causes) stops the run with its reason.
      const reason = `${e.stdout || ''} ${e.stderr || e.message}`.trim();
      if (!/already|duplicate/i.test(reason)) throw new Error(`cannot link ${path}: ${reason}`);
      console.log(`linked already: ${path} (${reason})`);
      return false;
    }
  };
  for (const it of orderForCreate(items)) {
    const n = created.get(it.src);
    if (it.parent) link(`repos/${repo}/issues/${created.get(it.parent)}/sub_issues`, 'sub_issue_id', dbId(n));
    for (const b of (it.blocked_by || []).filter((x) => bySrc.get(x).decision === 'migrate')) {
      link(`repos/${repo}/issues/${n}/dependencies/blocked_by`, 'issue_id', dbId(created.get(b)));
    }
  }
  console.log(`done: ${created.size} issue(s) now carry a marker`);
}

// ---- main ----

function main() {
  const argv = process.argv.slice(2);
  const opt = (name, dflt) => { const i = argv.indexOf(name); return i >= 0 ? argv[i + 1] : dflt; };
  const here = dirname(fileURLToPath(import.meta.url));
  const manifestPath = resolve(opt('--manifest', resolve(here, '../docs/_archive/backlog/migration-manifest.yaml')));
  const repo = opt('--repo', 'andrade-filipe/relativist');
  const items = parseManifest(readFileSync(manifestPath, 'utf8'));
  const errs = validate(items);
  if (errs.length) { console.error('Manifest invalid:\n  ' + errs.join('\n  ')); process.exit(1); }
  if (argv.includes('--apply')) return apply(items, repo, argv.includes('--with-types'));
  const existing = argv.includes('--check-existing') ? listExisting(repo) : null;
  printPlan(items, existing, repo);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
