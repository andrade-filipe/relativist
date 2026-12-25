import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { parse } from 'yaml';
import { sync } from './sync-kb.mjs';

function repo(t, files) {
  const repoDir = mkdtempSync(join(tmpdir(), 'kb-sync-'));
  t.after(() => rmSync(repoDir, { recursive: true, force: true }));
  mkdirSync(join(repoDir, 'docs', 'kb'), { recursive: true });
  for (const [name, content] of Object.entries(files)) {
    mkdirSync(dirname(join(repoDir, name)), { recursive: true });
    writeFileSync(join(repoDir, name), content);
  }
  return { repoDir, outDir: join(repoDir, 'out') };
}

const node = (title, body) => `---\ntitle: ${JSON.stringify(title)}\nstatus: current\n---\n\n${body}\n`;
const read = (outDir, name) => readFileSync(join(outDir, name), 'utf8');

test('a [[type/slug]] link becomes a site link; code is left alone', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/concept/a.md': node('A', 'See [[invariant/b]], not `[[x/y]]`.\n\n```\n[[x/z]]\n```'),
    'docs/kb/invariant/b.md': node('B [one]', 'Body.'),
    'docs/kb/_templates/concept.md': 'no frontmatter, [[nothing/here]]',
  });
  assert.deepEqual(sync({ repoDir, outDir }), { nodes: 2, links: 1 });
  const a = read(outDir, 'concept/a.md');
  assert.ok(a.includes('See [B \\[one\\]](/relativist/invariant/b/), not `[[x/y]]`.'));
  assert.ok(a.includes('```\n[[x/z]]\n```'));
  assert.ok(!existsSync(join(outDir, '_templates')));
  assert.ok(read(outDir, 'index.md').includes('/relativist/concept/a/'));
});

test('a link to a node that does not exist fails and writes nothing', (t) => {
  const { repoDir, outDir } = repo(t, { 'docs/kb/concept/a.md': node('A', 'See [[invariant/missing]].') });
  assert.throws(() => sync({ repoDir, outDir }), /does not exist: \[\[invariant\/missing\]\]/);
  assert.ok(!existsSync(outDir));
});

test('a knowledge base with no nodes fails', (t) => {
  const { repoDir, outDir } = repo(t, { 'docs/kb/guide/.gitkeep': '' });
  assert.throws(() => sync({ repoDir, outDir }), /no nodes found/);
});

test('the frontmatter keeps the title and takes the description from the body', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/decision/a.md': node('A: "quoted"', '**Context.** The `Net` uses [[decision/b]]. Second sentence.'),
    'docs/kb/decision/b.md': node('Bee', '- First item\n- Second item'),
  });
  sync({ repoDir, outDir });
  const front = (name) => parse(read(outDir, name).split('---\n')[1]);
  assert.deepEqual(front('decision/a.md'), { title: 'A: "quoted"', description: 'The Net uses Bee.' });
  assert.equal(front('decision/b.md').description, 'First item');
});

test('relative links leave the knowledge base for GitHub, and must exist', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/concept/a.md': node('A', '[`lib`](../../../src/lib.rs#L1) [B](b.md) [web](https://example.com)'),
    'docs/kb/concept/b.md': node('B', 'Body.'),
    'src/lib.rs': '',
  });
  assert.equal(sync({ repoDir, outDir }).links, 2);
  const a = read(outDir, 'concept/a.md');
  assert.ok(a.includes('[`lib`](https://github.com/andrade-filipe/relativist/blob/develop/src/lib.rs#L1)'));
  assert.ok(a.includes('[B](/relativist/concept/b/)'));

  writeFileSync(join(repoDir, 'docs/kb/concept/b.md'), node('B', '[gone](../../gone.md)'));
  assert.throws(() => sync({ repoDir, outDir }), /file that does not exist/);
});
