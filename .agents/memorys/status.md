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

Design baseline whitepaper v1.0 (2026-10-09). Architecture adjudicated through 2026-12-14: D1-D125 (D53 reserved; ledger `.agents/memorys/decisions.md`). Stages 1-3 COMPLETE/ACCEPTED (Stage-3 UI tier stays demoted, D89-K2); Stage-4 INFRA volume ACCEPTED/CLOSED (D95); wave-2 volumes ACCEPTED through D107; wave-3 parent-push ACCEPTED/CLOSED (D108 batches 0-2 + D110 acceptance); VE-parity plan D109 B0-B8 complete. Detailed D113-D124 notes and the old phase narrative: `history-archive.md` (2026-12-16 offload entry). Adoption-last-mile B1-B6 executed 2026-12-17 (full check green; follow-ups in plan section 7); adoption-followups B1-B5 executed 2026-12-17 (full check green; follow-ups in `docs/plans/adoption-followups/PLAN.md` section 7). Kernel v0 parked.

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
| agent-governance port (D117) | `agent-lint.py`, `check-ruling-evidence.sh`, `check-doc-recon.sh`, `check-entry.sh`, `check-license.sh` — every `--self-test` red-replayed by `run-selftests.sh` | pass (2026-12-16) |
| memory disposition (C5) | `bash scripts/check-memory.sh <base>..HEAD` (batch close only) | pass (2026-10-30; B7 red, B2 green observed) |
| local check gate (D50) | `bash scripts/check.sh` — leg set lives in `--list` / CONSTRAINTS.md (count not frozen here - the leg census is the live source), pixi per D65 | pass (2026-12-17 unsandboxed, ok=41 skip=1 fail=0; the memfd/dlopen legs red only under the audit sandbox) |
| status.md size discipline | `bash scripts/check-status-size.sh` — status.md < 8000 bytes; `--self-test` red observed | pass (2026-12-16; enforced) |
| gitignore hygiene | `git ls-files -ci --exclude-standard` empty; expected `git check-ignore` hits for out/build/target/agent layers | pass (2026-10-30; VE ownership order) |
| C2 branch discipline | command block in conventions.md C2 (negative proof observed 2026-10-15) | pass (2026-10-15) |
| doc-audit full | 2026-10-23: 45 raw -> 26 merged, swept; this row is the record | pass (2026-10-23) |
| gate escalations live | check.sh ctest-stage4 leg; commit-msg via core.hooksPath | live (2026-10-21) |
| pre-commit hook legs | `sh scripts/hooks/pre-commit` — agents sync + re-stage + gate-agents + check-doc-refs | live (2026-11-05; doc-refs leg C0-proven, PIT-37) |

## Repo Audit

- **2026-12-14 #2 audit findings/dismissals** and earlier settled rows moved verbatim to `history-archive.md` (2026-12-16 offload entry).
- **Full 2026-12-16 agent-governance audit** (plan of record `docs/plans/opencode-v2-governance/PLAN.md` v4, executed in four batches): findings were v1 OpenCode config drift (unavailable model, broken extensions, legacy keys), unrendered role cards, an 89,956-byte instruction payload with a false status `< 8000` claim, and uncovered gate holes. Fixed: v2 config + `new-api/flash`, three-host role rendering + `build-ci` + quotas, edit-safety split + status budget + memory indexes, and standing gates for scripts, rules/leg parity, generated-tracked, MCP pins, workspace manifest and the 2D reporter. Refuted assumptions: OpenCode v2 drops LSP (schema still accepts `lsp: true`; probe stays open); role cards were documentation-only (now rendered to three hosts); `superpowers` extension needed (ruling: local brainstorming skill only); status size was already gated (it was prose-only). Dismissed/deferred: PolyOrch v1 config (upstream per C2), MediaServo donor gitlink drift (donor evidence pinned to local SHAs), GB-4 `mcp doctor` half (landed 2026-12-18, `5e4fc38`), and full `check.sh` green blocked by the pre-existing `demo-ops-bridge` flake (product demo), resolved 2026-12-17 (`e2c38cd`; full check ok=29 skip=1 fail=0).

## Open Items

- [ ] Architecture docs awaiting maintainer review (`docs/architecture.md` + `docs/modules/00-11`)
- [ ] State/gap analysis (2026-12-17) awaiting maintainer review: `docs/reference/state-gap-analysis-2026-12-17.md` (older 2026-12-11 snapshot kept as historical record)
- [x] Adoption last-mile PLAN OF RECORD v2 (2026-12-17): B1-B6 executed, full gate green; evidence in `docs/plans/adoption-last-mile/PLAN.md` section 10; follow-ups remain in section 7
- [x] Adoption follow-ups PLAN OF RECORD v2 (2026-12-17): nine rulings (A,A,A,A,A,B,A,A,A); B1-B5 executed, full gate green; evidence in `docs/plans/adoption-followups/PLAN.md` section 10; follow-ups remain in section 7
- [ ] Mixed-placement host PLAN v1 (2026-12-18) adjudicated (A,B,A,A,B), awaiting execution authorization: `docs/plans/mixed-placement-host/PLAN.md`
- [ ] Architecture hardening PLAN v2 (2026-12-18) adjudicated (v1 B,B,B,A,A,B; v2 A,A,A,C,A,A), awaiting exec auth: `docs/plans/architecture-hardening/PLAN.md`
- [ ] Adoption closeout program PLAN OF RECORD v12 (2026-12-14): `docs/plans/adoption-closeout/PLAN.md` - WP5, WP1, WP2, WP3, WP4 and **WP6 EXECUTED** (Slices A-D: `examples/wrap-c-library` cJSON 1.7.18 + `demo-wrap-c`; `examples/wrap-py-app` + `demo-wrap-py`; `examples/two-bundle-app` order proof + `demo-two-bundle`; tutorials 07/08 + `scripts/rehearsal-adoption.sh`). Full check.sh green unsandboxed (ok=22 skip=2); rehearsal log `REHEARSAL PASS (ok=8 skip=0)` recorded in `history-archive.md`. Program §4 DoD met except the Windows runs. Remaining program loose ends: Windows naming/scaffold run, maintainer review of architecture + state-gap docs
- [ ] Agent-system track: see `.agents/memorys/backlog.md`; GB-4 `mcp doctor` landed 2026-12-18 (`5e4fc38`), LSP probe recorded (`3ed0a24`); CodeBuddy restart visibility pending
- [ ] K7 follow-through (OWNER: MAINTAINER): send the v1-STABLE note (draft: `docs/reference/k7-v1-stable-note-draft.md`); proposal stays ARMED (D89-K7)
- [ ] Media-server base doctrine landed (D68-D73); MediaServo integration declared intent only; wiring-hearing proposal ARMED, not opened
- [ ] Benchmark volume: plan §7 debts = egress switches (advisory leg armed 2026-12-18), Windows first-run, mirror slot (register 9/10)
- [ ] Maintainer calls pending (`docs/reference/00-overview.md` §4); A6 wording ratified as D63; §5 fork wording adopted by D25

## History

> Full log: `.agents/memorys/history-archive.md` — append new entries THERE (top); this file is loaded every turn, keep it lean.
