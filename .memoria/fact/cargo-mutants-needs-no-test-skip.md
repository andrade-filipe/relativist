---
type: fact
description: "`cargo mutants` needs no test skip now; on 2026-12-17 its baseline timed out on `test_connect_with_retry_max_one` (133 s), so the sample ran with `-- --skip test_connect_with_retry`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L93-L143" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

As of 2026-12-17 the unmutated baseline timed out locally on a 133 s test. The sample ran with `-- --skip test_connect_with_retry` (360 mutants, `-j 2`). Q4 and E4 depended on fixing that test or keeping the skip.

The test was fixed: `TcpTransport::connect` now enforces `connect_timeout`, and `test_connect_with_retry_max_one` sets it to 500 ms. `.github/workflows/mutants.yml` and `.cargo/mutants.toml` run `cargo mutants` with no skip.
