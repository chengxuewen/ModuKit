# Adoption closeout program - plan DRAFT

> STATUS: DRAFT v2, 2026-12-11. NOT a plan of record. Panel review and re-panel
> done; the seven decision points in section 5 were user-adjudicated one by one
> (all A). Awaiting per-WP implementation detail. No code work starts before
> section 8 closes. Companion snapshot: `docs/state-gap-analysis-2026-12-11.md`.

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
| WP1 Semantic debt | Execute `docs/kernel-gaps-plan.md` K1-K6: missing dependency parks `Resolved`; `Wait`/`FailFast`; advancement in the caller stack; provider fixture + two-bundle harness; config path wiring and `set_config` tests; no build-time content addressing | core kernel + tests | check.sh legs + the new two-bundle test + a config demo leg | none |
| WP2 Packaging | Execute `docs/bundle-pack-plan.md` W1-W6: build outputs become complete bundles (manifest + sha256 + resources); descriptor strings generated; one pack core + thin adapters; install consumes the directory | build graph + installer | a demo leg that installs from the build-tree bundle; regen/install parity | none |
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
4. Per-WP implementation detail: file-level landing, gate additions, rollback.
5. Only then: open WP5 (docs-only) and WP1 as the first code slice.

## 9. References

- `docs/state-gap-analysis-2026-12-11.md` - snapshot and evidence.
- `docs/kernel-gaps-plan.md` - WP1 plan of record.
- `docs/bundle-pack-plan.md` - WP2 plan of record.
- `docs/architecture.md` section 12 - roadmap and non-goals.
- `docs/onboarding-plan.md` - tutorial and band discipline.
