# Adoption closeout program - plan DRAFT

> STATUS: DRAFT v0, 2026-12-11. NOT a plan of record. Awaiting panel review,
> one-by-one adjudication of the decision points in section 5, a re-panel, and
> per-WP implementation detail. No code work starts before section 8 closes.
> Companion snapshot: `docs/state-gap-analysis-2026-12-11.md`.

## 0. Why this program

The kernel and its polyglot faces work; what blocks adoption is the last mile:
a built artifact is not an installable bundle, an external CMake project cannot
consume the kernel, a beginner has no scaffold, and several documents still
describe the system differently from what it does. Two adjudicated plans cover
the two largest pieces but neither is executed, and three P0 gaps have no plan
at all. This program closes those, then proves the whole path end to end.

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
| WP3 External consumption | CMake `install(EXPORT)` + `find_package(ModuKit)` + pkg-config; an out-of-tree consumer that links the kernel and installs one bundle | root CMake + cmake/ | cmake-smoke gains an out-of-tree consumer test | WP2 (bundle layout) |
| WP4 Scaffolding and doctor | One CLI with `new <band>` (C/C++/Python/JS), `doctor`, `version`; templates that build, pack and install without hand edits | new `modukit` bin (candidate home, see 5.3) | a demo leg that scaffolds into a temp dir, builds, packs, installs and runs | WP2 + WP3 |
| WP5 Documentation truth | Fix the nine "six-state" sentences; split README capabilities into shipped vs roadmap; resolve the `update` claim; add the config demo leg; refresh feature-gallery claims | docs/ + README | check-promises + doc-refs + the config demo leg; manual count review | none (starts first) |
| WP6 Adoption proof | Wrap an existing C library as a bundle; compose a two-bundle application; a wrap-your-library tutorial; a clean-clone onboarding rehearsal | examples/ + docs/tutorials | the new legs run in check.sh; the rehearsal checklist is recorded | WP2 + WP3 + WP4 |

## 3. Order

Start WP5 immediately (docs-only, independent). Then WP1, WP2, WP3, WP4, WP6.
WP1 and WP2 may run in parallel only if their kernel/installer seams do not
collide; the default is serial to keep the rehearsal honest. The two-bundle
harness from WP1 is consumed by WP6; the export shape from WP3 is consumed by
the WP4 templates; the bundle layout from WP2 is the input to both.

## 4. Program definition of done

1. A clean machine can run `./bootstrap.sh` then `pixi run demo stage1` green.
2. An out-of-tree CMake project can `find_package(ModuKit)`, link, install one
   bundle and run it.
3. `modukit new c` (and the other bands) produces a project that builds, packs,
   installs and runs without hand edits.
4. Repo-owned docs contain zero "six-state" claims, the README capability table
   separates shipped from roadmap, and the config demo leg is green.
5. The wrap-an-existing-library example and the two-bundle application both run
   as standing gate legs.
6. `bash scripts/check.sh` is green on a normal (non-sandboxed) machine.

## 5. Decision points to adjudicate (one by one)

| # | Decision | Options | Recommendation |
|---|---|---|---|
| 5.1 | Program shape | A umbrella ledger referencing WP1/WP2; B merge everything into bundle-pack; C three independent plans | A: one adoption narrative, no duplication of adjudicated content |
| 5.2 | External consumption shape (WP3) | A CMake export + pkg-config; B Conan first; C both at once | A: matches the repo's CMake graph; Conan is a later packaging surface |
| 5.3 | CLI home (WP4) | A new `modukit` Rust bin; B extend `modukit-host`; C script/pixi task | A: durable home for later shell/TUI; the passthrough stays untouched |
| 5.4 | `update` claim | A remove from README now; B implement an update verb in WP1 | A: update semantics need their own volume; the claim is the debt |
| 5.5 | Six-state fix | A hand-edit the nine sentences; B add a count-lint | A: kernel-gaps R5 already ruled no count-lint |
| 5.6 | First adoption proof (WP6) | A wrap a C library; B wrap a C++ library; C package an existing Python app | A first, with the Python script bundle as the second proof |
| 5.7 | Scope fence | A close at WP6; B also add a read-only shell/TUI; C also start remote services | A: keep the program about adoption; the other two stay P2 |

## 6. Risks

| Risk | Mitigation |
|---|---|
| WP2 changes the install contract while WP1 changes dependency states; both touch resolve/install | serial order, one seam at a time, the two-bundle harness lands before WP2's installer change |
| Export surface leaks internal crate layout into a public contract | export only the C ABI header + static library + generated faces; freeze via gate-abi and embed-parity |
| Scaffold templates rot when the pack layout changes | templates generated from the same fixture the gate leg builds; the leg scaffolds and runs on every gate |
| Docs sweep grows into a rewrite | limit WP5 to the enumerated nine sentences, README split, config demo, update claim |
| Program drifts into feature work (shell/TUI/remote) | section 5.7 fence; anything outside WP1-WP6 goes back to backlog |

## 7. Verification and rehearsal

- Every WP carries a standing gate leg; a WP is not done on prose.
- Program rehearsal at the end: clean clone, bootstrap, scaffold, build, pack,
  install, run, inspect via `--ops`; record the checklist in the adoption proof
  tutorial.
- Sandbox caveat from the 2026-12-11 audit: fdpass tests redden only under the
  audit sandbox; rehearsal runs on a normal machine.

## 8. Process to start work

1. Panel review of this DRAFT (architecture, build/adoption, docs lenses).
2. `adjudication-walkthrough` over 5.1-5.7, one at a time; rulings recorded in
   this document and the decision ledger if they rise to D-level.
3. Re-panel on the revised draft; fold conflicts.
4. Per-WP implementation detail: file-level landing, gate additions, rollback.
5. Only then: open WP5 (docs-only) and WP1 as the first code slice.

## 9. References

- `docs/state-gap-analysis-2026-12-11.md` - snapshot and evidence.
- `docs/kernel-gaps-plan.md` - WP1 plan of record.
- `docs/bundle-pack-plan.md` - WP2 plan of record.
- `docs/architecture.md` section 12 - roadmap and non-goals.
- `docs/onboarding-plan.md` - tutorial and band discipline.
