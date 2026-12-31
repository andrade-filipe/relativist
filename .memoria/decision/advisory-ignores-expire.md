---
type: decision
description: "Partly out of date, open the note: deny.toml now ignores one advisory, bincode 2 (the wire format), with a reason and review by 2027-03-17; the W0 plan had two, but rustls-pemfile has since been removed."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L217-L272" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` is gone, and licenses, bans and sources are checked on every PR by the `deny` step of `./check.sh`, run as `line / check` (check.sh, .github/workflows/pr.yml).

Planned in the W0 plan (2026-12-17, Q1): `deny.toml` would hold `[advisories]` with exactly two `ignore` entries, each with a `reason` containing the expiry (`… review by 2027-03-17`):

- `RUSTSEC-2025-0141`: bincode 2 unmaintained; it is the wire format. Decision issue "Wire format: bincode 2 is unmaintained (RUSTSEC-2025-0141)", options: accept with expiry, migrate to `bitcode`/`postcard`/`rkyv`, or vendor. Labels planned for it: `needs-clarification`, `human-only`.
- `RUSTSEC-2025-0134`: rustls-pemfile unmaintained; replaceable by `rustls-pki-types` PEM parsing. Issue "Replace rustls-pemfile with rustls-pki-types PEM parsing", label `good first issue`.

The plan linked both issues from `deny.toml` and left the licenses, bans and sources sections to Q2 in W1.

In place now (`deny.toml`, develop on 2026-12-26):

- `RUSTSEC-2025-0141` is the only `ignore` entry. Its reason links issue #38 and ends with `review by 2027-03-17`.
- The `RUSTSEC-2025-0134` entry is gone: `rustls-pemfile` was removed and PEM files are read with `rustls-pki-types` (#37, in `CHANGELOG.md`).
- `[licenses]`, `[bans]` and `[sources]` are filled in. CI checks those three on every PR (`ci.yml`, job `deny`) and `advisories` weekly (`deny-advisories.yml`).
