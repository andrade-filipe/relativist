---
id: contract/release-artifacts
type: contract
title: "What a release publishes and what installers rely on"
aliases: [SPEC-15/R1, SPEC-15/R2, SPEC-15/R4, SPEC-15/R6, SPEC-15/R7, SPEC-15/R8, SPEC-15/R9, SPEC-15/R10, SPEC-15/R12, SPEC-15/R13, SPEC-15/R15, SPEC-15/R18, SPEC-15/R19]
modules: [.github/workflows/release.yml, .github/workflows/docker.yml, scripts/install.sh, relativist-core/src/commands.rs]
verified_by:
  - relativist-core/src/commands.rs::check_sha256_accepts_only_the_listed_hash_of_the_exact_name
  - relativist-core/src/commands.rs::install_script_installs_only_what_sha256sums_lists
  - relativist-core/src/commands.rs::update_installs_nothing_without_sha256sums
depends_on: [decision/prebuilt-binary-distribution]
status: current
---

Pushing a tag `v*` publishes a GitHub release and the image `ghcr.io/andrade-filipe/relativist:<tag>` and `:latest`; the release notes list the commits since the previous tag. The install
script and `relativist update` build these names themselves, so renaming an asset breaks installed copies:

- `relativist-<tag>-x86_64-unknown-linux-gnu.tar.gz` and `relativist-<tag>-x86_64.deb` (installs `/usr/local/bin/relativist`);
- `relativist-<tag>-x86_64-pc-windows-msvc.zip` and `.exe` (the bare file saves browser users an extraction);
- `SHA256SUMS`, covering all of them.

No macOS or ARM build is published. The script can name ARM and macOS targets, and `update` the macOS Intel one; those downloads
fail.

Both installers install **nothing** unless `SHA256SUMS` lists the exact file name with the matching hash. The sums come from the same
release, so this catches corruption, not a compromised release.

- `install.sh`: latest release, or `VERSION=`. On Linux with `dpkg` it installs the `.deb` with `sudo`, and `INSTALL_DIR` then has no
  effect (`INSTALL_METHOD=binary` avoids that path); otherwise it uses `INSTALL_DIR`, else `/usr/local/bin`, else `~/.local/bin`,
  and it warns when that folder is not in `PATH`.
- `update [--check]`: installs into `~/.relativist/bin` (`%LOCALAPPDATA%\relativist\bin` on Windows), wherever the running copy
  is, and adds that folder to `PATH`. Any difference from the latest tag counts as an update.

```bash
curl -sSfL https://raw.githubusercontent.com/andrade-filipe/relativist/main/scripts/install.sh | sh
```
