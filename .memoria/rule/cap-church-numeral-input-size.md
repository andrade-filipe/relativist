---
type: rule
description: "Encoders reject Church numerals above MAX_CHURCH_NAT = 10000, so malicious JSON cannot build a net with billions of agents."
sources: [{ resource: "90037db:docs/demos/horner-g1-demonstration.md#L131-L218" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`MAX_CHURCH_NAT = 10000` caps the largest accepted Church numeral. Reason: agent count grows with the numeral, so uncapped input could make the encoder construct billions of agents.

An over-cap input must fail cleanly, with no panic and no corruption:

```bash
relativist compute --codec horner --input '{"coeffs":[1,1],"x":99999}'
```

```
error: encoding error: invalid input: x = 99999 exceeds cap (max 10000)
```
