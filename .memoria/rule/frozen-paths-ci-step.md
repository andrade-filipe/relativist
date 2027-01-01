---
type: rule
description: "Partly out of date, open the note: A drafted, never-run step in the required `branch-policy.yml` check is to fail any PR touching `reproduce_article/results/`, `docs/article_read_only/` or `docs/_archive/`, failing closed."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L144-L241,L242-L267" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `branch-policy.yml`'s check is no longer required, so a frozen-paths step placed there would not block a merge (`.github/workflows/branch-policy.yml` header, `docs/MAINTAINER-GITHUB-SETUP.md` §4.3).

It goes in `branch-policy.yml`, whose check is already required, and needs `pull-requests: read`. To change a frozen path on purpose, edit the `FROZEN` list in the same PR so the reviewer sees it.

```yaml
- name: Frozen paths
  env:
    GH_TOKEN: ${{ github.token }}
    PR: ${{ github.event.pull_request.number }}
    BASE: ${{ github.base_ref }}
    HEAD: ${{ github.head_ref }}
    HEAD_REPO: ${{ github.event.pull_request.head.repo.full_name }}
    FROZEN: '^(reproduce_article/results|docs/article_read_only|docs/_archive)/'
  run: |
    set -euo pipefail
    # The release PR: its files were checked on the way into develop.
    if [ "$BASE" = main ] && [ "$HEAD" = develop ] && [ "$HEAD_REPO" = "$GITHUB_REPOSITORY" ]; then
      echo "frozen paths: skipped, develop -> main"; exit 0
    fi
    expected=$(gh api "repos/$GITHUB_REPOSITORY/pulls/$PR" --jq .changed_files)
    gh api --paginate "repos/$GITHUB_REPOSITORY/pulls/$PR/files" \
      --jq '.[] | [.filename, (.previous_filename // "")] | @tsv' > "$RUNNER_TEMP/files"
    seen=$(wc -l < "$RUNNER_TEMP/files")
    echo "frozen paths: examined $seen of $expected files"
    if [ "$seen" -eq 0 ] || [ "$seen" -ne "$expected" ]; then
      echo "::error::The file list is empty or incomplete."; exit 1
    fi
    # grep exits 1 for "no match". 0 is a frozen file; 2 is a broken pattern, which must not pass.
    rc=0; tr '\t' '\n' < "$RUNNER_TEMP/files" | grep -E "$FROZEN" || rc=$?
    if [ "$rc" -ne 1 ]; then echo "::error::This PR changes frozen files, or the pattern is invalid."; exit 1; fi
```

If the API does not return every file (it is said to list at most 3000 per PR; from memory, not checked), the count mismatch fails the step.

Proof to ask for: a PR touching a frozen file is red; a normal PR prints `examined N of N`; a broken pattern (unclosed parenthesis) is red; the release PR prints `skipped`.

Check: step `Frozen paths` in `.github/workflows/branch-policy.yml` (drafted and not run, still to be written into the repo).
