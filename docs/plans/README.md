# docs/plans - rounds of record

> Convention: `.agents/shell/docs-convention.md` (section 1, plans row). One round =
> one directory = one `PLAN.md`; a hearing that authorized the round lives beside it as
> `HEARING.md`. Delivered rounds `git mv` into `_archive/` - **never delete**; the plan
> body is append-only (a revision is a new section plus a change-log line).
> **This table is the single status source** for the plans tree. Register a round here in
> the same commit that adds or moves it.

## Active rounds

| Round | Status | Doc | Notes |
|---|---|---|---|
| adoption-closeout | active | [PLAN.md](adoption-closeout/PLAN.md) | v12 (2026-12-14): WP1-WP6 executed; open: the Windows naming/scaffold run and the maintainer review of `docs/architecture.md` + the reference state-gap analysis |
| adoption-followups | executed | [PLAN.md](adoption-followups/PLAN.md) + [HEARING.md](adoption-followups/HEARING.md) | v2 (2026-12-17): nine maintainer-adjudicated rulings (A,A,A,A,A,B,A,A,A) for the remaining section 7 follow-ups (C++/JS wrap examples, generated per-language API reference, runner policy, dl read-only visibility, tutorial navigation); B1-B5 executed, full check green (ok=41 skip=1 fail=0) recorded in section 10; P2 trigger-gated |
| adoption-last-mile | executed | [PLAN.md](adoption-last-mile/PLAN.md) | v2 (2026-12-17): eight maintainer-adjudicated rulings (B,A,A,A,A,A,B,A) plus eight re-review rulings (A,A,A,A,A,B,C,A) in section 9; B1-B6 executed, full check green (ok=37 skip=1 fail=0) recorded in section 10; P2 trigger-gated, section 7 follow-ups open |
| agent-governance-borrow | active | [PLAN.md](agent-governance-borrow/PLAN.md) | v5: GB-1..GB-13 landed (GB-13 = D117, the OpenDIADS round two); open: GB-2 phase B (needs a maintainer D-word), GB-4/5/6/11/12 trigger-gated |
| mixed-placement-host | adjudicated (awaiting execution authorization) | [PLAN.md](mixed-placement-host/PLAN.md) + [HEARING.md](mixed-placement-host/HEARING.md) | v1 (2026-12-18): five maintainer-adjudicated rulings (A,B,A,A,B) for the deferred composite dl+exe executor / mixed-placement host; one-way dl-to-exe service calls; host/root/status/graph mixed; trust and embed boundaries stay; awaiting execution authorization |
| architecture-hardening | adjudicated (awaiting execution authorization) | [PLAN.md](architecture-hardening/PLAN.md) | v2 (2026-12-18): v1 six rulings (B,B,B,A,A,B) plus second-round six rulings (A,A,A,C,A,A); trust safety floor, transport two-plane boundary, concurrency guardrails/actor, C ABI wording, wire fuzz/compat, CI pin+mirror, load integrity, atomic config, strict id/version, dual-mode codegen, SAFETY gate, doc truth gate; awaiting execution authorization |
| v1-readiness-program | drafted (awaiting phase execution authorization) | [PLAN.md](v1-readiness-program/PLAN.md) | v1 (2026-12-18): multi-phase umbrella sequencing existing adjudicated work only; P0 baseline/record hygiene, P1 H9/H8/H7/H12, P2 H10/H11, P3 mixed-placement-host B1-B3, P4 H1/H2/H4/H3/H5, P5 H6 (+H3b conditional); each phase needs explicit go |
| opencode-v2-governance | executed | [PLAN.md](opencode-v2-governance/PLAN.md) | v4 (2026-12-16): eight rulings (A,A,A,C,A,A,A,A), v2-v4 revisions; all four batches landed 2026-12-17 (full check ok=29 skip=1 fail=0 recorded in status.md); open: LSP probe, CodeBuddy restart visibility |
| panel-correctness-pass | in execution | [PLAN.md](panel-correctness-pass/PLAN.md) + [HEARING.md](panel-correctness-pass/HEARING.md) | v6 (2026-12-15): five-role panel + ten adjudications (B,A,A,B,B,B,B,A,A,B; D121) + plan-review round (§7) + O sub-plan (§10) reviewed by four roles with ten rulings (A,A,B,A,A,A,A,A,A,A; §8) + re-review by four roles with four rulings (A,A,A,A; §9, §11 second pass) + attach reading ruled B (§10, §11 third pass; O2 closed merged into O1); doc-revision pre-work COMMITTED, D122 minted; D lane, O1-O8 and B bridge landed (D124: Foxglove bridge demo leg + export/import gate); O2 closed; H gated on named creditors |

## Archived rounds (delivered; kept verbatim)

| Round | Status | Doc | Notes |
|---|---|---|---|
| agent-host-parity | complete | [PLAN.md](_archive/agent-host-parity/PLAN.md) | rev 9: H0a-H4 landed, B8 closed 2026-11-04 |
| agents-engineering | executed | [PLAN.md](_archive/agents-engineering/PLAN.md) | rev 2: all six batches landed 2026-11-10 (hearing #38-43) |
| bundle-pack | executed | [PLAN.md](_archive/bundle-pack/PLAN.md) | rev 2: executed as WP2 of adoption-closeout on 2026-12-11 (W1-W6) |
| bundle-unification | executed | [PLAN.md](_archive/bundle-unification/PLAN.md) | rev 5: S0-S5 landed; the one-word guard is armed |
| kernel-gaps | executed | [PLAN.md](_archive/kernel-gaps/PLAN.md) | rev 2: executed as WP1 on 2026-12-11 (K1-K6) |
| mcp-browser | as-built | [PLAN.md](_archive/mcp-browser/PLAN.md) | rev 4: W1-W5 landed 2026-11-25 (D112) |
| onboarding | executed | [PLAN.md](_archive/onboarding/PLAN.md) | rev 6: E1-E7 landed 2026-11-24 |
| out-layout | executed | [PLAN.md](_archive/out-layout/PLAN.md) | rev 1: all four steps landed 2026-11-11 (P17) |
| pixi-dualtrack | executed | [PLAN.md](_archive/pixi-dualtrack/PLAN.md) | rev 1: T1-T3 landed 2026-11-23 (`a94d4a2`); closeout recorded 2026-12-15 |
| plugin-management | complete | [PLAN.md](_archive/plugin-management/PLAN.md) | rev 8: S1-S4 landed; the B1-B6 example sweep rode rev 8 |
| stage-1 | record | [PLAN.md](_archive/stage-1/PLAN.md) | resumption outline; Stage-1 closed before the wave-2 volumes |
| stage-2 | closed | [PLAN.md](_archive/stage-2/PLAN.md) | accepted and closed 2026-10-18 (D82-D88) |
| stage-3 | complete | [PLAN.md](_archive/stage-3/PLAN.md) | D91, 2026-10-19; the UI tier stays demoted (D89-K2) |
| stage-4 | closed | [PLAN.md](_archive/stage-4/PLAN.md) | accepted and closed 2026-10-21 (D95) |
| stage-5 | closed (retired file number) | [PLAN.md](_archive/stage-5/PLAN.md) | the wave-2 ledger under a retired Stage-5 name; volumes closed through D110 |
| ve-parity | complete | [PLAN.md](_archive/ve-parity/PLAN.md) | rev 19: B0-B8 complete (D109) |
| wave-2-benchmark | accepted | [PLAN.md](_archive/wave-2-benchmark/PLAN.md) + [HEARING.md](_archive/wave-2-benchmark/HEARING.md) | D104/D105 |
| wave-2-closeout | adjudicated | [PLAN.md](_archive/wave-2-closeout/PLAN.md) | P1-P5 walked one by one (D98 closeout) |
| wave-2-debug-reader | landed | [PLAN.md](_archive/wave-2-debug-reader/PLAN.md) | D97 minimal face |
| wave-2-js | accepted | [PLAN.md](_archive/wave-2-js/PLAN.md) + [HEARING.md](_archive/wave-2-js/HEARING.md) | D102/D103 |
| wave-2-plugin-door | accepted | [PLAN.md](_archive/wave-2-plugin-door/PLAN.md) + [HEARING.md](_archive/wave-2-plugin-door/HEARING.md) | D106/D107 |
| wave-2-python | accepted | [PLAN.md](_archive/wave-2-python/PLAN.md) + [HEARING.md](_archive/wave-2-python/HEARING.md) | D100/D101 |
| wave-2-t1-clock-door | landed | [PLAN.md](_archive/wave-2-t1-clock-door/PLAN.md) + [HEARING.md](_archive/wave-2-t1-clock-door/HEARING.md) | D99: the six-ruling clock hearing sits here; T2's plan links to it |
| wave-2-t2-clock-crossing | landed | [PLAN.md](_archive/wave-2-t2-clock-crossing/PLAN.md) | D99 T2; hearing in `../wave-2-t1-clock-door/HEARING.md` |
| wave-3-parent-push | closed | [PLAN.md](_archive/wave-3-parent-push/PLAN.md) + [HEARING.md](_archive/wave-3-parent-push/HEARING.md) | D108 batches + D110 acceptance |

## Adding a round

1. Create `docs/plans/<slug>/PLAN.md` (a slug is short, kebab, and names the round).
2. Register it in the Active table above **in the same commit**.
3. A hearing that rules the round is `docs/plans/<slug>/HEARING.md`, never a sibling file.
4. On delivery, `git mv docs/plans/<slug> docs/plans/_archive/<slug>` and move its row to
   the Archived table with the closing evidence (the D-number and the date).
5. Dated analyses are NOT plans: they live under `docs/reference/` (type `audit` in its
   roster) and never enter this tree.

## Former flat paths (moved 2026-12-14)

Memory records written before 2026-12-14 cite the old flat names on purpose - a D or PIT
entry is append-only and not rewritten. Resolve them here:

| Old path | New path |
|---|---|
| `docs/adoption-closeout-plan.md` | `docs/plans/adoption-closeout/PLAN.md` |
| `docs/agent-governance-borrow-plan.md` | `docs/plans/agent-governance-borrow/PLAN.md` |
| `docs/pixi-dualtrack-plan.md` | `docs/plans/pixi-dualtrack/PLAN.md` |
| `docs/agent-host-parity-plan.md` | `docs/plans/_archive/agent-host-parity/PLAN.md` |
| `docs/agents-engineering-plan.md` | `docs/plans/_archive/agents-engineering/PLAN.md` |
| `docs/bundle-pack-plan.md` | `docs/plans/_archive/bundle-pack/PLAN.md` |
| `docs/bundle-unification-plan.md` | `docs/plans/_archive/bundle-unification/PLAN.md` |
| `docs/kernel-gaps-plan.md` | `docs/plans/_archive/kernel-gaps/PLAN.md` |
| `docs/mcp-browser-plan.md` | `docs/plans/_archive/mcp-browser/PLAN.md` |
| `docs/onboarding-plan.md` | `docs/plans/_archive/onboarding/PLAN.md` |
| `docs/out-layout-plan.md` | `docs/plans/_archive/out-layout/PLAN.md` |
| `docs/plugin-management-plan.md` | `docs/plans/_archive/plugin-management/PLAN.md` |
| `docs/stage-1-plan.md` | `docs/plans/_archive/stage-1/PLAN.md` |
| `docs/stage-2-plan.md` | `docs/plans/_archive/stage-2/PLAN.md` |
| `docs/stage-3-plan.md` | `docs/plans/_archive/stage-3/PLAN.md` |
| `docs/stage-4-plan.md` | `docs/plans/_archive/stage-4/PLAN.md` |
| `docs/stage-5-plan.md` | `docs/plans/_archive/stage-5/PLAN.md` |
| `docs/ve-parity-plan.md` | `docs/plans/_archive/ve-parity/PLAN.md` |
| `docs/wave-2-benchmark-plan.md` | `docs/plans/_archive/wave-2-benchmark/PLAN.md` |
| `docs/wave-2-benchmark-hearing.md` | `docs/plans/_archive/wave-2-benchmark/HEARING.md` |
| `docs/wave-2-closeout-plan.md` | `docs/plans/_archive/wave-2-closeout/PLAN.md` |
| `docs/wave-2-debug-reader-plan.md` | `docs/plans/_archive/wave-2-debug-reader/PLAN.md` |
| `docs/wave-2-js-volume-plan.md` | `docs/plans/_archive/wave-2-js/PLAN.md` |
| `docs/wave-2-js-hearing.md` | `docs/plans/_archive/wave-2-js/HEARING.md` |
| `docs/wave-2-plugin-door-plan.md` | `docs/plans/_archive/wave-2-plugin-door/PLAN.md` |
| `docs/wave-2-plugin-door-hearing.md` | `docs/plans/_archive/wave-2-plugin-door/HEARING.md` |
| `docs/wave-2-python-volume-plan.md` | `docs/plans/_archive/wave-2-python/PLAN.md` |
| `docs/wave-2-python-hearing.md` | `docs/plans/_archive/wave-2-python/HEARING.md` |
| `docs/wave-2-t1-clock-door-plan.md` | `docs/plans/_archive/wave-2-t1-clock-door/PLAN.md` |
| `docs/wave-2-clock-hearing.md` | `docs/plans/_archive/wave-2-t1-clock-door/HEARING.md` |
| `docs/wave-2-t2-clock-crossing-plan.md` | `docs/plans/_archive/wave-2-t2-clock-crossing/PLAN.md` |
| `docs/wave-3-parent-push-plan.md` | `docs/plans/_archive/wave-3-parent-push/PLAN.md` |
| `docs/wave-3-parent-push-hearing.md` | `docs/plans/_archive/wave-3-parent-push/HEARING.md` |
| `docs/state-gap-analysis-2026-12-11.md` | `docs/reference/state-gap-analysis-2026-12-11.md` |
