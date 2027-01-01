---
type: idea
description: "Walk all six STRIDE categories (spoofing, tampering, repudiation, information disclosure, denial of service, elevation) over the system, then mitigate what you find."
serve_quando: ["I need to analyze a system's security, run a threat modeling session, review an architecture or design for security, or document its threats."]
sources: [{ resource: "90037db:.claude/skills/stride-threat-modeling/SKILL.md#L1-L15,L16-L84" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:47Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Category | Question | Control family |
|---|---|---|
| Spoofing | Can an attacker pretend to be someone else? | Authentication |
| Tampering | Can they modify data in transit or at rest? | Integrity |
| Repudiation | Can they deny actions? | Logging/audit |
| Information disclosure | Can they access unauthorized data? | Encryption |
| Denial of service | Can they disrupt availability? | Rate limiting |
| Elevation of privilege | Can they gain higher privileges? | Authorization |

- Cover every category and question every component; scope the session, since a full analysis of a complex system can take days.
- Prioritize high impact, without dropping low-probability, high-impact threats.
- Involve security, dev and ops rather than working alone; data flow diagrams help.
- Follow through to mitigations and keep the model updated.
- It is only as accurate as the architecture description, and it is a design review, not an audit: implementation bugs (e.g. buffer overflows) may need a penetration test.

Also used for training and compliance/audit preparation. Source: Gemini CLI, MIT license (https://github.com/google-gemini/gemini-cli). Provenance is in the skill's `composition.yaml`; its compliance badges (`badges-draft.yaml`) are pending architect sign-off.
