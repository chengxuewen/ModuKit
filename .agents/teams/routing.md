# Task routing map (orchestration intent, host-neutral)

> A routing map, not a team and not a skill. It classifies a task into one category and
> routes it to the right role, team or discipline. Every name below is an existing role,
> team or skill. The main session is the lead.

## Classify first

Ask: what is the artifact surface and the blast radius? Then route:

| Category | Signal | Route | Gates |
|---|---|---|---|
| Kernel code | a change under `crates/` | `rust-core` | fmt, clippy -D, workspace tests |
| Contract / wire | `contracts/**`, `bindings/**`, a frame or verb | `contract-keeper` + `api-interface-design` | parity, ledger, wire-parity, regen-diff |
| Governance / gates | `.agents/**`, `scripts/agents/**` | agent-infrastructure team | `agents sync`/`check`, `check.sh` |
| Build / CI | `pixi.toml`, `CMakeLists.txt`, `cmake/**`, `.github/workflows/**`, non-agent `scripts/` | `build-ci` | `cmake-smoke`, `check.sh` |
| Docs / decisions | `docs/**`, `.agents/memorys/**` | `doc-audit` + `evidence-critic` | gate-docs, doc-refs, numbering |
| Review | a diff, commit or PR to judge | `code-reviewer` | `code-review-and-quality` five axes |
| Release / pin | PolyOrch pin, version, push | `release-captain` | `check.sh` + pin consistency |
| Authority / API question | design options, trade-offs | `adjudication-walkthrough` | user ruling recorded |

## Discipline

- Choose ONE category first; do not mix delivery with governance in one batch.
- A change crossing a contract, wire, FFI or pin boundary gets an `evidence-critic` pass.
- The lead plans and merges; roles review and implement; the lead never self-approves.
- A category with no matching role routes to the lead plus the governing skill.
