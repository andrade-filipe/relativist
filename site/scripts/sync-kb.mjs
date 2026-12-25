// Turns the knowledge base (docs/kb) into Starlight content. The output is generated
// on every run and git-ignored: edit the nodes, never the copy.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, posix, relative, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parse, stringify } from 'yaml';

export const BASE = '/relativist/';
const REPO_URL = 'https://github.com/andrade-filipe/relativist';
const BRANCH = 'develop';
// Only these folders hold nodes; _templates, _schema and _migration are never published.
export const TYPES = ['concept', 'contract', 'decision', 'guide', 'invariant'];

// The wikilink rules below are a port of xtask/src/kb/links.rs (`cargo xtask kb check`):
// the site must resolve exactly what that check accepts. One difference: here an escaped
// backtick opens no code span.

// Returns [character, run length] when `line` opens a fence.
function fenceOpen(line) {
  const match = line.match(/^ {0,3}(`{3,}|~{3,})(.*)/);
  // A backtick fence's info string cannot contain a backtick (that is a code span).
  if (!match || (match[1][0] === '`' && match[2].includes('`'))) return null;
  return [match[1][0], match[1].length];
}

function fenceClose(line, [char, length]) {
  const match = line.trimEnd().match(/^ {0,3}(`+|~+)$/);
  return Boolean(match) && match[1][0] === char && match[1].length >= length;
}

// Replaces inline code spans (backticks included) with spaces; the length does not change.
function maskCode(text) {
  let out = '';
  let i = 0;
  while (i < text.length) {
    if (text[i] !== '`') {
      const step = text[i] === '\\' ? 2 : 1;
      out += text.slice(i, i + step);
      i += step;
      continue;
    }
    const runs = /`+/g;
    runs.lastIndex = i;
    const open = runs.exec(text)[0];
    // Closing run: exactly the same length.
    let close = runs.exec(text);
    while (close && close[0].length !== open.length) close = runs.exec(text);
    const end = close ? runs.lastIndex : i + open.length;
    out += close ? ' '.repeat(end - i) : open;
    i = end;
  }
  return out;
}

// Calls `prose` on each line outside fences and `fenced` on the others.
function mapLines(body, prose, fenced = (line) => line) {
  let fence = null;
  return body.split('\n').map((line) => {
    if (fence) {
      if (fenceClose(line, fence)) fence = null;
      return fenced(line);
    }
    fence = fenceOpen(line);
    return fence ? fenced(line) : prose(line);
  });
}

// The wikilinks of a line whose code is already masked, as ranges with their parts.
function wikiLinks(line, masked) {
  const found = [];
  let from = 0;
  for (;;) {
    const start = masked.indexOf('[[', from);
    if (start < 0) break;
    const close = masked.indexOf(']]', start + 2);
    if (close < 0) break;
    const inner = masked.slice(start + 2, close);
    if (/[[\]]/.test(inner)) {
      from = start + 1;
      continue;
    }
    from = close + 2;
    const target = inner.split('|')[0].split('#')[0].trim().replace(/\\+$/, '').trim();
    if (!target) continue;
    const raw = line.slice(start + 2, close);
    const bar = inner.indexOf('|');
    const head = bar < 0 ? raw : raw.slice(0, bar);
    const anchor = head.includes('#') ? head.slice(head.indexOf('#') + 1).replace(/\\+$/, '').trim() : '';
    found.push({ start, end: from, target, anchor, label: bar < 0 ? '' : raw.slice(bar + 1).trim() });
  }
  return found;
}

// Independent of the line-by-line pass: reads code spans per Markdown block and table cell,
// and returns the first `[[...]]` still outside code, so that no link is skipped in silence.
function leftover(body) {
  const blocks = [[]];
  const cut = () => blocks.push([]);
  mapLines(
    body,
    (line) => {
      if (/^\s*\|/.test(line)) {
        for (const cell of line.split(/(?<!\\)\|/)) blocks.push([cell]);
        cut();
        return;
      }
      if (!line.trim() || /^\s*([-*+]|\d+[.)]) |^ {0,3}#/.test(line)) cut();
      blocks.at(-1).push(line);
      if (/^ {0,3}#/.test(line)) cut();
    },
    cut,
  );
  for (const block of blocks) {
    const match = maskCode(block.join('\n')).match(/\[\[[\s\S]*?\]\]/);
    if (match) return match[0];
  }
  return null;
}

const escapeLabel = (text) => text.replace(/[\\[\]|]/g, '\\$&');
const nodeUrl = (id) => `${BASE}${id}/`;
// The heading id Starlight gives a heading with this text.
const slug = (text) => text.toLowerCase().replace(/[^\p{L}\p{M}\p{N} _-]/gu, '').replace(/ /g, '-');

function readNodes(kbDir) {
  const nodes = new Map();
  for (const type of TYPES) {
    const dir = join(kbDir, type);
    if (!existsSync(dir)) continue;
    for (const entry of readdirSync(dir, { withFileTypes: true, recursive: true })) {
      if (!entry.isFile() || !entry.name.endsWith('.md')) continue;
      const file = join(entry.parentPath, entry.name);
      const id = relative(kbDir, file).split(sep).join('/').slice(0, -'.md'.length);
      const match = readFileSync(file, 'utf8').match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n([\s\S]*)$/);
      if (!match) throw new Error(`${id}: no frontmatter`);
      const data = parse(match[1]);
      if (typeof data?.title !== 'string' || !data.title.trim()) throw new Error(`${id}: no title`);
      nodes.set(id, {
        id,
        file,
        title: data.title,
        summary: data.summary,
        aliases: data.aliases ?? [],
        body: match[2],
      });
    }
  }
  return nodes;
}

// A wikilink names a node by its id or by one of its aliases.
function findNode(target, nodes) {
  return nodes.get(target) ?? [...nodes.values()].find((node) => node.aliases.includes(target));
}

// Nodes have no summary field today, so the first sentence of the body stands in; for a
// decision, the first sentence of its outcome.
function describe(node, nodes) {
  if (typeof node.summary === 'string' && node.summary.trim()) return node.summary.trim();
  let body = node.body.trim().split('\n');
  if (node.id.startsWith('decision/')) {
    const outcome = body.findIndex((line) => line.startsWith('**Outcome.**'));
    if (outcome >= 0) body = body.slice(outcome);
  }
  const lines = [];
  for (const line of body) {
    if (/^(```|~~~|\||#)/.test(line)) break;
    if (lines.length && (!line.trim() || /^\s*([-*]|\d+\.) /.test(line))) break;
    lines.push(line.trim().replace(/^([-*]|\d+\.) /, ''));
  }
  const text = lines
    .join(' ')
    .replace(/\[\[([^[\]]*)\]\]/g, (all, inner) => {
      const [link] = wikiLinks(all, all);
      return link ? link.label || (findNode(link.target, nodes)?.title ?? link.target) : inner;
    })
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/^\*\*[^*]+\.\*\*\s*/, '')
    // "Option 3." alone only points at the list of options.
    .replace(/^Option \d+\.\s+/, '')
    .replace(/\*\*|`/g, '')
    .replace(/(?<![\w*])\*(?!\s)([^*]+)\*(?![\w*])/g, '$1');
  const sentence = text.match(/^.*?[.!?](?=\s+[A-Z(]|$)/)?.[0] ?? text;
  // A lead-in to a list or a table says nothing on its own.
  if (!sentence || sentence.endsWith(':')) return node.title;
  if (sentence.length <= 200) return sentence;
  return `${sentence.slice(0, 200).replace(/\s+\S*$/, '')}...`;
}

// Returns the new href, or null when the link needs no change.
function rewriteHref(href, node, { kbDir, repoDir, nodes }, isImage) {
  if (/^([a-z][a-z0-9+.-]*:|\/|#)/i.test(href)) return null;
  const [, path, suffix = ''] = href.match(/^([^?#]*)([?#].*)?$/);
  if (!path) return null;
  const target = resolve(dirname(node.file), decodeURIComponent(path));
  const inKb = relative(kbDir, target).split(sep).join('/');
  const id = inKb.replace(/\.md$/, '');
  if (inKb.endsWith('.md') && nodes.has(id)) return nodeUrl(id) + suffix;
  const inRepo = relative(repoDir, target).split(sep).join(posix.sep);
  if (inRepo.startsWith('..') || !existsSync(target)) {
    throw new Error(`${node.id}: link to a file that does not exist: ${href}`);
  }
  const view = statSync(target).isDirectory() ? 'tree' : 'blob';
  return `${REPO_URL}/${view}/${BRANCH}/${encodeURI(inRepo)}${isImage ? '?raw=true' : suffix}`;
}

function rewriteBody(node, context) {
  let links = 0;
  const lines = mapLines(node.body, (line) => {
    let masked = maskCode(line);
    const edits = [];
    for (const { start, end, target, anchor, label } of wikiLinks(line, masked)) {
      const found = findNode(target, context.nodes);
      if (!found) throw new Error(`${node.id}: link to a node that does not exist: [[${target}]]`);
      const url = nodeUrl(found.id) + (anchor ? `#${slug(anchor)}` : '');
      edits.push([start, end, `[${label || escapeLabel(found.title)}](${url})`]);
      masked = masked.slice(0, start) + ' '.repeat(end - start) + masked.slice(end);
    }
    // Inline links and images, then a reference definition (a footnote `[^1]:` is not one).
    const hrefs = [
      ...masked.matchAll(/\]\(\s*([^)\s]+)(?=(?:\s+"[^"]*")?\s*\))/dg),
      ...masked.matchAll(/^ {0,3}\[(?!\^)[^\]]+\]:[ \t]*(\S+)(?=[ \t]*(?:"[^"]*"|'[^']*'|\([^)]*\))?\s*$)/dg),
    ];
    for (const match of hrefs) {
      const [start, end] = match.indices[1];
      const isImage = /!\[[^[\]]*$/.test(masked.slice(0, match.index));
      const next = rewriteHref(line.slice(start, end), node, context, isImage);
      if (next !== null) edits.push([start, end, next]);
    }
    links += edits.length;
    // Right to left, so that the earlier offsets stay valid.
    return edits
      .sort((a, b) => b[0] - a[0])
      .reduce((text, [start, end, next]) => text.slice(0, start) + next + text.slice(end), line);
  });
  const body = lines.join('\n');
  const skipped = leftover(body);
  if (skipped) throw new Error(`${node.id}: a link was left outside code after the conversion: ${skipped}`);
  return { body, links };
}

const page = (data, body) => `---\n${stringify(data)}---\n\n${body.trim()}\n`;

function indexPage(nodes) {
  const sections = TYPES.map((type) => {
    const items = [...nodes.values()]
      .filter((node) => node.id.startsWith(`${type}/`))
      .sort((a, b) => a.id.localeCompare(b.id))
      .map((node) => `- [${escapeLabel(node.title)}](${nodeUrl(node.id)})`);
    return items.length ? `## ${type[0].toUpperCase()}${type.slice(1)}\n\n${items.join('\n')}` : '';
  }).filter(Boolean);
  return page(
    { title: 'Knowledge base', description: 'Why Relativist is built the way it is, and what a change must not break.' },
    sections.join('\n\n'),
  );
}

export function sync({ repoDir, outDir }) {
  const kbDir = join(repoDir, 'docs', 'kb');
  const nodes = readNodes(kbDir);
  if (nodes.size === 0) throw new Error(`no nodes found under ${kbDir}`);

  // Everything is converted before anything is written, so a bad link leaves no partial output.
  let links = 0;
  const pages = [...nodes.values()].map((node) => {
    const result = rewriteBody(node, { kbDir, repoDir, nodes });
    links += result.links;
    return [`${node.id}.md`, page({ title: node.title, description: describe(node, nodes) }, result.body)];
  });
  pages.push(['index.md', indexPage(nodes)]);

  // outDir is generated only: clearing it drops pages of nodes that were renamed or removed.
  rmSync(outDir, { recursive: true, force: true });
  for (const [name, content] of pages) {
    const file = join(outDir, name);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
  }
  return { nodes: nodes.size, links };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const siteDir = resolve(dirname(fileURLToPath(import.meta.url)), '..');
  try {
    const { nodes, links } = sync({ repoDir: resolve(siteDir, '..'), outDir: join(siteDir, 'src', 'content', 'docs') });
    console.log(`kb sync: ${nodes} nodes, ${links} links`);
  } catch (error) {
    console.error(`kb sync failed: ${error.message}`);
    process.exit(1);
  }
}
