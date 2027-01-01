---
type: guide
description: "GitHub issue types and fields need `gh` 2.108 or later and the `project,read:project` scopes (`gh auth refresh -s project,read:project`)."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L47-L70" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The maintainer runs these, not agents (plan of 2026-12-17; the local `gh` was then 2.46).

```bash
type -p curl >/dev/null || sudo apt install -y curl
curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | sudo dd of=/usr/share/keyrings/githubcli-archive-keyring.gpg
echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" | sudo tee /etc/apt/sources.list.d/github-cli.list > /dev/null
sudo apt update && sudo apt install -y gh
gh auth refresh -s project,read:project
```

Verify with `gh --version && gh project list --owner andrade-filipe`: version 2.108 or later, and the list prints (empty is fine) with no scope error.

Also confirm in the browser, under Settings → Planning, that issue types and issue fields are available for the personal account, and note the account plan (Free or Pro), because the next wave (W1) depended on it.
