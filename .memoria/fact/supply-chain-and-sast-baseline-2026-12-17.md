---
type: fact
description: "On 2026-12-17 cargo-deny reported 15 advisory errors, and bincode (the wire format) has no safe upgrade; semgrep found 18 items and no secrets."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L64-L92" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `cargo deny` advisories: 15 errors = 12 vulnerabilities (rustls ×4, CVSS up to 5.3; serde_json ×3; rkyv ×3; crossbeam-epoch; rustls-webpki) + 1 unsound (tokio) + 2 unmaintained (bincode 2, rustls-pemfile); 2 yanked warnings (fastrand, pin-project-lite).
- bincode needs an `ignore` with reason and expiry, or a wire-format decision.
- `osv-scanner`: 17 vulnerabilities (0 critical, 0 high, 2 medium, 2 low, 13 unrated); adds rustix and anyhow.
- Licenses ok only under a **proposed** policy (the repo had no `deny.toml`): 180 crates, 5 unused allow-list entries.
- Bans: 1 wildcard, path dependency `relativist-cli → relativist-core`; fix with `allow-wildcard-paths = true`.
- `cargo machete` possibly unused: `opentelemetry`, `opentelemetry_sdk`, `rayon`, `tokio-rustls`; some are feature-gated, confirm before removing.
- `semgrep p/rust p/secrets`: 18 findings (15 `temp-dir`, 3 `unsafe-usage`), 0 secrets, triage needed.
