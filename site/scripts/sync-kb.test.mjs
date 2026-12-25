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

const aliased = (title, alias, body) => `---\ntitle: ${title}\naliases: [${alias}]\n---\n\n${body}\n`;

test('every wikilink form of `cargo xtask kb check` is resolved, and a label is kept', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/concept/a.md': node(
      'A',
      [
        '[[concept/b|the label]] [[concept/b#Some section]] [[SPEC-02/R1]] [[SPEC-02/R1|old id]]',
        '',
        '| x | y |',
        '|---|---|',
        '| [[concept/b\\|cell]] | [[concept/b]] |',
      ].join('\n'),
    ),
    'docs/kb/concept/b.md': aliased('Bee', 'SPEC-02/R1', 'Body.'),
  });
  assert.equal(sync({ repoDir, outDir }).links, 6);
  const a = read(outDir, 'concept/a.md');
  assert.ok(
    a.includes(
      '[the label](/relativist/concept/b/) [Bee](/relativist/concept/b/#some-section) ' +
        '[Bee](/relativist/concept/b/) [old id](/relativist/concept/b/)',
    ),
  );
  assert.ok(a.includes('| [cell](/relativist/concept/b/) | [Bee](/relativist/concept/b/) |'));
});

const hidden = {
  'a line that starts with inline ```x``` is not a fence': '```x``` is inline.\n\n[[concept/missing]]',
  'a stray backtick does not pair across list items': '- a ` tick\n- [[concept/missing]]\n- another ` tick',
  'a stray backtick does not pair across table rows':
    '| a |\n|---|\n| ` |\n| [[concept/missing]] |\n| ` |',
  'an escaped backtick opens nothing': '\\` [[concept/missing]] \\`',
  'a shorter run does not close a fence': '````\n```\n````\n[[concept/missing]]\n```',
};
for (const [name, body] of Object.entries(hidden)) {
  test(`${name}: a missing node still fails`, (t) => {
    const { repoDir, outDir } = repo(t, { 'docs/kb/concept/a.md': node('A', body) });
    assert.throws(() => sync({ repoDir, outDir }), /concept\/a: .*does not exist: \[\[concept\/missing\]\]/);
  });
}

const left = {
  'a code span that only the line-by-line scanner sees': 'a `code\nspan` [[concept/missing]] `y`',
  'a stray backtick that pairs across table cells': '| ` | [[concept/missing]] ` |',
  'brackets the scanner does not read as a link': '[[concept/missing [x]]]',
};
for (const [name, body] of Object.entries(left)) {
  test(`no [[...]] is left outside code: ${name}`, (t) => {
    const { repoDir, outDir } = repo(t, { 'docs/kb/concept/a.md': node('A', body) });
    assert.throws(() => sync({ repoDir, outDir }), /concept\/a: .*left outside code/);
    assert.ok(!existsSync(outDir));
  });
}

test('a footnote is not a link definition; a reference definition still is', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/concept/a.md': node('A', 'Text[^1] [r][ref].\n\n[^1]: See the 1997 paper.\n[ref]: ../../../lib.rs'),
    'lib.rs': '',
  });
  assert.equal(sync({ repoDir, outDir }).links, 1);
  const a = read(outDir, 'concept/a.md');
  assert.ok(a.includes('[^1]: See the 1997 paper.'));
  assert.ok(a.includes('[ref]: https://github.com/andrade-filipe/relativist/blob/develop/lib.rs'));
});

test('a decision is described by its outcome, and a lead-in ending in ":" by the title', (t) => {
  const { repoDir, outDir } = repo(t, {
    'docs/kb/decision/a.md': node('A', '**Context.** Old story.\n**Options.** Two.\n**Outcome.** Option 2 (see: prior art): small. More.'),
    'docs/kb/decision/c.md': node('C', '**Outcome.** Option 3. Lookups are O(1). More.'),
    'docs/kb/contract/b.md': node('Bee types', 'What others rely on (the rest is in Rust):\n\n- one'),
  });
  sync({ repoDir, outDir });
  const description = (name) => parse(read(outDir, name).split('---\n')[1]).description;
  assert.equal(description('decision/a.md'), 'Option 2 (see: prior art): small.');
  assert.equal(description('contract/b.md'), 'Bee types');
  assert.equal(description('decision/c.md'), 'Lookups are O(1).');
});
