---
type: idea
description: "Redact the file, rotate the credential separately, and rewrite history only after a backup-branch dry run and a second explicit approval."
serve_quando: ["\"A password or token was committed and I need to remove it from git history safely.\""]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-remediator.md#L73-L137" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**In the working tree:**
1. Identify the exact file and line.
2. Ask: "I will remove the secret from `<file>` (replace with placeholder `<REDACTED>`). The actual credential must be rotated by the operator separately. Confirm? (yes / no)"
3. On yes, write the redacted file and remind the operator to rotate the credential.

**In git history:**
1. List the affected commits and blobs.
2. Draft the `git filter-repo` (or BFG) command that removes the blob.
3. Approval 1: "I will run the following history-rewrite command on a backup branch first. Preview: `[command]`. Confirm dry run? (yes / no)"
4. Approval 2, after the dry run: "History rewrite looks correct. This will rewrite public history — all collaborators must re-clone. Confirm final execution? (yes / no)"
5. Only on both: execute and write a remediation record.
