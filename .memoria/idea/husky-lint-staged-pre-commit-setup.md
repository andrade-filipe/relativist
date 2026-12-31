---
type: idea
description: "Node-only commit gate: Husky v9+ hook running `npx lint-staged` (Prettier), then typecheck, then test; it needs `package.json`, so it does not fit the Rust code."
serve_quando: ["A Node or TypeScript project needs formatting, type-checking and tests enforced at commit time."]
sources: [{ resource: "90037db:.claude/skills/pocock-setup-pre-commit/SKILL.md#L1-L10,L11-L112" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

By Matt Pocock, MIT: https://github.com/mattpocock/skills/tree/main/skills/misc/setup-pre-commit. Pairs with `pocock-git-guardrails` (bad commits plus destructive git commands).

1. Detect the package manager: `package-lock.json` (npm), `pnpm-lock.yaml` (pnpm), `yarn.lock` (yarn), `bun.lockb` (bun); default npm.
2. Install `husky lint-staged prettier` as devDependencies.
3. `npx husky init`: creates `.husky/` and adds `prepare: "husky"` to `package.json`.
4. Write `.husky/pre-commit` (executable, no shebang on v9+):
   ```
   npx lint-staged
   npm run typecheck
   npm run test
   ```
   Use the detected package manager. If `typecheck` or `test` is not in `package.json`, omit the line and tell the user; do not scaffold it.
5. `.lintstagedrc`: `{ "*": "prettier --ignore-unknown --write" }` (`--ignore-unknown` skips unparseable files such as images).
6. Only if no Prettier config exists, create `.prettierrc`: `useTabs: false`, `tabWidth: 2`, `printWidth: 80`, `singleQuote: false`, `trailingComma: "es5"`, `semi: true`, `arrowParens: "always"`.
7. Check the files and the `prepare` script, run `npx lint-staged`.
8. Commit as `Add pre-commit hooks (husky + lint-staged + prettier)`, which smoke-tests the hooks.

Order: fast staged-only lint first, then full typecheck and tests.

Pitfalls:
- Husky v8 or earlier needs `#!/usr/bin/env sh` and `. "$(dirname "$0")/_/husky.sh"`.
- Existing Prettier config is not detected in the `package.json` `prettier` key, `.prettierrc.js`, `.prettierrc.cjs` or `prettier.config.js`; check resolution order by hand.
- Step 8 makes a real commit; squash or drop it for a clean pre-Husky history.

Sidecars: `composition.yaml` (provenance), `badges-draft.yaml` (compliance badges, architect sign-off pending).
