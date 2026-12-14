# Adoption closeout program - plan of record

> STATUS: PLAN OF RECORD v12, 2026-12-14. Panel review, re-panel, the seven
> one-by-one rulings, per-WP implementation detail and the final panel are
> complete; findings H1/M1-M3/L1-L3 are folded. WP5 was executed on 2026-12-11;
> **WP1 followed the same day (K2 -> K1 -> K3 -> K4 -> K5 -> K6), then WP2
> (W1-W6), then WP3 (P1-P4), then WP4 (Q1-Q6), then WP6 (Slices A-D) on
> 2026-12-14** - see §10.4 for WP1's ticked acceptance ledger, the
> `docs/plans/_archive/bundle-pack/PLAN.md` header for WP2's execution note, §12.5 for WP3's,
> §13.7 for WP4's and §14.7 for WP6's.
> Companion snapshot: `docs/reference/state-gap-analysis-2026-12-11.md`.

## 0. Why this program

The kernel and its polyglot faces work; what blocks adoption is the last mile:
a built artifact is not an installable bundle, an external CMake project cannot
consume the kernel, a beginner has no scaffold, and several documents still
describe the system differently from what it does. Two adjudicated plans cover
the two largest pieces but neither is executed, and three P0 gaps (external
consumption, scaffolding, documentation truth) have no plan at all. This
program closes those, then proves the whole path end to end.

Non-goals: remote services (Stage 5), UI composition, a full shell/TUI, a
bundle registry or signing. Those stay trigger-gated or in P2.

## 1. Program shape

One ledger, six work packages. WP1 and WP2 reference the existing plans of
record and do not duplicate them. WP3-WP6 are new and each carries its own
landing and gate. The program is done when a clean machine can go from clone to
a running composed application through one documented path, and the docs match
the code.

## 2. Work packages

| WP | Content | Landing | Gate | Depends on |
|---|---|---|---|---|
| WP1 Semantic debt | Execute `docs/plans/_archive/kernel-gaps/PLAN.md` K1-K6: missing dependency parks `Resolved`; `Wait`/`FailFast`; advancement in the caller stack; provider fixture + two-bundle harness; config path wiring and `set_config` tests; no build-time content addressing | core kernel + tests | check.sh legs + the new two-bundle test + a config demo leg | none |
| WP2 Packaging | Execute `docs/plans/_archive/bundle-pack/PLAN.md` W1-W6: build outputs become complete bundles (manifest + sha256 + resources); descriptor strings generated; one pack core + thin adapters; install consumes the directory | build graph + installer | a demo leg that installs from the build-tree bundle; regen/install parity | none |
| WP3 External consumption | Define the public package (headers, static/shared library, generated faces in or out, install names, package version, linux/win matrix; freeze via gate-abi and embed-parity); CMake `install(EXPORT)` + `find_package(ModuKit)` + pkg-config; an out-of-tree consumer that links the kernel and installs one bundle. Top unknown: how the Rust library is built and installed inside the CMake graph, and the Windows `.lib`/`.dll` naming | root CMake + cmake/ | cmake-smoke gains an out-of-tree consumer test | WP2 (bundle layout) |
| WP4 Scaffolding and doctor | One CLI with `new <band>` (C/C++ dl bands; Python/JS process bands), `doctor` (pixi, rust toolchain/MSRV, protoc, cmake, python3/node), `version`; templates that build, pack and install without hand edits. OPEN: crate/bin location (see 5.3) | new `modukit` bin | a demo leg that scaffolds into a temp dir, builds, packs, installs and runs | WP2 + WP3 |
| WP5 Documentation truth | Fix the nine "six-state" sentences (the kernel-gaps §1.3 list; donor profiles excluded); split README capabilities into shipped vs roadmap; remove the `update` claim; refresh feature-gallery claims | docs/ + README | check-promises + doc-refs + a manual README row review | none (docs-only; the config demo leg rides WP1) |
| WP6 Adoption proof | Wrap an existing C library as a bundle (pick a small, permissively licensed, CMake-buildable library; candidate named in WP detail), then a Python script bundle as the second proof; compose a two-bundle application; a wrap-your-library tutorial; a clean-clone onboarding rehearsal | examples/ + docs/tutorials | the new legs run in check.sh; the rehearsal checklist is recorded | WP1 + WP2 + WP3 + WP4 |

## 3. Order

Start WP5 immediately (docs-only, independent). Then WP1, WP2, WP3, WP4, WP6.
WP1 and WP2 may run in parallel only if their kernel/installer seams do not
collide; the default is serial to keep the rehearsal honest. The two-bundle
harness from WP1 is consumed by WP6; the export shape from WP3 is consumed by
the WP4 templates; the bundle layout from WP2 is the input to both. WP1 and WP2
share the resolve/install files even though neither depends on the other; treat
that seam as a shared surface and keep the default serial.

## 4. Program definition of done

1. A clean machine can run `./bootstrap.sh` then `pixi run demo stage1` green.
2. An out-of-tree CMake project can `find_package(ModuKit)`, link, install one
   bundle and run it.
3. `modukit new` produces a project that builds, packs, installs and runs
   without hand edits: C/C++ through the dl bundle path, Python/JS through the
   process-band path with its own pack/install acceptance.
4. Repo-owned docs contain zero "six-state" claims, the README capability table
   separates shipped from roadmap, and the config demo leg is green.
5. The wrap-an-existing-library example and the two-bundle application both run
   as standing gate legs.
6. `bash scripts/check.sh` is green on a normal (non-sandboxed) machine.

Platform scope for every item: linux-64 and win-64; macOS is not a pixi platform
today.

## 5. Decision points (user-adjudicated one by one, 2026-12-11)

| # | Decision | Options | Ruling (A) and reason |
|---|---|---|---|
| 5.1 | Program shape | A umbrella ledger referencing WP1/WP2; B merge everything into bundle-pack; C three independent plans | A: one adoption narrative, no duplication of adjudicated content |
| 5.2 | External consumption shape (WP3) | A CMake export + pkg-config; B Conan first; C both at once | A: matches the repo's CMake graph; Conan is a later packaging surface |
| 5.3 | CLI home (WP4) | A new `modukit` Rust bin; B extend `modukit-host`; C script/pixi task | A: durable home for later shell/TUI; the passthrough stays untouched |
| 5.4 | `update` claim | A remove from README now; B implement an update verb in WP1 | A: update semantics need their own volume; the claim is the debt |
| 5.5 | Six-state fix | A hand-edit the nine sentences; B add a count-lint | A: kernel-gaps R5 already ruled no count-lint |
| 5.6 | First adoption proof (WP6) | A wrap a C library; B wrap a C++ library; C package an existing Python app | A first, with the Python script bundle as the second proof |
| 5.7 | Scope fence | A close at WP6; B also add a read-only shell/TUI; C also start remote services | A: keep the program about adoption; the other two stay P2 |

**Rulings (2026-12-11, user-adjudicated one by one): 5.1 A, 5.2 A, 5.3 A, 5.4 A,
5.5 A, 5.6 A, 5.7 A. No item was deferred.**

## 6. Risks

| Risk | Mitigation |
|---|---|
| WP2 changes the install contract while WP1 changes dependency states; both touch resolve/install | serial order, one seam at a time, the two-bundle harness lands before WP2's installer change |
| Export surface leaks internal crate layout into a public contract | export only the C ABI header + static library + generated faces; freeze via gate-abi and embed-parity |
| Scaffold templates rot when the pack layout changes | templates generated from the same fixture the gate leg builds; the leg scaffolds and runs on every gate |
| Docs sweep grows into a rewrite | limit WP5 to the enumerated nine sentences, README split, and the update-claim removal |
| Program drifts into feature work (shell/TUI/remote) | section 5.7 fence; anything outside WP1-WP6 goes back to backlog |
| The new `modukit` binary becomes another release artifact with no install story | settle its build/install path in WP4 detail; the demo leg runs it from the build tree |
| The chosen C library carries a license or build system that fights the tutorial | pick a small, permissively licensed, CMake-buildable library; vendor it as a fixture |
| The public package becomes an accidental compatibility promise | version the package separately from the v1 surface; freeze only the C ABI via gate-abi and embed-parity |

## 7. Verification and rehearsal

- Every WP carries a standing gate leg; a WP is not done on prose.
- Program rehearsal at the end: clean clone, bootstrap, scaffold, build, pack,
  install, run, inspect via `--ops`; record the checklist in the adoption proof
  tutorial.
- Sandbox caveat from the 2026-12-11 audit: fdpass tests redden only under the
  audit sandbox; rehearsal runs on a normal machine.

## 8. Process to start work

1. Panel review: DONE 2026-12-11 (four lenses; findings H1-H3 and M1-M3 folded in).
2. Decision points: DONE 2026-12-11, user-adjudicated one by one; all seven = A.
3. Re-panel: DONE 2026-12-11; findings M1-M4 and L1-L5 folded into v2.
4. Per-WP implementation detail: WP5 (9), WP1 (10), WP2 (11), WP3 (12), WP4 (13) and WP6 (14) DONE.
5. Only then: open WP5 (docs-only) and WP1 as the first code slice. WP5 was
   executed on 2026-12-11 (nine-state sweep, README shipped/roadmap split,
   update claim removed); WP1 is next.

Final panel: DONE 2026-12-11 (H1, M1-M3, L1-L3 folded); the plan is a plan of
record. Detail map: 9=WP5, 10=WP1, 11=WP2, 12=WP3, 13=WP4, 14=WP6.

## 9. WP5 implementation detail (EXECUTED 2026-12-11)

Read-only documentation slice; no code. Scope: the nine repo-owned "six-state"
claims, the README capability split, the `update` claim, and the feature-gallery
row that repeats it. Non-goals: donor profiles under `docs/reference/` (they
describe the donors), and the meta documents that quote the debt
(`docs/plans/_archive/kernel-gaps/PLAN.md`, `docs/plans/_archive/bundle-pack/PLAN.md`, `docs/reference/state-gap-analysis-2026-12-11.md`,
this plan) - those keep the word on purpose.

### 9.1 Slice A - six-state sweep (exact list)

Replace the count with eight in wording only; keep each sentence's meaning.

| # | File:line | Current fragment | Change |
|---|---|---|---|
| 1 | `docs/tutorials/01-first-run.md:49` | "the six-state machine of" | "the eight-state machine of" |
| 2 | `docs/modules/00-overview.md:13` | "six states + Failed edge" | "eight states + Failed edge" |
| 3 | `docs/features.md:15` | "Six-state lifecycle + FAILED edge" | "Eight-state lifecycle + FAILED edge" |
| 4 | `docs/architecture.md:111` | "Six-state OSGi-style machine" | "Eight-state OSGi-style machine" |
| 5 | `docs/architecture.md:164` | "validated the six-state" | "validated the eight-state" |
| 6 | `crates/modukit-core/tests/lifecycle_machine.rs:1` | "six-state machine" | "eight-state machine" |
| 7 | `crates/modukit-core/src/lifecycle.rs:1` | "Six-state lifecycle machine" | "Eight-state lifecycle machine" |
| 8 | `crates/modukit-core/src/lib.rs:3` | "Six-state machine" | "Eight-state machine" |
| 9 | `examples/rs/stage1_demo.rs:5` | "walks all six states" | "walks all eight states" |

Acceptance grep (must print nothing):

```bash
grep -rn 'six-state\|six states\|Six-state\|Six states' \
  README.md docs crates examples --include='*.md' --include='*.rs' \
  | grep -v -e 'docs/reference/' -e 'docs/plans/_archive/kernel-gaps/PLAN.md' \
      -e 'docs/plans/_archive/bundle-pack/PLAN.md' -e 'docs/reference/state-gap-analysis-2026-12-11.md' \
      -e 'docs/plans/adoption-closeout/PLAN.md'
```

### 9.2 Slice B - README capability split

Split `## Key capabilities` into two tables. Classification evidence: the
shipped rows have a standing leg or a code anchor; roadmap rows have no
dependency in `Cargo.toml` or no demo leg.

| Row | Classification | Action |
|---|---|---|
| Bundle lifecycle | shipped minus `update` | keep, drop `update` |
| Service registry | shipped | keep |
| Polyglot bindings | shipped (C/C++/Py/JS) | keep; C# stays "unchosen" |
| IPC abstraction | partial | keep; note "local sockets + shared memory shipped; remote transport is roadmap" |
| Capability discovery | partial | keep; note "manifest declaration shipped; platform checks are roadmap" (no windowing/input/GPU checks in `crates/`) |
| Script & sandbox | roadmap | move to the roadmap table (no `mlua`/`quickjs`/`wasmtime` dependency) |
| UI composition | roadmap | move (UI tier demoted, D89-K2) |
| Remote streaming | roadmap | move (Stage 5 not started) |

Keep the `## Development status` paragraph as the authoritative as-built
narrative; the split table is the per-capability view.

### 9.3 Slice C - update claim

- `README.md:37`: remove `/ update` from the lifecycle list.
- `docs/modules/03-lifecycle-state-machine.md` section 9: open it with
  "Status: design only - not implemented in v1 (adoption closeout ruling 5.4)."
  The table below it stays as the design note.
- No other user-facing file claims `update` (checked: README, features,
  tutorials, module 03).

### 9.4 Slice D - feature gallery

- `docs/features.md:15`: the six-state row is the only wrong claim; Slice A fixes it.
- The ConfigAdmin row already says "no demo leg yet"; leave it until WP1 lands
  the config demo leg, then WP1's detail updates the row. Do not claim the leg early.
- Every other "Run it" cell names an existing demo leg; no change.

### 9.5 Gates and rollback

- Gates: `bash scripts/check-promises.sh`, `bash scripts/check-doc-refs.sh`,
  `bash scripts/gate-i18n.sh`; manual review of the two README tables against
  the mapping above.
- Rollback: docs-only; `git revert` the WP5 commit or restore the touched
  files. No code, schema or generated layer is involved.

### 9.6 Acceptance checklist

- [ ] The nine places in 9.1 are changed; the acceptance grep prints nothing.
- [ ] README shows a shipped table and a roadmap table with the mapping above.
- [ ] `update` is gone from the README lifecycle row; module 03 carries the design-only line.
- [ ] The feature-gallery lifecycle row reads eight-state.
- [ ] The three gates are green; donor profiles and meta documents are untouched.

### 9.7 Risks

- Moving README rows can break relative links; keep every link target verbatim
  and let `check-doc-refs` prove it.
- The split can drift from the "Development status" paragraph; that paragraph
  stays the source of truth, the tables are its per-row projection.
- WP1's config demo leg makes the gallery ConfigAdmin row stale later; WP1's
  detail owns that edit, not WP5.

## 10. WP1 implementation detail

Executes `docs/plans/_archive/kernel-gaps/PLAN.md` K1-K6. Code plus tests plus one demo leg; the
nine "six-state" sentences are NOT here - WP5 section 9.1 owns the prose sweep,
so K3's doc half is limited to policy/state semantics.

### 10.1 Slice order and landing

Order K2 -> K1 -> K3 -> K4 -> K5 -> K6. K2 first because K1's decisive claim
needs a two-bundle harness to exist.

| Slice | Landing | Decisive proof | Gate |
|---|---|---|---|
| K2 harness | new fixture crate `test-bundles/rs/provider/` (Cargo + lib) registered as a workspace member and in the lane table/census; new test `crates/modukit-core/tests/two_bundle.rs` | one kernel installs provider AND consumer; provider start makes the consumer ACTIVE when the call returns, with no manual `dm_drain` in the test | cargo test + lane-table + census |
| K1 wait semantics | `crates/modukit-core/src/kernel.rs` (missing-dep branch parks `Resolved`; public verb tails call `dm_drain`; `--ops=dm` present flag), `crates/modukit-core/src/dm.rs` (policy set `Wait` default + `FailFast`; `Fallback` deleted); new `crates/modukit-core/tests/dependency_wait.rs` | consumer ACTIVE on the provider's `start` return; manual `start` while waiting returns `DEPENDENCY_MISSING`; nested drain case under the existing `dm_depth` guard | cargo test + two-bundle test + full check.sh |
| K3 docs | `docs/modules/02-service-model.md` §2 (Wait default), `docs/modules/03-lifecycle-state-machine.md` §1 (`Resolved` may be waiting; `Failed` = real failure), `docs/modules/05-manifest-and-deployment.md` (policy field is real) | the three sections read true against the code | gate-docs + doc-refs |
| K4 config landing | `crates/modukit-core/src/wiring.rs` (kernel learns the install root), `crates/modukit-core/src/bundle.rs` (installer data dir), `crates/modukit-core/src/config.rs` (root-aware store), construction order in `crates/modukit-core/tests/bundle_install.rs`; new `crates/modukit-core/tests/config_landing.rs`; `docs/features.md` ConfigAdmin row points at the new leg | install -> set_config -> uninstall -> the `<data>/<id>/` directory (with the config) is gone | cargo test + the new test + stage demos cold |
| K5 manifest defaults | `crates/modukit-core/src/manifest.rs` (`[config]` defaults), parser round-trip test, one fixture manifest carrying defaults | a `[config]` section round-trips; printed defaults match the file | cargo test |
| K6 closure | `docs/plans/_archive/bundle-pack/PLAN.md` gap ledger flips to RESOLVED with the landing commits; H3 stays labelled (a bundle still cannot read its config) | the ledger reads true; H3 still marked out | full check.sh |

### 10.2 The config demo leg (new gate)

K4 needs a standing leg, not a test-only claim:

- Extend `examples/rs/config_demo.rs` (today it uses a temp-dir `ConfigAdmin`,
  so it does NOT cover the kernel path) to install a real bundle, set a
  `config_live` key, observe the `config/<bundle-id>` bus event, and uninstall.
- New `scripts/demo-wave2-config.sh` with a `DEMO_CONFIG_SABOTAGE=1` lever
  (omit the event or keep the dir; the leg must redden).
- Register it in `scripts/demo.sh` (the router) and in `scripts/check.sh` as a
  PASS-line leg, same grammar as the other wave-2 legs. Update
  `scripts/check.sh --list` expectations and the gate census.
- Update `docs/features.md` ConfigAdmin row to name the leg (it currently says
  "no demo leg yet").

### 10.3 Rollback

- K2 is additive: revert the crate + test + lane row.
- K1 is a behaviour change: revert the commit; every test that expected
  `FAILED` on a missing dependency must be re-read, not mechanically flipped.
- K4 changes a constructor seam: own commit; revert restores the old shared
  config path. No on-disk migration is promised either way.
- K5 is additive parser surface; K6 is docs-only. Both revert cleanly.

### 10.4 Acceptance checklist

- [x] Two-bundle test installs both in one kernel and the consumer reaches ACTIVE on the provider `start` return, without a manual drain.
- [x] Manual `start` while waiting is refused with `DEPENDENCY_MISSING`; `--ops=dm` shows `present: false`.
- [x] Policy set is `Wait` default + `FailFast`; `Fallback` is gone; `Failed` means real failure only.
- [x] Public verb tails drain; the nested case is covered under `dm_depth` (the chain test).
- [x] Config landing test: install -> set -> uninstall leaves no `<data>/<id>/` directory.
- [x] The config demo leg runs in check.sh with its sabotage lever proven red (`demo-wave2-config`).
- [x] The `docs/features.md` ConfigAdmin row names the config demo leg.
- [x] A `[config]` manifest fixture round-trips and its defaults match.
- [x] Modules 02/03/05 read true; the nine sentences were already fixed by WP5.
- [x] The bundle-pack gap ledger flips to RESOLVED; H3 stays labelled.
- [ ] Full check.sh is green on a normal machine. (Not claimed from the audit sandbox: fdpass tests redden on `ftruncate EPERM` there; run it on the rehearsal box.)

### 10.5 Risks

- `Resolved` now means both "stopped, restartable" and "waiting"; `--ops=dm`'s
  `present` column and the docs must disambiguate, or an operator will misread it.
- Verb-tail advancement widens every lifecycle call (a `stop` may advance
  another bundle); the `dm_depth` guard and a nested test are mandatory.
- Narrowing `Failed` breaks tests that expected FAILED on a missing dependency;
  re-read each one.
- K4's seam is a constructor change rippling into hosts, examples and tests;
  keep it its own commit.
- No count-lint (R5): the prose debt can return; WP5's sweep is the only fix.

## 11. WP2 implementation detail

Executes `docs/plans/_archive/bundle-pack/PLAN.md` W1-W6: build outputs become complete
bundles; identity comes from the build config (never from loading the
artifact); descriptor strings are generated from the same value; one pack core
with thin adapters; install consumes the build-tree directory.

Boundaries: WP1 owns the resolve/install semantics (wait states, config
landing), WP2 owns the pack/install layout; the two share installer files, so
the default is WP1 first, WP2 second, one seam at a time. WP3 consumes the
layout; WP4 templates consume the pack adapter. Script and exe bundles stay out
(their absolute runner path is a site fact); D55 privatization, the object
store, signing and the tool pool (graph/inspect/deploy) stay candidates.

### 11.1 Slices

| Slice | Landing | Decisive proof | Gate |
|---|---|---|---|
| W1 pack core | `crates/modukit-core/src/pack.rs`: walk a directory, hash every member with the same sha256 module the installer verifies with, write `modukit.toml`, re-parse it through `Manifest::from_toml_str` + `bundle_files::parse` before returning; never loads the artifact | unit tests: a fake artifact (arbitrary bytes named `.so`) packs successfully (proves no load); a silent id fails typed; re-pack is idempotent | cargo test + clippy |
| W2 pack/install bin | new `crates/modukit-bundle/` bin with `pack` and `install`; `install` is a thin wrapper over the existing `BundleInstaller` (D28: stage/verify/rename), never a re-implementation | integration on a scratch root: pack -> install -> resolve -> start | D28 tests + install green |
| W3 identity generation | `templates/bundle_identity.h.in` + cmake `configure_file` + cargo `build.rs`; the 13 fixtures stop hand-writing id/version | every m1/m2/wave2 leg still starts; descriptors match manifests by construction | demo legs + full check.sh |
| W4 adapters | `cmake/ModuKitBundlePack.cmake` attaches a POST_BUILD pack step to the packable cmake bundle targets (today: `cpp-example`, `cpp-busv2`, `c-example`, `t1-hello`, `t2-echo`, `t3-bus`, `t7-compose`); negative fixtures (`cpp-bad`, `bad`, `liar`) are excluded. The cargo side packs the shippable rs fixture copies; test-only fixtures (the WP1 `provider` fixture, `bad`, `liar`) are excluded; `--id`/`--version` flags documented | every `build/presets/<preset>/bundles/<name>/` carries a `modukit.toml`; a cold rebuild from an empty tree reproduces them; an absent directory prints skip and is not counted green | the census runs in the full `cmake-smoke` leg, not the configure-only fast leg; `ls` evidence |
| W5 verify + docs | `verify` subcommand (native only; prints "skipped: artifact not loadable here" instead of failing); `docs/env.md` gains the build-output path and the install-moves-the-directory sentence; module 05 §4 gains the trust-boundary paragraph; the m1 leg asserts manifest presence and hash validity | native verify passes; a fake non-loadable artifact asserts the skip note (no dlopen); m1 reddens on a stale pair | demo legs + full check.sh |
| W6 closure rehearsal | no new code; from a clean checkout: bootstrap -> configure/build (which packs) -> install -> resolve -> start -> stop -> uninstall on a scratch root | the rehearsal log is the acceptance evidence; it runs exactly the commands the docs teach | the rehearsal log + full check.sh |

### 11.2 Cross-WP boundaries

- WP1's K2 harness and WP2's W2 both touch installer behaviour; keep the
  default serial order (WP1 then WP2) so only one contract moves at a time.
- WP2 must NOT implement config semantics (H1/H2 stay in WP1): the packer only
  writes what the manifest schema already holds.
- WP3 consumes `bundles/<name>/modukit.toml` and the install layout; WP4
  templates call the same adapter; WP6 rehearses this exact path.
- `modukit-bundle` (pack/install tool) and the WP4 `modukit` (dev CLI) stay
  separate binaries for now; merging them is a WP4-detail option, not a WP2
  decision.

### 11.3 Rollback

- W1 is a new module; W2 a new bin; both revert cleanly.
- W3 changes the fixtures the m1/m2/wave2 legs build and adds a generated
  header under `build/` (gitignored): revert the commit and the fixtures
  hand-write identity again.
- W4 adapters are additive; a stale `modukit.toml` is caught by the POST_BUILD
  re-pack plus the W5 m1 assertion.
- W5 is optional-surface + docs; W6 is a rehearsal log. No data migration is
  involved; only newly built bundles get the new layout.

### 11.4 Acceptance checklist

- [ ] A fake artifact packs successfully; pack never loads the artifact.
- [ ] A silent id fails typed; re-pack is idempotent.
- [ ] Scratch root: pack -> install -> resolve -> start works.
- [ ] The fixtures built by the m1/m2/wave2 legs no longer hand-write id/version; all bundles still start.
- [ ] Every `build/presets/<preset>/bundles/<name>/` carries `modukit.toml`; a cold rebuild reproduces it.
- [ ] `verify` passes natively and prints the skip note on a cross build; m1 asserts manifest + hash.
- [ ] `docs/env.md` and module 05 §4 carry the layout and trust-boundary text.
- [ ] The W6 rehearsal log exists and follows clean-checkout -> build/pack -> install.
- [ ] Full check.sh is green on a normal machine.

### 11.5 Risks

- A stale `modukit.toml` after a rebuild: POST_BUILD re-packs on every build;
  the W5 m1 assertion catches a stale pair at gate time.
- Pack must run before any consumer reads the manifest: the adapter's
  dependency edge makes the order structural, not temporal.
- `configure_file` adds one generated header per bundle: it is a build
  artifact, gitignored, and matches the existing embed-face pattern.
- Cross-compilation: pack never loads (fake-artifact test proves it); install
  runs on the target and may dlopen; verify skips with a printed note.
- Script/exe bundles are excluded on purpose; do not let a "pack everything"
  convenience pull their absolute runner paths into the build fact.
- The packable cmake target list is the single source in
  `cmake/ModuKitBundlePack.cmake`; negative fixtures (`cpp-bad`, `bad`,
  `liar`) are excluded, so the pack plan's "8 targets" resolves to that
  enumerated set. The same exclusion applies to the rs side: the WP1
  `provider` fixture is test-only and never packed.

## 12. WP3 implementation detail

Defines the public package, installs it, proves an out-of-tree consumer. The
"top unknown" from WP3's row is resolved here by naming the real targets.

### 12.1 What is public today

| Artifact | Reality |
|---|---|
| `modukit-core-static` | the staticlib lane handle (`cmake/ModuKitPolyOrchCrates.cmake:101-113`); carries the C ABI |
| `modukit_cpp` | header-only INTERFACE target (`bindings/cpp/CMakeLists.txt:93-100`); includes generated headers and links the build-only `modukit-demo-gencode` |
| `libmodukit_core.so` | cdylib from `crate-type = ["rlib","staticlib","cdylib"]`; the ctypes/napi loader exit |
| headers | `contracts/modukit_embed.h`, `contracts/modukit_bundle.h` |
| version | workspace `0.1.0`; the package version is independent of the v1 surface |

Exported package (namespaced targets and install tree):

```
ModuKit::core     static C ABI library
ModuKit::embed    cdylib (optional component)
ModuKit::cpp      header-only C++ face (generated headers installed)

include/modukit/modukit_embed.h
include/modukit/modukit_bundle.h
include/modukit/cpp/...                 generated C++ shelf headers
lib/libmodukit_core.a                  (Windows: modukit_core_static.lib)
lib/libmodukit_core.so                 (Windows: modukit_core.dll + import lib)
lib/cmake/ModuKit/ModuKitConfig.cmake
lib/cmake/ModuKit/ModuKitConfigVersion.cmake
lib/cmake/ModuKit/ModuKitTargets.cmake
lib/pkgconfig/modukit.pc
```

The Windows naming collision is the resolved "top unknown": the staticlib and
the cdylib import library both default to `modukit_core.lib`. Install the
static one as `modukit_core_static.lib` and point `ModuKit::core` at it; point
`ModuKit::embed` at the DLL import library. Document the rename in `env.md`.

### 12.2 Mechanics

- Add `cmake/ModuKitPackage.cmake`: `install(TARGETS ... EXPORT ModuKitTargets)`
  for the C++ INTERFACE target; install headers; install the staticlib and
  cdylib by their actual lane output path (do not guess a preset path - the
  lane artifact path is the source of truth).
- `ModuKit::cpp` must install the headers produced by `modukit-demo-gencode`
  at build time; never export the generator target (build-only).
- `configure_file` a `modukit.pc.in` into `lib/pkgconfig/modukit.pc`:
  `Cflags: -I${includedir}`, `Libs: -L${libdir} -lmodukit_core`; `Libs.private`
  starts with `-ldl -lpthread -lm` on Linux and is corrected from the first
  consumer link error on Windows.
- `ModuKitConfigVersion.cmake` uses `SameMinorVersion` (the package is 0.x;
  `SameMajorVersion` is too loose at major 0).
- Out-of-tree proof: `examples/external-consumer/` with its own `CMakeLists.txt`,
  configured from a separate build dir with `CMAKE_PREFIX_PATH=<install prefix>`;
  it must not inherit any parent variable. A second tiny consumer compiles with
  `pkg-config --cflags --libs modukit`.

### 12.3 Slices

| Slice | Landing | Decisive proof | Gate |
|---|---|---|---|
| P1 core package | `cmake/ModuKitPackage.cmake`, headers install, `ModuKit::core`, config + version files | out-of-tree consumer configures with `find_package(ModuKit REQUIRED COMPONENTS core)`, links, installs one bundle, runs | full `cmake-smoke` leg |
| P2 C++ component | generated-header install + `ModuKit::cpp` INTERFACE | the same consumer builds a C++ host from the installed package | full `cmake-smoke` leg |
| P3 cdylib + pkg-config + Windows naming | `ModuKit::embed`, `modukit.pc.in`, the static rename rule | a C consumer builds via pkg-config; the Windows name pair has no collision | full leg + a naming check |
| P4 docs | `docs/env.md` gains the install tree + the rename; tutorial 05 gains a "use it as a dependency" section | a reader can follow the consumer commands verbatim | doc-refs + gate-docs |

### 12.4 Rollback

Install rules are additive; reverting removes the package and changes no runtime
behaviour. The static rename is install-time only. No v1 surface is touched.

### 12.5 Acceptance checklist (EXECUTED 2026-12-11)

Recorded deviations: the package defines its imported targets in
`ModuKitConfig.cmake` directly (the lane artifacts are not CMake targets, so
there is no `install(EXPORT)` file); the `cpp` component installs only the
self-contained `modukit_embed.hpp` (the protobuf message face stays
build-side - protobuf is not a package dependency).

- [x] `cmake --install` produces the tree in 12.1.
- [x] An out-of-tree C consumer configures via `find_package`, links, and runs.
- [x] An out-of-tree C++ consumer uses `ModuKit::cpp` and runs.
- [x] A pkg-config consumer compiles and links.
- [ ] On Windows the static and import libraries have distinct names. (Rule implemented: static installed as `modukit_core_static.lib`; the consumer census has the Windows branch - awaiting its first Windows run.)
- [x] gate-abi and embed-parity stay green; the exported header set equals the gate-abi set.
- [x] A single installed header compiles alone (self-contained).
- [x] No v1 surface change.

### 12.6 Risks

- `ModuKit::cpp` depends on the build-only generator; installing generated
  headers is the fix, and a self-containment check (compile one header alone)
  proves it.
- Windows static/import name collision; the rename rule is the mitigation.
- Rust staticlib system libraries differ per platform; derive `Libs.private`
  from the first real link error, never from memory.
- The PolyOrch lane's artifact path is preset-dependent; install must read the
  built artifact, not a hardcoded path.
- A consumer that inherits parent variables proves nothing; configure it from a
  separate directory with only `CMAKE_PREFIX_PATH`.

## 13. WP4 implementation detail (EXECUTED 2026-12-11)

One CLI with `new <band>`, `doctor`, `version`; templates that build, pack,
install and run without hand edits; one standing demo leg. The panel's OPEN
"crate/bin location" is settled here: `crates/modukit-cli`, `[[bin]] name =
"modukit"`, workspace member, lane-table exception (bin, no lane).

### 13.1 CLI home and commands

- New crate `crates/modukit-cli` with `[[bin]] name = "modukit"`. It does not
  depend on `modukit-runtime`; the runtime bins stay runtime. Templates are
  embedded with `include_str!` (no new dependency), and the two runtime skins
  (`bindings/py/bundle_runtime.py`, `bindings/js/bundle_runtime.mjs`) are
  embedded the same way, so the binary is self-contained after install.
- `modukit.sh` stays a pure pixi passthrough; the docs say "`modukit` is the
  tool, `modukit.sh` is the wrapper".
- Commands:
  - `modukit new <band> <dir>` - refuse a non-empty directory; bands `c`,
    `cpp`, `py`, `js`;
  - `modukit doctor [--prefix <dir>]` - environment checks, prints PASS/FAIL, exit 1 on any FAIL;
  - `modukit version` - CLI version, package version (0.1.0), and the
    HostEmbedV1 ABI version.
- Exit codes: 0 ok, 2 usage, 1 environment/template failure.

### 13.2 Templates (band-specific, no hand edits)

| Band | Template ships | Manifest source | Run proof |
|---|---|---|---|
| C | `CMakeLists.txt` (find_package(ModuKit COMPONENTS core), shared lib, `MODUKIT_BUNDLE_ID/VERSION`, pack adapter) + `src/bundle.c` + a minimal `host.c` | the packer writes `modukit.toml` (WP2); the template never hand-writes it | the generated host installs and starts the bundle |
| C++ | same with `ModuKit::cpp` + `src/bundle.cc` + `host.cc` | the packer writes it | the generated host installs and starts it |
| Python | `modukit.toml` (`kind="exe"`, artifact, absolute `runner`) + `echo.py` + the runtime skin embedded in the CLI | `new` writes it (no packer for exe) | `modukit-host <manifest>` starts it |
| JS | same with the embedded runtime skin and an absolute node runner | `new` writes it | `modukit-host <manifest>` starts it |

- The C/C++ manifest is produced by the build (WP2), so identity is written
  once in the CMake properties.
- The Python/JS manifest needs an **absolute** runner path: `new` resolves
  `python3`/`node` from PATH and writes it; a missing interpreter fails with a
  clear message. `doctor` re-checks.
- Template paths are `/`-separated; Windows gets quoted paths with forward
  slashes.

### 13.3 Doctor

Checks in order, each a PASS/FAIL line: pixi on PATH; cargo/rustc at or above
MSRV 1.88; protoc; cmake; python3 and node (reported per band); the installed
package prefix for C/C++ (`--prefix <dir>` or `CMAKE_PREFIX_PATH`, and it prints
which one was used). Doctor modifies nothing.

### 13.4 The demo leg

- `scripts/demo-cli.sh` with a temp root under `out/cli-scratch`:
  `modukit new c` -> configure/build (packs) -> install into a scratch root ->
  run the generated host; then `modukit new py` -> `modukit-host <manifest>`.
- `DEMO_CLI_SABOTAGE=1` corrupts one template value (a wrong id) and the leg
  must redden.
- Auto-skip with a printed note when the installed package is absent (WP3 not
  yet landed); a skip is not a green.
- Register the leg in `scripts/demo.sh` and `scripts/check.sh`; add the CLAM
  line to `--list` and the gate census.

### 13.5 Slices

| Slice | Delivers | Gate |
|---|---|---|
| Q1 | crate skeleton, `version`, `doctor` | cargo test + a doctor run with a known-good environment |
| Q2 | C template + host + scaffold/build/pack/install/run | the new demo leg (C path) |
| Q3 | C++ template + host | the same leg (C++ path) |
| Q4 | Python and JS templates (manifest + runner resolution + runtime copy) | the leg's `modukit-host` path |
| Q5 | demo leg + router + check.sh + sabotage lever | full check.sh |
| Q6 | docs: tutorial 01/02 gain the one-command quickstart; README points at it | doc-refs + gate-docs |

### 13.6 Rollback

New crate + templates + one demo leg; reverting removes all three. No runtime
or package surface changes.

### 13.7 Acceptance checklist (ticked 2026-12-11)

- [x] `modukit new c` / `cpp` / `py` / `js` each produce a project that builds, packs (dl bands), installs and runs without hand edits - `scripts/demo-cli.sh` walks all four bands.
- [x] The C/C++ manifests are produced by the packer; no hand-written id/version in the template - the id lives once in the generated CMake property; the templates carry no `modukit.toml`.
- [x] Python/JS manifests carry absolute runners resolved at scaffold time; a missing interpreter fails clearly - `require_runner` resolves from PATH; `doctor` re-checks both.
- [x] `modukit doctor` reports every check and exits 1 on any FAIL - eight rows (pixi, cargo, rustc/MSRV, protoc, cmake, python3, node, package prefix), all printed.
- [x] `modukit version` prints CLI, package and ABI versions - three lines, ABI from `modukit-core::embed_abi`.
- [x] The demo leg runs in check.sh and its sabotage lever reddens - `demo-cli` registered in `--list`/twins/census; the service-id lever reds the host inline, and `DEMO_CLI_SABOTAGE=1` reds the whole leg.
- [x] A skip (package absent) is printed and never counted as green - the leg builds its own package prefix, and prints a loud SKIP only when an instrument is absent (no cmake/cargo/python3/node/PolyOrch).
- [x] Tutorials 01/02 show the one-command path; README points at it - chapter 01 "The other 60 seconds", chapter 02 "The one-command path", README Quickstart row; `pixi run modukit <verb>` is the task.

### 13.8 Risks

- Template rot: the demo leg scaffolds on every gate run, so a stale template
  reddens immediately.
- Absolute runner paths are site facts: `new` resolves them, `doctor` re-checks,
  and the docs say why.
- Windows quoting/paths: templates use forward slashes and quoted paths.
- Embedded templates enlarge the binary slightly; `include_str!` avoids a new
  dependency.
- `modukit` (tool) vs `modukit.sh` (wrapper): the docs name both; do not add a
  second command table to the wrapper.
- WP4 depends on WP2 (pack) and WP3 (package); the leg auto-skips until both
  land.
- The installed CLI has no repository access: both runtime skins are embedded
  at build time, so `new py/js` writes them without reading `bindings/`.

## 14. WP6 implementation detail (EXECUTED 2026-12-14)

The adoption proof: wrap an existing C library, prove the Python script path,
compose a two-bundle application, write the tutorials, and rehearse from a clean
clone. Depends on WP1 (wait semantics), WP2 (pack), WP3 (package), WP4 (CLI).
The library picked for Slice A is cJSON 1.7.18 (MIT); the Python proof wraps a
pure-stdlib module (`json` normalization).

### 14.1 Slice A - wrap an existing C library

- `examples/wrap-c-library/`: `third_party/<lib>/` (vendored with its license
  file), `src/bundle.c` (a thin adapter that calls the library and registers one
  service), `CMakeLists.txt` (`find_package(ModuKit COMPONENTS core)` + the pack
  adapter + bundle id/version properties), and `host.c` (install -> start ->
  service_call -> stop -> uninstall).
- Library pick criteria: small, permissively licensed, CMake-buildable, not a
  toy. Candidate set: cJSON (MIT), utf8proc (MIT), miniz (MIT); pick one when
  executing and record the license plus the source pin in `NOTICE` and the
  tutorial.
- Gate: `scripts/demo-wrap-c.sh` builds, packs, installs into a scratch root,
  calls the service, and proves the library output; a sabotage lever (wrong id
  or a tampered hash) must redden.

### 14.2 Slice B - Python second proof

- `examples/wrap-py-app/`: a small existing pure-stdlib Python module wrapped as
  a script bundle (`kind="exe"`, absolute runner; `bundle.py` locates the one
  runtime skin `bindings/py/bundle_runtime.py` at run time, the way the test
  bundles do - no copy), started by `modukit-host <manifest>`.
- Gate: `scripts/demo-wrap-py.sh` runs the module through the wire and proves a
  service response; a sabotage lever (wrong runner or a broken import) reddens.
- This proves the process-band story for teams whose code is already Python; it
  does not replace the C proof of the dl/C-ABI path.

### 14.3 Slice C - two-bundle application

- `examples/two-bundle-app/`: the Slice A bundle becomes the provider; a small
  C consumer bundle requires its service; `host.c` installs both.
- Order proof: install consumer first (it parks `Resolved` under WP1's wait
  semantics; a manual `start` is refused), then install/start the provider, and
  the consumer becomes `ACTIVE` on the provider's start return.
- Gate: `scripts/demo-two-bundle.sh` proves both orders and the refusal; a
  sabotage lever (omit the provider) must leave the consumer `Resolved` and the
  leg red.
- Amended 2026-12-14 (D113): the leg also asserts that the consumer's own
  service answers by its id while the provider is live. Before D113 the embed
  call door reached only the first-registered native service.

### 14.4 Slice D - tutorials and rehearsal

- `docs/tutorials/07-wrap-your-library.md`: the C wrap (Slice A) and the Python
  second proof (Slice B); every command is a standing leg.
- `docs/tutorials/08-compose-and-rehearse.md`: the two-bundle app (Slice C) and
  the clean-clone rehearsal checklist.
- Update `docs/tutorials/README.md` (chapter rows) and `book/toc.toml` (Tutorials
  group) so the book stays consistent.
- `scripts/rehearsal-adoption.sh` (not a fast-gate leg): runs the individual
  legs in order on a clean clone - stage1, stage4-m1, wave2-py, demo-cli,
  demo-wrap-c, demo-wrap-py, demo-two-bundle - and prints the checklist. Its
  output is the recorded acceptance evidence.

### 14.5 Slices and gates

| Slice | Delivers | Gate |
|---|---|---|
| A | wrap-c example + demo leg | `demo-wrap-c` in check.sh |
| B | wrap-py example + demo leg | `demo-wrap-py` in check.sh |
| C | two-bundle app + demo leg | `demo-two-bundle` in check.sh |
| D | tutorials 07/08 + README/toc + rehearsal script | doc-refs + book-check + the rehearsal log |

Every new leg updates `scripts/check.sh --list`, the generated CONSTRAINTS
region, and the gate census; a skip is never a green.

### 14.6 Rollback

Examples, tutorials and one rehearsal script are additive; revert removes them.
No runtime, package or kernel surface changes. The vendored library's `NOTICE`
line goes with the same commit.

### 14.7 Acceptance checklist (ticked 2026-12-14)

- [x] The wrapped C library builds, packs, installs, and its service returns the library's real output - cJSON 1.7.18 in `examples/wrap-c-library/`; `demo-wrap-c` asserts `{"keys":3,"sum":6}`.
- [x] The Python script bundle runs through the wire and answers a service call - `examples/wrap-py-app/` on the embed-sup rung; `demo-wrap-py` asserts the stdlib-normalized JSON.
- [x] Two-bundle order proof: consumer `Resolved` first, `ACTIVE` on the provider start return, manual start refused while waiting - `examples/two-bundle-app/`; `demo-two-bundle`.
- [x] The sabotage levers for wrap-c, wrap-py and two-bundle all redden - tampered artifact byte, bogus runner, omitted provider; each replayed inline every run and observed externally.
- [x] The three new legs are registered in `--list` and CONSTRAINTS - plus check.sh leg blocks, ctest twins and the per-name census.
- [x] Tutorial 07/08 commands match the legs; the book builds; the tutorials README and toc list both chapters - the toc's Tutorials group is `glob = "docs/tutorials/*.md"`, so the new files enter automatically (no row edit needed).
- [x] The rehearsal script runs the legs in order on a clean clone and its log is recorded - `scripts/rehearsal-adoption.sh` (not a fast-gate leg); its run is recorded in `history-archive.md`.
- [x] `NOTICE` carries the vendored library's license and pin - root NOTICE paragraph + `examples/wrap-c-library/NOTICE` (tag, tarball sha256, file hashes).

### 14.8 Risks

- The vendored library's license/size: pick a small permissive one and record the
  attribution; do not vendor a second build system.
- Tutorial drift: every command must be a standing leg; a chapter that cannot be
  replayed is a defect.
- The two-bundle proof depends on WP1's wait semantics; run WP6 after WP1 or the
  order assertion will fail for the wrong reason.
- The clean-clone rehearsal needs bootstrap/network and cannot run in the audit
  sandbox; it is manual evidence, not a gate leg.
- Book/toc and tutorials README must be updated in the same commit, or doc-refs
  or book-check will redden.

## 15. References

- `docs/reference/state-gap-analysis-2026-12-11.md` - snapshot and evidence.
- `docs/plans/_archive/kernel-gaps/PLAN.md` - WP1 plan of record.
- `docs/plans/_archive/bundle-pack/PLAN.md` - WP2 plan of record.
- `docs/architecture.md` section 12 - roadmap and non-goals.
- `docs/plans/_archive/onboarding/PLAN.md` - tutorial and band discipline.
