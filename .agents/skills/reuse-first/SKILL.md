---
name: reuse-first
origin: vendored
source: "OpenDIADS @ 3143a58 (Apache-2.0)"
license: "Apache-2.0"
description: "Borrow before build: prove the existing supplier face (a script verb, crate, helper, config, generator) cannot take the change BEFORE writing any new mechanism. Use before adding a new helper, script, or abstraction."
---

# reuse-first — Prove the Existing Cannot Do It First

> The best new code is the code you did not write. Search the supplier face first.

## Procedure

1. Name the need in one sentence.
2. Search existing mechanisms: scripts (`modukit.sh` verbs), `.agents` generators, crates,
   rules, skills. A one-line grep before writing forty lines.
3. If something covers 80%+, extend it (respecting its contract) rather than duplicating.
4. Only if nothing fits, write the minimum new mechanism and say why reuse failed.

## Anti-patterns

- A new wrapper/helper when a flag on an existing one would do.
- Duplicating logic that already has a single source (then it drifts).

## Hand-off

- Approval to add a mechanism -> `think-before-act`.
- External API usage -> `source-driven-development`.