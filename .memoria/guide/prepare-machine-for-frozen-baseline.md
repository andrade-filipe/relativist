---
type: guide
description: "Before the frozen v1 baseline: checkout tag v0.10.0-bench clean, build with zero warnings, record the toolchain, quiet Windows 11, and clear old CSVs from the target folder."
serve_quando: ["my timing results vary between runs and I need to prepare a machine for a trustworthy benchmark"]
sources: [{ resource: "90037db:docs/benchmarks/campaigns/v1-local-baseline.md#L12-L78" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The campaign (Phase 1 + Phase 2) produced `reproduce_article/results/locked/v1_local_baseline/`, the reference Phase 3 LAN subtracts from to isolate network cost, so its data quality decides every downstream conclusion. It is meant to be run by the author (Filipe) on one machine with no background load; other machines use `reproduce_article/scripts/reproduce_local_baseline.sh`. It takes 6–9 h unattended (Phase 1 ~4–6 h, Phase 2 ~1.5–3 h): run overnight or on a dedicated day.

Every item is required for reproducibility.

1. In `codigo/relativist`: `git describe --tags --exact-match` prints `v0.10.0-bench` (else `git checkout v0.10.0-bench`); `git status --short` is empty (stash or commit, never run dirty); note the full SHA (`git log -1 --oneline`).
2. `cargo build --release 2>&1 | tee /tmp/build.log`; `grep -i warning /tmp/build.log` is empty. Fix any warning first: it signals code that may change silently on updates and contaminates traceability. Check the binary `target/release/relativist` (`.exe` on Windows).
3. Record `rustc --version`, `cargo --version`, `docker --version` (Phase 2), `docker info | grep -i "memory\|cpus"`.
4. Windows 11:

| Setting | Why |
|---|---|
| Power plan High performance or Ultimate | avoids idle throttling |
| Pause Windows Update 1 week | no surprise reboot or downloads |
| Pause scheduled antivirus scans | I/O saturation distorts wall-clock |
| Close Chrome/Firefox/Edge | each tab is a V8 process with random GC |
| Close VS Code/IntelliJ | `rust-analyzer` reindexes in background |
| Sleep: Never | suspension aborts the campaign |
| Focus assist: Alarms only | less system noise |

5. The target folder should hold only the templates `README.md` and `manifest.md`. Move any earlier `phase1_*.csv` or `raw/` to a backup (e.g. `/tmp/old_snapshot/`).
