---
type: fact
description: "Wire v2 is bincode v2 varint; the docs disagree on whether LZ4 and compact PortRef shipped, so check the code before relying on either."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L38-L51" }, { resource: "90037db:docs/reference/file-formats.md#L158-L202" }, { resource: "90037db:docs/roadmap.md#L126-L163" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

v2 replaced v1 bincode (fixed-int) with bincode v2 (varint).

- `docs/guides/v2-features.md`: `PortRef` shrinks from 8 bytes to a 2-5 byte varint (also on the plain bincode path), plus optional LZ4 above `--compression-threshold` (default `1024` bytes; `0` compresses every frame).
- `docs/reference/file-formats.md`: version 2 brought compact `PortRef`, an LZ4 threshold "(>1 MB)" and frame header v2, an intentional break.
- `docs/roadmap.md` 2.23 (**PARTIAL**): custom packed `PortRef` encoding not shipped; LZ4 not shipped (deferred because delta protocol 2.26 already gave the larger wire saving, ~30 % bytes/round vs v1). It says varint shipped at PROTOCOL_VERSION 5, bumped through D-009/D-010.
