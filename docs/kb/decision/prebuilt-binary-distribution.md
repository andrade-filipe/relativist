---
id: decision/prebuilt-binary-distribution
type: decision
title: "Ship prebuilt binaries from a tag"
aliases: [SPEC-15/R3, SPEC-15/R5, SPEC-15/R11, SPEC-15/R14, SPEC-15/R16, SPEC-15/R17]
modules: [.github/workflows/release.yml, docs/adr/0002-release-model.md]
verified_by: []
depends_on: []
status: current
---

**Context.** Experiments run on several machines that should not need a Rust toolchain, and users must be able to tell which version
they run.

**Options.** Build from source on each machine, or publish binaries; cross-compile, or build each target on its own runner.

**Outcome.** A pushed tag builds Linux and Windows x86-64 on native runners (no cross-compilation). The release build uses no cache,
because a pull-request run could have written it. Building from source (the `relativist-cli` package) remains the fallback for other
platforms. Versions are Semantic Versioning tags `vX.Y.Z`, and `Cargo.toml` must be bumped to match **before** tagging; this is still
manual (`docs/adr/0002-release-model.md` proposes automating it).

The Windows executable is **not signed**, so SmartScreen warns; the workaround is documented in `docs/reference/troubleshooting.md`.
Free signing for open-source projects (SignPath Foundation) was the recommended route and has not been done.
