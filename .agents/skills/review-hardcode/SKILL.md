---
name: review-hardcode
origin: vendored
source: "VisiaEngine (VE parity B5a; docs/reference/visiaengine.md)"
license: "MIT OR Apache-2.0"
status: deprecated
description: "Hardcoded secrets/ports/URLs scan. MERGED into security-hardening — loads that skill's Phase 1. Use /review-hardcode for quick scan, /security-hardening for full audit."
type: deprecated
notes: "deprecated alias to security-hardening"
---

# review-hardcode → security-hardening

**DEPRECATED ALIAS** — this skill is merged into `security-hardening` (status: deprecated).

This skill has been merged into the `security-hardening` skill.

**`/review-hardcode`** now loads Phase 1 of `security-hardening`: secret scanning (with the hardcoded-value severity table and the hardcode-check workflow).

For a full security audit use `/security-hardening`.
