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

Design baseline whitepaper v1.0 (2026-10-09). Architecture adjudicated through 2026-12-14: D1-D124 (D53 reserved; D113 = the embed call door addresses a service by its canonical id; D114 = call room follows the caller's buffer, sup door addresses by id; D115 = runtime-context volume; D116 = the exe start door verifies the wire, not a method name; D117 = agent-governance port round two, roles + teams + shell + five gates; D118 = docs/ carries living docs only, rounds of record in docs/plans; D119 = port-ledger provenance gate + cargo-deny as a declared dependency; D120 = architecture scope clarified, governance runtime + two-layer determinism + ops-first sequencing; D121 = expert-panel correctness pass + trigger discipline, defects-first TDD + hearings gated on creditors; D122 = O sub-plan review: mcap dependency enters (D78 superseded for the O5b recorder), D8 update path is the legal stop -> RESOLVED -> install -> resolve -> start, replay pacing separate from kernel clock domain, restart budget becomes a time-window reset; D123 = O8 MED fixes + restart window tail-add (`[restart] window`, default 1h); D124 = B-lane Foxglove bridge bundle + manifest export/import gate (D83 tail-add, default nothing when present)). Stages 1-3 COMPLETE/ACCEPTED (Stage-3 UI tier stays demoted, D89-K2); Stage-4 INFRA volume ACCEPTED/CLOSED (D95); wave-2 volumes ACCEPTED through D107; wave-3 parent-push ACCEPTED/CLOSED (D108 batches 0-2 + D110 acceptance); VE-parity plan D109: B0-B7 landed, B8 COMPLETE (`ve-parity-plan` rev 17 / `agent-host-parity-plan` rev 9; counts not frozen here - live sources: skill count = `ls -d .agents/skills/*/`, rule count = `.agents/rules/{common,rust}/*.md`, chapter count = `gate-docs`'s own `book:` note; the old 43/20/75 prose drifted and was removed 2026-11-25). Full narrative: `history-archive.md` (2026-11-05 entry). Kernel v0 parked.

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
| agent-governance port (D117) | `agent-lint.py`, `check-ruling-evidence.sh`, `check-doc-recon.sh`, `check-entry.sh`, `check-license.sh` — every `--self-test` red-replayed by `run-selftests.sh` | pass (2026-12-14; 21 replays green) |
| memory disposition (C5) | `bash scripts/check-memory.sh <base>..HEAD` (batch close only) | pass (2026-10-30; B7 red, B2 green observed) |
| local check gate (D50) | `bash scripts/check.sh` — leg set lives in `--list` / CONSTRAINTS.md (count not frozen here - the leg census is the live source), pixi per D65 | pass (2026-12-14 unsandboxed, ok=22 skip=2; the memfd/dlopen legs red only under the audit sandbox) |
| status.md size discipline | `wc -c .agents/memorys/status.md` < 8000 — History offloaded to `history-archive.md`; red observed pre-move at 47924 bytes | pass (2026-11-04 offload) |
| gitignore hygiene | `git ls-files -ci --exclude-standard` empty; expected `git check-ignore` hits for out/build/target/agent layers | pass (2026-10-30; VE ownership order) |
| C2 branch discipline | command block in conventions.md C2 (negative proof observed 2026-10-15) | pass (2026-10-15) |
| doc-audit full | 2026-10-23: 45 raw -> 26 merged, swept; this row is the record | pass (2026-10-23) |
| gate escalations live | check.sh ctest-stage4 leg; commit-msg via core.hooksPath | live (2026-10-21) |
| pre-commit hook legs | `sh scripts/hooks/pre-commit` — agents sync + re-stage + gate-agents + check-doc-refs | live (2026-11-05; doc-refs leg C0-proven, PIT-37) |

## Repo Audit

- **Full 2026-12-14 #2** (post-D117/D118, `.refinfo/OpenDIADS` as the 2C baseline; `check.sh` green ok=22 skip=2 fail=0 at `31f01b5`): 5 findings - F1 HIGH: AGENTS NOTES claims "no outbound network (curl and webfetch both dead)", measured working (curl 200 + a fetch), the root of F2 (F1+F5 fixed same day); F2 MED (fixed same day): the `cargo-deny` leg skipped on "this offline box cannot install it" - cargo-deny is now a pixi dependency and the leg runs; F3 MED (fixed same day, D119): the port ledger had no ledger<->tree gate - `scripts/check-provenance.py` now binds it three ways; F4 LOW: `.agents/skills/repo-audit/SKILL.md` says "81 rule files", the tree holds 83; F5 LOW (fixed same day): the AGENTS STRUCTURE tree omits `.github/workflows/ci.yml` and `templates/bundle_identity.h.in`. Previous scan closure 3/5; full prior text and the doc-audit record: `history-archive.md` (2026-12-14 offload entry).
- Dismissals (do not re-investigate): browser-testing description (line 10); `demo-twin` (a ctest LABEL, not a leg); CRLF hits (untracked `__pycache__` binaries); 18 scripts without +x (callers use `bash scripts/...`); "24 verbs" in plans/snapshots (append-only); toc source web/graph.md (generated); root node_modules/ + package*.json (gitignored playwright install).
- Settled rows (2026-11-04 Quick; 11-05 HIGH cleanup; 11-06 P2 #31-33, #31 LANDED, EMBED-02, D65 re-check; hearings #34-37 / #38-43 / #44-47 executed) moved verbatim to `history-archive.md` (2026-11-23 entry).
- Settled 2026-11-23..11-25 summary moved verbatim to `history-archive.md` (offload-IV entry, 2026-12-11).

## Open Items

- [ ] Architecture docs awaiting maintainer review (`docs/architecture.md` + `docs/modules/00-11`; ledger max D lives in `decisions.md` and is gate-checked by `check-numbering`, never frozen here)
- [ ] State/gap analysis (2026-12-11) awaiting maintainer review: `docs/reference/state-gap-analysis-2026-12-11.md`
- [ ] Adoption closeout program PLAN OF RECORD v12 (2026-12-14): `docs/plans/adoption-closeout/PLAN.md` - WP5, WP1, WP2, WP3, WP4 and **WP6 EXECUTED** (Slices A-D: `examples/wrap-c-library` cJSON 1.7.18 + `demo-wrap-c`; `examples/wrap-py-app` + `demo-wrap-py`; `examples/two-bundle-app` order proof + `demo-two-bundle`; tutorials 07/08 + `scripts/rehearsal-adoption.sh`). Full check.sh green unsandboxed (ok=22 skip=2); rehearsal log `REHEARSAL PASS (ok=8 skip=0)` recorded in `history-archive.md`. Program §4 DoD met except the Windows runs. Remaining program loose ends: Windows naming/scaffold run, maintainer review of architecture + state-gap docs
- [ ] Agent-system track: see `.agents/memorys/backlog.md`; CodeBuddy restart visibility pending after skill/rule-count regeneration
- [ ] K7 follow-through (OWNER: MAINTAINER): send the v1-STABLE note (draft: `docs/reference/k7-v1-stable-note-draft.md`); proposal stays ARMED (D89-K7)
- [ ] Media-server base doctrine landed (D68-D73); MediaServo integration = declared intent only; wiring-hearing proposal ARMED, not opened
- [ ] Benchmark volume: plan §7 debts = egress switches, Windows first-run, mirror slot (register 9/10)
- [ ] Maintainer calls pending (`docs/reference/00-overview.md` §4); A6 wording ratified as D63; §5 fork wording adopted by D25

## History

> Full log: `.agents/memorys/history-archive.md` — append new entries THERE (top); this file is loaded every turn, keep it lean.
