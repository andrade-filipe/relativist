---
type: guide
description: "Build one binary per axis (default and `--features zero-copy`), run one axis at a time, verify sha256 on every node, restrict port 9000 to the LAN, sync clocks and use a fresh token; the doc's `--dry-run` token command does not work."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L118-L227" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:13:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. **Build once per axis** on the build host; each sha256 goes in that axis's manifest.
```bash
git clone git@github.com:andrade-filipe/relativist.git && cd relativist
git checkout v0.20.0-pre.1   # or the campaign's v2 tag
rustup override set 1.94.1 || rustup install 1.94.1   # see the toolchain note below
cargo build --release                        # Axis 1: default features (bincode)
cp target/release/relativist target/release/relativist-axis1
cargo build --release --features zero-copy   # Axis 2: zero-copy compiled in
cp target/release/relativist target/release/relativist-axis2
./target/release/relativist-axis1 --version; sha256sum target/release/relativist-axis1
./target/release/relativist-axis2 --version; sha256sum target/release/relativist-axis2
```
Run **one axis at a time** and swap the binary on all nodes between axes.

Toolchain: 1.94.1 is what the doc names and what built the `v2_post_d012_baseline_2026-05-05` baseline. `develop` now pins 1.96.0 in `rust-toolchain.toml`, and a `rustup override` takes precedence over that file.

Protocol flags: the plan calls the axes "bincode + delta" and "zero-copy + delta", but the build turns on neither at run time. Delta is requested with `--delta-mode` on the coordinator, and zero-copy with `--use-zero-copy` on the coordinator and the workers; both default to `false`. In the current code the TCP coordinator and worker accept these flags but never act on them: they still send full partitions in bincode. Wire them in before reading a run as a delta or zero-copy measurement.

2. **Distribute** to `10.0.0.10`–`.14`. Pitfall: the documented loop copies `target/release/relativist`, which after the two builds above is the Axis 2 binary; copy the `-axis1`/`-axis2` file for the axis being run.
```bash
scp target/release/relativist "$USER@$HOST:/tmp/relativist"
ssh "$USER@$HOST" "sudo install -m 755 /tmp/relativist /usr/local/bin/relativist && relativist --version"
ssh "$USER@$HOST" "sha256sum /usr/local/bin/relativist" | awk '{print $1}'
```
3. **Open 9000/tcp to the LAN only**, never the internet: `sudo ufw allow from 10.0.0.0/24 to any port 9000 proto tcp && sudo ufw reload`, or `sudo iptables -A INPUT -p tcp --dport 9000 -s 10.0.0.0/24 -j ACCEPT`.
4. **NTP:** `sudo apt install -y chrony`, `sudo systemctl enable --now chronyd`, `chronyc tracking`; drift < 100 ms.
5. **Token, new for each campaign.** The doc's command uses `--dry-run`, which `coordinator` does not have, and omits `-i`, which it requires. It fails to parse, `2>/dev/null || true` hides the error, and no token file is written. Give it a small input instead:
```bash
relativist generate ep-annihilation -n 1 -o /tmp/token-net.bin
relativist coordinator --workers 1 --bind 127.0.0.1:9999 \
    --token auto --token-file /tmp/rel-token \
    -i /tmp/token-net.bin
# the token file is written before it starts waiting for workers: stop it with Ctrl+C
chmod 600 /tmp/rel-token
```
`scp` it to `/tmp/rel-token` on each worker and `chmod 600` there too.
