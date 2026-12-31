---
type: guide
description: "Simulated distribution is `relativist local --workers 4`; real distribution is one `coordinator --bind host:port` plus `worker --coordinator host:port` in separate terminals."
sources: [{ resource: "90037db:CONTRIBUTING.md#L115-L175" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:39Z" }
---
```bash
# Local (simulated distribution)
cargo run --release -- local --workers 4 -i test.bin -o out.bin

# Distributed (two terminals)
cargo run --release -- coordinator --workers 2 --bind 127.0.0.1:9000 -i test.bin -o out.bin
cargo run --release -- worker --coordinator localhost:9000
```

`coordinator` takes its listen address from `-b/--bind` (default `127.0.0.1:9000`). `CONTRIBUTING.md` still writes `--port 9000`, a flag that `CoordinatorArgs` (`relativist-core/src/config.rs`) does not have, so that line does not parse.
