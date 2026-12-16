# PROJECT KNOWLEDGE BASE

**Generated:** 2026-10-21 (doc-audit regen pass, init-deep-equivalent; prior 2026-10-19) · **Branch:** master · **Commits:** see `git log` (first committed 2026-10-09; regenerate header via /init-deep)

## OVERVIEW

ModuKit — modular plugin host framework & polyglot extension toolkit (Rust core, C ABI as the only cross-language exit). **Stages 1-3 are CLOSED** (D88/D91; the UI-composition tier stays demoted until a real beachhead demand, D89-K2); **STAGE-4 INFRA volume: C/C++ bindings line shipped M1+M2** 2026-10-20, ruled in as D93/D94 (M3 service-call door landed 2026-10-21), volume ACCEPTED AND CLOSED 2026-10-21 (D95); wave-2: v2 bus LANDED (D96) + debug-reader minimal face LANDED (D97) + closeout LANDED (D98: reader gate leg, cold-census coverage - core debt cleared) + CLOCK HEARING DRAWN (D99, T1+T2 LANDED 2026-10-22) + PYTHON VOLUME ACCEPTED (D100/D101, 2026-10-23; pinned coverage boundary) + JS VOLUME ACCEPTED (D102/D103; napi bridge, tri-language fidelity; eleven-leg gate) + BENCHMARK VOLUME ACCEPTED (D104/D105; debts plan §7) + PLUGIN-DOOR HEARING DRAWN (D106 2026-10-23: wire-native C,A,A,A; plan armed) + PLUGIN-DOOR VOLUME ACCEPTED (D107 2026-10-27) + PARENT-PUSH ACCEPTED (D108/D110 2026-11-03: general wall hook, bounded outbox, HOST PUSH proven) + VE-PARITY B0-B8 COMPLETE (D109; host plan rev 9, ve-parity plan rev 17; counts not frozen here - live sources: `ls -d .agents/skills/*/`, `.agents/rules/{common,rust}/*.md`) + AGENT-GOVERNANCE PORT ROUND TWO (D117, 2026-12-14: role cards (seven including build-ci added 2026-12-16), three team maps, shell triad, five gates with planted-defect self-tests). Working code: `crates/modukit-core / -runtime / -transport / -codegen / -js / -bundle (+ -bundle-identity helper) / -cli` + `bindings/cpp` + `bindings/py` + `bindings/js` + contracts C originals (test totals volatile — live in the plans of record; v1 surfaces frozen STABLE per D87). Design baseline whitepaper v1.0 + adjudicated architecture (`docs/architecture.md` + `docs/modules/00-11`); decision ledger `.agents/memorys/decisions.md` at D1-D124 (D53 reserved), index architecture.md §11. **Terminology (D111, 2026-11-25): the managed unit is ONE word - `bundle`** (`plugin` retires from user-facing vocabulary; <!-- vocab:plugin:allow D111 names the ruling --> `service` unchanged; `module` quarantined to docs/language units); unification waves in docs/plans/_archive/bundle-unification/PLAN.md. Kernel v0 parked outside repo.

## STRUCTURE

```text
├── README.md / SKILL.md      # front door / skills registry
├── docs/whitepaper.md        # v1.0 canon - crate names §2.3, roadmap §8 (superseded by §9/§10/§12)
├── docs/architecture.md      # adjudicated baseline (§9 deltas, §11 decision index D1-D124, §12 roadmap (amended at D95 2026-10-21))
├── docs/modules/             # 00-11 deep dives (placement, service model, lifecycle, codegen,
│                             #   manifest, bus, transport, walkthrough, record, observability, media base)
├── docs/plans/               # ROUNDS OF RECORD (2026-12-14): one round = one directory = PLAN.md
│                             #   (+ HEARING.md beside it); active rounds stay here, delivered ones move
│   └── _archive/             #   to _archive/ by git mv - never deleted; status table = plans/README.md
├── docs/capability-ledger.md # embed/plugin verb capability map (check-capability-ledger leg)
├── docs/codegraph-bootstrap.md # codegraph MCP index bootstrap note
├── docs/reference/           # external profiles + audits (roster: its README.md; 00 §4 maintainer register),
│                             #   incl. the dated state-gap analysis snapshot
├── docs/sdd/                 # SDD clauses + ownership/trace (KERNEL/EMBED/WIRE/BUS/TRANSPORT)
├── book/                     # English-only mdBook site: toc/graph/mermaid/footer (VE D46)
├── crates/modukit-core/      # kernel: lifecycle/registry/manifest/bundle/bus/clock/logger/
│   │                         #   executor{dl,exe}+supervisor/proc_wire TL-frames/proxy/observability
│   └── tests/                # incl. dual_placement + step_replay (v1-frozen proofs)
├── crates/modukit-runtime/   # bins: modukit-run (shadow-runner), modukit-host (supervisor loop)
├── crates/modukit-transport/ # seam + socketpair/memfd + SCM_RIGHTS fdpass + vendor-shm (iceoryx2 =0.10.0,
│                             #   non-default feature, one-module confinement, D76/D90 lineage)
├── crates/modukit-codegen/   # protoc plugin: Rust skeleton + C ABI shade + fdset decoder
├── crates/modukit-js/        # napi bridge crate (D102/D103; node-side proofs)
├── crates/modukit-bundle/    # pack/install/uninstall/verify CLI (WP2); -bundle-identity = build.rs helper
├── crates/modukit-cli/       # `modukit` bin (WP4): new <c|cpp|py|js>, doctor, version
├── contracts/                # .proto ledger + checked-in fdsets (regen-diff gated) + embed.h/plugin.h C
│                             #   originals, 26 embed verbs (v4 runtime-context door, D115), three-way parity-gated (D93/D94)
├── examples/ test-bundles/   # demo shelf / fixture crates, language bands on disk
│                             #   (examples rs/cpp/py/js; test-bundles rs+cpp bands, rs 2026-10-23);
│                             #   plugins/ = reserved, NOT created
├── bindings/cpp/             # C++ wrapper shelf: generated faces + live probe (Visia-grammar)
├── bindings/py/              # generated ctypes floor (D100/D101)
├── bindings/js/              # node plugin runtime + generated napi bridge (D102/D103)
├── CMakeLists.txt + cmake/   # PolyOrch-driven graph: pixi translation, cargo lanes, ctest bridges, demo lanes
├── templates/                # cmake-side codegen template: bundle_identity.h.in (WP2 W3 identity)
├── pixi.toml                # single toolchain + tasks (mise/rust-toolchain retired, B4)
├── scripts/                  # check.sh (D50 local gate incl all demo legs + commit-shape),
│                             #   demo-stage{1,2}.sh + demo-stage4-{m1,m2}.sh + demo-stage5-n2.sh + demo-wave2-{reader,clock,py,py-sup,js,js-sup,plugin-py,plugin-js,config}.sh, regen-fdset/golden.sh,
│                             #   check-embed-parity/capability-ledger.sh, skill-lint.py,
│                             #   D117 gates: check-doc-recon/ruling-evidence/entry/license.sh + agents/agent-lint.py
│   └── hooks/                # commit-msg (C3) + pre-commit (agent sync/gate)
├── .github/workflows/        # ci.yml: the CI mirror of scripts/check.sh (single gate source)
├── .agents/                  # memorys/ + rules/ + skills/ + agents/(role cards) + teams/ + shell/
│                             #   governance tree → .agents/AGENTS.md
├── .serena/                  # Serena project config (cache/memories ignored)
└── .vscode/ .opencode/ .omo/ # IDE cmake pin (PIT-7) / agent config / OMO state
```

## WHERE TO LOOK

| Task | Location | Notes |
|---|---|---|
| What ModuKit is / naming authority | `docs/whitepaper.md` | §2.3 canonical; §8 roadmap superseded by architecture §12 |
| Current architecture + deltas | `docs/architecture.md` + `docs/modules/` | §11 = decision index D1-D124; §9 = whitepaper deltas; §12 = roadmap |
| Who owns which surface / who signs what | `.agents/agents/` (roles) + `.agents/teams/` (routing, delivery-review, agent-infrastructure) | each role opens with its one acceptance command; linted by `scripts/agents/agent-lint.py` |
| Front-door contract, release/push discipline, doc placement | `.agents/shell/` (entry, release, docs-convention) | the entry exit codes are gate-checked by `scripts/check-entry.sh` |
| What stage are we in, what's next | `.agents/memorys/status.md` | loaded every turn; rounds of record in `docs/plans/` (status table in its `README.md`) |
| Which embed/plugin verbs exist (capability map) | `docs/capability-ledger.md` + `contracts/modukit_embed.h` | 26 verbs = EMBED_VERBS; parity + ledger legs in check.sh (D93/D94) |
| Which skills exist / when they fire | `SKILL.md` | registry incl. inoperative flags |
| Conventions & gates | `.agents/memorys/conventions.md` | C0 executable-checks, C1 English, C2 branch/pin, C3 commit-shape |
| v1 frozen surface (what may NOT break) | architecture §11 D87 row + `docs/plans/_archive/stage-2/PLAN.md` §9 | amendment policy = D83 (tail-add by record, break by hearing) |
| Dev toolchain | `bootstrap.sh`/`.bat` + `pixi.toml` | ALL cargo/rustfmt/node via `pixi run` (single track since B4; MSRV 1.88) |
| Environment / tasks / book / MCP | `docs/env.md` | pixi single-track, gate contract, MCP lifecycle, English-only book |
| Agent host / skill portability | `docs/plans/_archive/agent-host-parity/PLAN.md` | proposed host links and project-skill repairs |
| SDD clauses / trace | `docs/sdd/` + `scripts/spec-trace.sh` | five index clauses; existing tests are the authority |

## CODE MAP

**Live** — codegraph MCP (v1.6.2 launcher) indexes real code since Stage-1; value covers crates/. Entry points: `kernel.rs` (state machine + doors), `executor_proc.rs`+`proc_wire.rs`+`proc_supervisor.rs` (exe placement), `modukit-run`/`modukit-host` (process side), `bundle.rs` (D28 install protocol), `seam.rs`/`fdpass.rs`/`vendor_shm.rs` (transport).

## CONVENTIONS

- **C1**: all artifacts English; chat follows user. (CJK scan is the canonical block below — keep it synced with conventions.md verbatim.)
- **C0**: every constraint carries a runnable check, observed red once before trusted.
- Memory: `C{n}` / `D{n}` / five-part `PIT-{n}`; high-water today D124/C6/PIT-53; the prose re-sync at every mint covers high-water AND index ranges (doc-audit 2026-10-23 fixed three missed sites); numbering gate in status.md guards bounds.
- **C2**: ModuKit lands on master; PolyOrch edits on dev-modukit, tests blessed on main; pin = fresh dev-modukit tip via standalone bumps.
- **C3**: commit subject ≤60 (`type(scope): doing`), body = wrapped ` - ` bullets ≤100, ONE physical line per bullet (machine leg in check.sh; continuation lines are the recurring self-violation this leg caught x5).
- `Cargo.lock` commits with `Cargo.toml`.

## AGENT CONFIG (single source)

Agent configuration has ONE source: `.agents/` (rules, skills, memory files, MCP
servers). Host link layers and the MCP merge are GENERATED; `.opencode/opencode.json`
`instructions[]` is a hand-maintained list. Never hand-edit generated regions.

- Edit `.agents/rules/`, `.agents/skills/`, `.agents/memorys/`, `.agents/mcp.json`.
- A new skill must add its trigger row in `.agents/skills/TRIGGERS.md` before it is
  mounted (machine-checked by `skill-lint.py`; one owning skill per phrase).
- Regenerate with `pixi run agents sync`; verify with `pixi run agents check`
  (`gate-agents`).
- Generated TRACKED files: the `AGENTS.md` skills/memory regions, `CONSTRAINTS.md`,
  `.mcp.json`, `.opencode/opencode.json` `mcp.servers{}`, `SKILL.md` registry.
- Generated but UNTRACKED: every host layer. Configured targets are opencode
  (`.opencode/agents/`), codebuddy (`.codebuddy/rules/<name>/RULE.mdc`,
  `.codebuddy/skills/`, `.codebuddy/agents/`) and the optional qoder target
  (`.qoder/agents/` only; probe pending in `docs/env.md`, legacy `.qoder/rules/` and
  `.qoder/repowiki/` untouched). `.trae/`, `.claude/`, `.cursor/` stay ignored legacy
  paths with no configured target. All generated host dirs are in `.gitignore`; each
  host's `agents sync` target rebuilds them locally, and an absent optional layer is a
  SKIP, never a gate failure (`docs/env.md`).
- A new host enters through `scripts/agents/agent-targets.json` only after a discovery
  probe; an optional probe-pending host stays `optional: true` and must be recorded as
  probe-pending in `docs/env.md` until verified; never copy the trees.
- The pre-commit hook runs sync + gate; `--no-verify` is not allowed for config
  changes.

## ANTI-PATTERNS (THIS PROJECT)

- Treating `compositor` / unshipped crate names as existing code — D87 froze what exists; v2 verbs are SIGNAGE (D82).
- Editing/citing `PolyOrch/` or `.refinfo/` as project content (submodule = upstream flow per C2; reference clones git-ignored).
- Quoting pre-2026-10-15 "zero source / docs-only repo" claims — stale, caught by doc-audit.
- Workspace-wide `cargo fmt` (edit-safety #12, body in `edit-safety-cases.md`), `pgrep/pkill -f` on own cmdline (#15/#16), tty-pipe test counting (PIT-9), batch doc edits mid-agent-run (PIT-14).
- Registering the D50 fast gate as a ritual: scope the verification to the change (edit-safety #24, body in `edit-safety-cases.md`) - but demo legs now RUN IN check.sh, don't skip them.

## COMMANDS

```bash
# C1 English-artifact gate (canonical copy lives in .agents/memorys/conventions.md - keep synced)
bash scripts/gate-i18n.sh

# full local gate - fast checks incl all demo legs + ctest bridge (D50 + audit leg + stage4 M1/M2/M3 + wave-2 N2 + D98 reader + T2 clock + D100 python x2 + D102 js x2 + D106 plugin-py x1 + plugin-js x1 + D108/D110 HOST PUSH x2 with lever + K4 config landing + WP4 cli + WP6 wrap-c/wrap-py/two-bundle
#   + D104 lane-table/deny legs + RUNNER census + ctest per-name census
#   + D117 doc-recon / ruling-evidence / entry / license / agent-lint)
bash scripts/check.sh

# stage acceptance gates
bash scripts/demo-stage1.sh      # STAGE1-DEMO PASS
bash scripts/demo-stage2.sh      # STAGE2-DEMO PASS (sabotage hook documented)
bash scripts/demo-stage4-m1.sh    # demo-stage4-m1: PASS (embed face; clean SKIP when cpp band absent)
bash scripts/demo-stage4-m2.sh    # demo-stage4-m2: PASS (sup rung + ORPHAN-PROOF; sabotage hook)
bash scripts/demo-stage5-n2.sh     # demo-stage5-n2: PASS (v2 bus across the wall; sabotage hook)
bash scripts/demo-wave2-reader.sh  # demo-wave2-reader: PASS (reader self-check; sabotage lever)
bash scripts/demo-wave2-clock.sh   # demo-wave2-clock: PASS (plugin bell crosses the wall at the dial; sabotage lever)
bash scripts/demo-wave2-py.sh      # demo-wave2-py: PASS (python walks the 18 rung-0 verbs on the generated skin; lever)
bash scripts/demo-wave2-py-sup.sh  # demo-wave2-py-sup: PASS (python sup rung + byte-FIDELITY + orphan census; two levers)
bash scripts/demo-wave2-js.sh      # demo-wave2-js: PASS (node walks the 18 rung-0 verbs through the generated napi bridge; lever)
bash scripts/demo-wave2-js-sup.sh  # demo-wave2-js-sup: PASS (js sup rung + tri-language FIDELITY + orphan census; two levers)
bash scripts/coverage-boundary.sh  # D79 boundary run - all regions >= 80 (long; stage/acceptance edges only)

# build/test via pixi ONLY (pixi is the single toolchain since B4)
export PATH="$HOME/.pixi/bin:$PATH"
pixi run cargo test --workspace          # totals: parse from redirected file (PIT-9)
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run vendor-test                     # vendor-shm lane (17-18s cold, not in fast gate)
pixi run -e cov cargo llvm-cov --workspace   # D79 80-line at stage boundaries

# cmake graph (IDE/ctest surface) - presets mirror the pixi routes (D104)
pixi run configure && pixi run build && pixi run ctest --test-dir out/presets/default
pixi run cmake --preset default && pixi run cmake --build --preset default
```

## NOTES

- `.opencode/node_modules` + npm lock serve opencode plugins, not project deps.
- Outbound network is AVAILABLE (measured 2026-12-14: `curl -sI` returned 200 and a live fetch worked); the retired "curl and webfetch both dead" note was wrong. `.refinfo/` clones remain the first-class asset for PINNED claims - a live fetch is not a pin, so cite a donor clone path or a commit SHA, run `pixi run refinfo-sync` before citing, and mark anything unpinnable as memory-grade explicitly.
- **Push decision is the maintainer's** (origin=gitee, push only on explicit instruction; C3 history rewrites stay local).
- Dangling-refs family: full list re-hung to Stage-3 M3S-1 via backlog dispositions 2026-10-19; rust-patterns vendored, python/golang-testing pointers still open.
- plugins/ shelf: grammar-reserved, NOT created empty (ruling F+B); first production plugin opens it with its landing.
- License decided (D1: MIT OR Apache-2.0); domain guidance `modukit.dev` / `modukit.rs`.

<!-- BEGIN:skills-directory -->

## SKILL DIRECTORY (generated -- edit .agents/skills/*, not this block)

| Skill | Purpose |
|-------|---------|
| `adjudication-walkthrough` | one-at-a-time adjudication protocol. |
| `ai-slop-cleanup` | Remove AI-generated noise from this repo's... |
| `api-interface-design` | Contract-first interface design for polygl... |
| `ast-grep-rewrites` | Structural search and rewrite with the ast... |
| `book-to-skill` | Converts books and documents (PDF, EPUB, D... |
| `brainstorming` | Pre-build discovery for a feature or compo... |
| `browser-testing` (inoperative) | Browser-side verification workflow for a f... |
| `ci-cd-automation` | Generic CI/CD pipeline management: Docker... |
| `code-review-and-quality` | Code review and quality for this engine: f... |
| `code-simplification` | Reduce complexity in Rust/TS code. |
| `constraint-driven-development` | Constraint-driven development for this eng... |
| `context-engineering` | Route language-specific rules to the right... |
| `debugging-and-error-recovery` | Systematic debugging and error recovery fo... |
| `decision-lenses` | Three lenses are ALWAYS ON whenever option... |
| `deprecation-and-migration` | Deprecate and migrate safely in this repo:... |
| `doc-audit` | Project documentation and architecture audit. |
| `documentation-and-adrs` | Record architecture decisions and keep doc... |
| `ecosystem-scan` | Deprecated alias for repo-audit; use repo-... |
| `executing-plans` | Execute an implementation plan inline, tas... |
| `expert-panel-review` | Run a bounded multi-role review of one pla... |
| `incremental-implementation` | Thin vertical slice methodology — implemen... |
| `lesson-review` | Batch session review: systematically extra... |
| `lsp-code-analysis` | Pre-change impact analysis for ModuKit: wh... |
| `mechanism-porting` | Execute a user-ruled adoption of an extern... |
| `observability-and-instrumentation` | Observability and instrumentation for Modu... |
| `openspec-apply-change` (inoperative) | Implement tasks from an OpenSpec change. |
| `openspec-archive-change` (inoperative) | Archive a completed change in the experime... |
| `openspec-explore` (inoperative) | Enter explore mode — a thinking partner fo... |
| `openspec-propose` (inoperative) | Propose a new change with structured artif... |
| `openspec-sync-specs` (inoperative) | Sync delta specs from a change to main specs. |
| `parallel-subagent-delivery` | Dispatch a multi-task plan to subagents: o... |
| `performance-optimization` | Generic performance profiling and optimiza... |
| `plan-brief` | Compress one plan document into a browsabl... |
| `planning-and-task-breakdown` | Turn a spec or a vague ask into ordered, v... |
| `repo-audit` | Whole-repo 10-domain engineering audit + e... |
| `repo-triage` | Layer triage for an ambiguous task in this... |
| `reuse-first` | Borrow before build: prove the existing su... |
| `review-hardcode` (deprecated alias) | Hardcoded secrets/ports/URLs scan. |
| `rust-engineering` | Rust engineering workflow for the ModuKit... |
| `rust-patterns` | Idiomatic Rust patterns, ownership, error... |
| `rust-testing` | Rust testing patterns including unit tests... |
| `security-hardening` | Security audit and hardening: OWASP Top 10... |
| `shipping-and-launch` | Release and launch checklist for this engi... |
| `skill-authoring` | Add, revise, or retire a project skill in... |
| `skill-router` | Analyze user intent and output a recommend... |
| `source-driven-development` | Ground every external dependency decision... |
| `subagent-orchestration` | Orchestrate subagents for this repo: decid... |
| `test-driven-development` | Red-green-refactor for this engine: write... |
| `test-harness` | Multi-language automated test harness. |
| `think-before-act` | Meta-constraint: investigate before acting... |
| `writing-plans` | Write implementation plans a fresh enginee... |
<!-- END:skills-directory -->

<!-- BEGIN:agents-memory -->

## AGENT MEMORY (generated digest -- full text in `.agents/memorys/*.md`, read on demand)

This region is a NAVIGABLE DIGEST: one bullet per entry plus a pointer to the full
file. Read the source file before acting on a rule you are unsure about.

### backlog
- full text: `.agents/memorys/backlog.md`
- Done (anchor, so future sessions do not re-propose)
- Pending
- Not this track (cross-reference only — Stage-1 triggers)
- Maintenance
- Doc-audit 2026-10-19 dispositions (ruled one by one, clusters D+F)

### conventions
- full text: `.agents/memorys/conventions.md`
- C0: "Constraints must be executable"
- C1: "All artifacts English; chat follows the user"
- C2: "Submodule branch discipline: PolyOrch edits happen on its dev-modukit branch; ModuKit works on master and pins the dev-modukit tip, kept fresh"
- C3: "Commit shape: subject under 60 chars, details as wrapped bullets in the body"
- C4: "No circled-number glyphs; enumerate as 1) 2) 3); option labels A/B/C - never the Classical numerals - in replies and artifacts"
- C5: "Every batch-close range carries a memory disposition"
- C6: "Examples and fixtures teach only what a standing leg executes"
- Adding conventions

### decisions
- full text: `.agents/memorys/decisions.md`
- ... 99 older entries omitted (read the full file)
- D100: Python bindings hearing held - four rulings (A,A,A,A) drawn; generated-ctypes floor, full 24-verb scope, five-gate parity, core cdylib (2026-10-22)
- D101: Python bindings volume ACCEPTED - four-point DoD green; first boundary run on the pinned recipe (2026-10-23)
- D102: JS bindings hearing held - four rulings (A,A,A,A) drawn; face-2 scope, generated napi bridge behind a probe, six gates, workspace crate (2026-10-23)
- D103: JS bindings volume ACCEPTED - four-point DoD green; modukit-js classified bin-like metric-exempt (2026-10-23)
- D104: MediaServo benchmark - discipline tier adopted wholesale; delivery plane stays trigger-gated (2026-10-23)
- D105: Benchmark volume ACCEPTED - discipline tier landed, same-day audit swept (2026-10-23)
- D106: Plugin-door hearing adjudicated one-by-one (C,A,A,A) - wire-native language plugins; embed road armed (2026-10-23)
- D107: Plugin-door volume ACCEPTED - script plugins speak the published wire in python and node (2026-10-27)
- D108: Parent-push hearing adjudicated (A,A,A,A,A) - bus-level pump hook; bell gate retired (2026-10-27)
- D109: Non-functional surface adopts the VisiaEngine shape (2026-10-29)
- D110: Parent-to-child bus push accepted (2026-11-03)
- D111: One-word terminology - the managed unit is a bundle (2026-11-25)
- D112: MCP browser resolution ladder - out-of-the-box local-playwright (2026-11-25)
- D113: The embed call door addresses a service by its canonical id (2026-12-14)
- D114: Call answers sized by the caller's buffer; both call doors address by id (2026-12-14)
- D115: The runtime-context volume - five API gap rulings (2026-12-14)
- D116: The exe start door verifies the wire, not a method name (2026-12-14)
- D117: The agent-governance port, round two - roles, teams, shell and five gates (2026-12-14)
- D118: docs/ keeps living documents; rounds of record live in docs/plans (2026-12-14)
- D119: The port ledger gets a gate, and the deny tool becomes a dependency (2026-12-14)
- D120: Architecture scope clarified - governance runtime, two-layer determinism, ops-first sequencing (2026-12-14)
- D121: Expert-panel correctness pass + trigger discipline (2026-12-14)
- D122: O sub-plan review - mcap dependency enters, D8 update path, replay pacing, restart window (2026-12-15)
- D123: O8 MED fixes and the restart-budget time window (2026-12-15)
- D124: B-lane Foxglove bridge + manifest export/import gate (2026-12-15)

### history-archive
- full text: `.agents/memorys/history-archive.md`
- ... 48 entries omitted (read the full file)

### pitfalls
- full text: `.agents/memorys/pitfalls.md`
- ... 38 older entries omitted (read the full file)
- PIT-39: a class-wide failure mode needs the fix at EVERY entry point (2026-11-25)
- PIT-40 (trivial): sed replacement `&` expands to the whole match - a replacement containing `2>&1` corrupted the target line; use python for replacements carrying `&` (2026-11-24).
- PIT-41: after a cancelled/skipped command, verify file state BEFORE conclusions (2026-11-25)
- PIT-42 (trivial): subdirectory-level `enable_language(C)` leaves `CMAKE_C_COMPILE_OBJECT` unset (configure-time death); a guarded ROOT-scope enable is the working shape (2026-11-24, comment in test-plugins/c/CMakeLists.txt).
- PIT-43: answer the SLICE asked - an aggregate that offsets a per-slice gap is spin (2026-11-24/25, corrected x3)
- PIT-44: when the user scopes the analysis ("ignore sunk costs"), in-repo status quo facts are not arguments (2026-11-25, x2 same day)
- PIT-45: a plan's mechanism can be fiction - three of nine adjudicated rulings rested on things that do not exist (2026-11-25, x3 in one session)
- PIT-46: CLI flags outrank env vars - a spec-baked flag silently disables every env-driven fallback (2026-11-25)
- PIT-47: npm bin shims re-resolve `node` from PATH - a stale system node shadows your toolchain (2026-11-25, hit twice)
- PIT-48: acceptance checks that take `$?` after `test`/`echo` inside `&&` chains report false FAILs (2026-11-25, x2 same session)
- PIT-49: a resolved+routed adjudication can still be silently unexecuted (2026-11-25)
- PIT-50: a self-test fixture can execute the real gate if its fixture text sits in command position (2026-12-14)
- PIT-51: a rename batch needs one alternation pass - sequential substring passes cascade (2026-12-14)
- PIT-52: when a text rewrite keeps missing, dump repr() - do not guess the line shape (2026-12-14)
- PIT-53: adjudication presentation piled jargon - user corrected "speak plainly" (2026-12-14)

### status
- full text: `.agents/memorys/status.md`
- ... 1 older entry omitted (read the full file)
- Phase
- Modules
- Verification
- Repo Audit
- Open Items
- History
<!-- END:agents-memory -->
