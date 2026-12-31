---
type: fact
description: "At `develop` @ `65f4d08`: 58,680 code lines, fmt and clippy clean, 1727 lib tests pass, 90.45% line coverage, 2,812 mutation candidates."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L64-L92" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Toolchain 1.96.0 (pinned), `taskset -c 0-3`, i7-1365U. Raw logs are kept privately by the maintainer.
- 155 `.rs` files, 75,560 lines (58,680 code), 2 crates (`tokei`).
- `cargo fmt --check` clean (1 s); `cargo clippy --all-targets --all-features -D warnings` clean (67 s cold).
- `cargo test --lib`: 1727 passed, 1 ignored; 174 s wall with build, 137 s tests.
- `cargo llvm-cov --lib`: 90.45% lines, 91.39% regions, 90.40% functions. Mutation testing tells whether the tests actually check.
- `cargo mutants --list`: 2,812 candidates (bench 762, encoding 412, merge 378, partition 287, protocol 258, net 218, io 186, reduction 73, others); core sample in the design's §3.1.
