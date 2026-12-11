# ModuKit — Status

> Loaded into `instructions[]` on every turn. Keep it short — detail belongs in `decisions.md` / `pitfalls.md`.
> Reset from the ported PolyOrch scaffolding 2026-10-09; original PolyOrch records stay in `PolyOrch/.agents/memorys/`.

## Project

| Field | Value |
|---|---|
| Name | ModuKit |
| Path | `~/Documents/ModuKit` |
| Domain | Modular bundle host framework & polyglot extension toolkit (Rust core; in-process/multi-process bundles, service registry, C ABI bindings, optional UI compositor / SHM / WebRTC) |
| Language / stack | multi-language target; `instructions[]` = common + rust only (G10 slim 2026-10-09; ts/python/web/golang/cpp unmounted) |
| Git | master; history via `git log` (volatile counts deliberately not recorded here — 2026-10-10 audit fixed the rot class); origin=gitee, push only on explicit instruction |

## Phase

Design baseline whitepaper v1.0 (2026-10-09). Architecture adjudicated through 2026-11-25: D1-D112 (D53 reserved; D112 = MCP browser resolution ladder). Stages 1-3 COMPLETE/ACCEPTED (Stage-3 UI tier stays demoted, D89-K2); Stage-4 INFRA volume ACCEPTED/CLOSED (D95); wave-2 volumes ACCEPTED through D107; wave-3 parent-push ACCEPTED/CLOSED (D108 batches 0-2 + D110 acceptance); VE-parity plan D109: B0-B7 landed, B8 COMPLETE (`ve-parity-plan` rev 17 / `agent-host-parity-plan` rev 9; counts not frozen here - live sources: skill count = `ls -d .agents/skills/*/`, rule count = `.agents/rules/{common,rust}/*.md`, chapter count = `gate-docs`'s own `book:` note; the old 43/20/75 prose drifted and was removed 2026-11-25). Full narrative: `history-archive.md` (2026-11-05 entry). Kernel v0 parked.

## Modules

| Module | What |
|---|---|
| modukit-core / -runtime / -transport / -codegen / -js | SHIPPED (workspace since 2026-10-15; test totals live in the plans of record — volatile counts unlisted per the 2026-10-10 audit; v1 frozen D87) |
| bindings/cpp + bindings/py + bindings/js + contracts C originals | SHIPPED (Stage-4 D93/D95 + python ctypes floor D100/D101 + node bundle door D106/D107) |
| modukit-compositor | planned — §12-3 demoted track; UI demand trigger stands (D89-K2) |

## Verification

| Check | Command | Result |
|---|---|---|
| C1 English-artifacts check | `gate-i18n` in `check.sh` (scope grown with artifact classes; each extension red/green proved) | pass (2026-11-04) |
| skill tree lint | `python3 scripts/agents/skill-lint.py` | pass (2026-12-11; origin/source/license enforced) |
| numbering discipline | `bash scripts/check-numbering.sh` — derives max D, asserts AGENTS/status claims; `--self-test` red observed | pass (2026-11-04) |
| memory disposition (C5) | `bash scripts/check-memory.sh <base>..HEAD` (batch close only) | pass (2026-10-30; B7 red, B2 green observed) |
| local check gate (D50) | `bash scripts/check.sh` — leg set lives in `--list` / CONSTRAINTS.md (count not frozen here - the leg census is the live source), pixi per D65 | pass (2026-11-23) |
| status.md size discipline | `wc -c .agents/memorys/status.md` < 8000 — History offloaded to `history-archive.md`; red observed pre-move at 47924 bytes | pass (2026-11-04 offload) |
| gitignore hygiene | `git ls-files -ci --exclude-standard` empty; expected `git check-ignore` hits for out/build/target/agent layers | pass (2026-10-30; VE ownership order) |
| C2 branch discipline | command block in conventions.md C2 (negative proof observed 2026-10-15) | pass (2026-10-15) |
| doc-audit full | 2026-10-23: 45 raw -> 26 merged, swept; this row is the record | pass (2026-10-23) |
| gate escalations live | check.sh ctest-stage4 leg; commit-msg via core.hooksPath | live (2026-10-21) |
| pre-commit hook legs | `sh scripts/hooks/pre-commit` — agents sync + re-stage + gate-agents + check-doc-refs | live (2026-11-05; doc-refs leg C0-proven, PIT-37) |

## Repo Audit

- Active remainders: codegraph pin now 1.6.7 (advisory closed 2026-12-11), CodeBuddy IDE restart visibility (new skill fields need a host restart), MediaServo donor gitlink drift (refinfo-sync needs network), gate-mcp O5 WARN (pixi not on GUI PATH; non-strict, gate 3/3 green). Next scan re-checks this list first; last recorded scan: Full 2026-12-11 - 2 HIGH fixed same day (check-doc-refs territory skip + cold proof, rule-ref-lint paths fixed), 43 skills carry origin/source/license; OpenDIADS governance port landed 2026-12-11 (8 skills, 51 total); details in `history-archive.md` 2026-12-11.
- Settled rows (2026-11-04 Quick; 11-05 HIGH cleanup; 11-06 P2 #31-33, #31 LANDED, EMBED-02, D65 re-check; hearings #34-37 / #38-43 / #44-47 executed) moved verbatim to `history-archive.md` (2026-11-23 entry).
- Settled 2026-11-23..11-25 (verbatim in `history-archive.md` offload-III entry): onboarding volume EXECUTED (E1-E7; tutorials 8 pages; C band 3x2 matrix; features gallery; rehearsal zero bites), deepening batch, example-volume sweep B1-B6 + B1 LANDED (t-series t1-t8, rs topic examples, py/js [10b]), D111 one-word ruling + bundle-unification-plan rev4 (execution S0-S5 queued), warm self-heal, PIT-44. bundle-unification EXECUTED (D111 one word = bundle; S0-S5 landed; A4 landed late as PIT-49 evidence - outputs in build/presets/<preset>/bundles/<name>/). kernel-gaps-plan rev2 (docs/kernel-gaps-plan.md, second panel folded in): carries R1-R5 + H1-H3 + I1 as K1-K6; QUEUED NOT STARTED. The rev1 "9th state" ruling was RETRACTED on evidence (celix waiting state is on the DM COMPONENT tier; neither donor has a FAILED bundle state): a missing dependency now parks Resolved, Failed narrows to real failures, refusal reuses the existing code, policy = Wait(default)+FailFast with Fallback deleted, advancement stays on the caller stack (verb tails must actually drain - they never did), and a provider fixture + two-bundle harness is part of the volume. bundle-pack-plan rev2 (docs/bundle-pack-plan.md): build outputs become COMPLETE bundles; R1-R4 ALL RESOLVED A (identity in the BUILD CONFIG not the artifact - cross-compilation safe; descriptor strings generated; A-prime = language-agnostic pack core + thin adapters, bloom not colcon; install consumes the dir). Trust root recorded in module 05 (manifest is the root; malice = signature rung). W1-W6 queued. Parked consider cards: STRUCTURE generator, 2D collector, fail-closed template, three-tier config ladder. MCP browser ladder LANDED (D112): local-playwright resolves out of the box via Playwright's own dropped-host fallback (`PLAYWRIGHT_HOST_PLATFORM_OVERRIDE`), record in `out/mcp-browser.json`, `gate-mcp` read-only browser leg, `mcp latest`, `mcp-probe`; PIT-45..48 filed (mechanism-fiction, flag-over-env, shim PATH, false-FAIL harness).

## Open Items

- [ ] Architecture docs awaiting maintainer review (`docs/architecture.md` + `docs/modules/00-11`; ledger max D lives in `decisions.md` and is gate-checked by `check-numbering`, never frozen here)
- [ ] State/gap analysis (2026-12-11) awaiting maintainer review: `docs/state-gap-analysis-2026-12-11.md`
- [ ] Adoption closeout program DRAFT v2 (2026-12-11): `docs/adoption-closeout-plan.md` - panel + adjudication + re-panel DONE; awaiting per-WP detail
- [ ] Agent-system track: see `.agents/memorys/backlog.md`; CodeBuddy restart visibility pending after skill/rule-count regeneration
- [ ] K7 follow-through (OWNER: MAINTAINER): send the v1-STABLE note (draft: `docs/reference/k7-v1-stable-note-draft.md`); proposal stays ARMED (D89-K7)
- [ ] Media-server base doctrine landed (D68-D73); MediaServo integration = declared intent only; wiring-hearing proposal ARMED, not opened
- [ ] Benchmark volume: plan §7 debts = egress switches, Windows first-run, mirror slot (register 9/10)
- [ ] Maintainer calls pending (`docs/reference/00-overview.md` §4); A6 wording ratified as D63; §5 fork wording adopted by D25

## History

> Full log: `.agents/memorys/history-archive.md` — append new entries THERE (top); this file is loaded every turn, keep it lean.
