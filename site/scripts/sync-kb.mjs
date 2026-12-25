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

// One pass, left to right: code is matched first so that nothing inside it is rewritten.
const TOKEN =
  /(^[ \t]*(`{3,}|~{3,})[\s\S]*?(?:^[ \t]*\2[`~]*[ \t]*$|(?![\s\S])))|((?<!`)(`+)(?!`)(?:(?!\n[ \t]*\n)[\s\S])*?(?<!`)\4(?!`))|\[\[([^\]\n]*)\]\]|(!?)\[((?:`[^`\n]*`|[^\]`])*)\]\(\s*([^)\s]+)((?:\s+"[^"\n]*")?)\s*\)|^([ \t]{0,3}\[[^\]\n]+\]:[ \t]*)(\S+)/gm;

const escapeLabel = (text) => text.replace(/[\\[\]]/g, '\\$&');
const nodeUrl = (id) => `${BASE}${id}/`;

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
      nodes.set(id, { id, file, title: data.title, summary: data.summary, body: match[2] });
    }
  }
  return nodes;
}

// Nodes have no summary field today, so the first sentence of the body stands in.
function describe(node, nodes) {
  if (typeof node.summary === 'string' && node.summary.trim()) return node.summary.trim();
  const lines = [];
  for (const line of node.body.trim().split('\n')) {
    if (/^(```|~~~|\||#)/.test(line)) break;
    if (lines.length && (!line.trim() || /^\s*([-*]|\d+\.) /.test(line))) break;
    lines.push(line.trim().replace(/^([-*]|\d+\.) /, ''));
  }
  const text = lines
    .join(' ')
    .replace(/\[\[([^\]]*)\]\]/g, (_, id) => nodes.get(id)?.title ?? id)
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/^\*\*[^*]+\.\*\*\s*/, '')
    .replace(/\*\*|`/g, '')
    .replace(/(?<![\w*])\*(?!\s)([^*]+)\*(?![\w*])/g, '$1');
  const sentence = text.match(/^.*?[.!?](?=\s+[A-Z(]|$)/)?.[0] ?? text;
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
  const body = node.body.replace(TOKEN, (...m) => {
    const [all, fence, , code, , wiki, bang, label, href, title, refPrefix, refHref] = m;
    if (fence !== undefined || code !== undefined) return all;
    if (wiki !== undefined) {
      const target = context.nodes.get(wiki);
      if (!target) throw new Error(`${node.id}: link to a node that does not exist: [[${wiki}]]`);
      links += 1;
      return `[${escapeLabel(target.title)}](${nodeUrl(wiki)})`;
    }
    const next = rewriteHref(href ?? refHref, node, context, bang === '!');
    if (next === null) return all;
    links += 1;
    return refPrefix !== undefined ? refPrefix + next : `${bang}[${label}](${next}${title})`;
  });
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
