# Kernel-gaps volume plan - dependency waiting, config landing, content addressing

> STATUS: PLAN OF RECORD, 2026-11-26 (revision 2 - SECOND PANEL REVIEW FOLDED
> IN; the first draft's central ruling was retracted on evidence). **EXECUTED
> 2026-12-11 as WP1 of `docs/plans/adoption-closeout/PLAN.md`**: K2 harness, K1 wait
> semantics, K3 docs, K4 config landing, K5 manifest defaults and K6 closure
> landed; landing evidence lives in §10.4 of the closeout plan. Carries R1-R5
> (which supersede G1-G4), H1-H3, I1 into code.

## 0. Why this volume exists, and what changed

A two-lens panel found three places where the repo WRITES what the kernel does
not DO. Those were adjudicated (G1-G4), a volume was drawn - and then a
four-lens panel reviewed the volume and broke its central assumption:

**the "add a 9th lifecycle state" ruling rested on a category error.** celix's
`WAITING_FOR_REQUIRED` belongs to `celix_dm_component_state_t` - the state of a
DM COMPONENT, a sub-unit inside a bundle. celix's BUNDLE enum has no waiting
state at all (`celix_bundle_state.h:29-48`: UNKNOWN/UNINSTALLED/INSTALLED/
RESOLVED/STARTING/STOPPING/ACTIVE), and CppMS's has six with no waiting member
(`Bundle.h:121-192`). Neither has FAILED either - both express "requirements
not met yet" as a state that simply is not ACTIVE.

Re-adjudicated as R1-R5 (all walked one by one). The volume below is the
corrected form. The retraction is recorded rather than quietly overwritten:
the first draft would have added a state that no donor has, that no gate can
verify (see 1.3), and that forces a frozen-face change.

## 1. Facts established (verified, two rounds)

### 1.1 The dependency-wait facts

| Fact | Evidence | Consequence |
|---|---|---|
| celix's bundle tier has SEVEN states and NO waiting state; its waiting state is on the DM COMPONENT tier | `celix_bundle_state.h:29-48` vs `celix_dm_component.h:39-60` | the component analogy is a category error at our tier; a bundle-level waiting state has no donor precedent |
| celix expresses "requirements not met" as not-yet-RESOLVED / not-ACTIVE, and celix's bundle tier does NOT track service dependencies | `documents/bundles.md:60-63` | "requirements met" in celix means "libraries loaded", not "services present" |
| celix's DM default strategy is SUSPEND (stop and restart on dependency change), with `minimalCardinality` defaulting to 0 (not required) | `celix_dm_service_dependency.h:85-106` | the donor default for a missing dependency is WAIT/SUSPEND, never FAIL |
| CppMS has no required-dependency concept and its wait primitive is documented as discouraged | `ServiceTracker.h:232-237` ("strongly recommended that WaitForService is NOT used") | a blocking wait is explicitly contraindicated by a donor |
| neither donor has a FAILED bundle state | `celix_bundle_state.h`, `Bundle.h:121-192` | our `Failed` is a local invention; using it for a missing dependency is a local idiosyncrasy, not a design |
| our kernel parks a bundle FAILED when a required dependency is absent | `kernel.rs:654-673` | this is the behaviour R1 corrects |

### 1.2 The config / addressing facts

| Fact | Evidence | Consequence |
|---|---|---|
| config values live at a hardcoded shared path, and the `Kernel` has NO install-root construction point | `wiring.rs:96-98`; `grep install_root` finds no production hit; `Kernel::new()` takes no root | H1 is a WIRING change (Kernel.ConfigAdmin must learn `BundleInstaller`'s data dir), not a path edit - the first draft called it a path edit |
| the config store and the data dir belong to DIFFERENT objects today | `wiring.rs:96-98` (kernel owns the store) vs `bundle.rs:297-308` (installer owns `<data>/<id>/`); `bundle_install.rs:168` installs, THEN constructs the kernel | the seam does not exist yet |
| `set_config` has ZERO tests | `grep set_config crates/modukit-core/tests` -> 0 | H1's decisive check ("install, set, uninstall, the dir is gone") must be written from scratch |
| `config_demo` does NOT cover the kernel config path | `config_demo.rs:30-32` uses `ConfigAdmin::new().with_persistence(temp_dir)` | citing it as a K4 gate would be false coverage |
| only listed members are verified at install | `bundle.rs:242-248` | I1's prohibition on build-time content addressing stands |

### 1.3 The gate facts (why the first draft's verification was wrong)

| Fact | Evidence | Consequence |
|---|---|---|
| `check-embed-parity.sh` compares host-table FIELD NAMES and verb lists - it never reads the state enum | the script's whole body | the first draft called it a state-enum gate; it is not |
| `regen-golden` is a REWRITING SCRIPT, not a leg | `regen-golden.sh:5` ("the gate itself is `cargo test -p modukit-codegen --test golden`"); absent from `check.sh --list` | cannot be cited as a gate |
| the only closed-set state assertion is `examples/js/pin_test.js:61-70`, and NO script runs it | `grep pin_test scripts/` -> 0 | a state-number mistake would be invisible |
| `embed_codec.rs:491-498` pins only three values (0/4/7) | the test body | a 9th state's number would also be unpinned |
| the README/docs count "six states" in NINE places while the enum has EIGHT | features.md, 00-overview.md, architecture.md, 01-first-run.md, `lib.rs`, `lifecycle.rs`, `lifecycle_machine.rs`, `stage1_demo.rs` | the count is wrong today and no gate sees it |
| there is NO test that installs TWO bundles in one kernel; the only "provider" is a hand-registered `NativeService` | `crates/modukit-core/tests/` survey; `acceptance.rs:300-307` | the core behaviour of this volume has no harness |
| `dm_drain()` is called ONLY inside `KernelDm` (2 sites); the public verbs do NOT drain | `kernel.rs:715,733` are inside the DmHandler; start/stop/install/resolve do not call it | the "next interaction advances it" claim was false in the previous draft; R4 fixes the mechanism, not just the wording |

## 2. The rulings this volume executes

| # | Ruling | One line |
|---|---|---|
| R1 | a missing required dependency parks the bundle in **`Resolved`** (resolved-but-not-started); `Failed` is reserved for real failures (ABI mismatch, symbol missing, start crash) | no ninth state: no donor has one, no gate verifies one, and it would force a frozen-face change |
| R2 | a manual `start` while waiting is **refused**, reusing the existing `DEPENDENCY_MISSING` code; the reason comes from the state plus `--ops=dm` (`present: false`) | do not grow the D51 code table for information that is already queryable |
| R3 | policy set becomes **`Wait` (default) + `FailFast`**; **`Fallback` is deleted**; `FailFast` is labelled a local extension | celix's default is SUSPEND (=wait); no donor has a fail-fast strategy; `Fallback` never defined what it falls back to |
| R4 | the kernel stays THREAD-FREE; advancement happens **inside the caller's stack**, wired into the tails of the public verbs (which today do NOT drain) | adding a kernel thread for a capability with no consumer is architecture-first; A-prime (synchronous inside registration) makes a pure registration perform code execution |
| R5 | add a **provider fixture bundle** + a two-bundle test harness; fix the nine "six-state" sentences by hand, **no count-lint** | the core behaviour needs a real test; a prose-count gate would be fragile for a one-off debt |

## 3. Slices

| Slice | Delivers | Key gates |
|---|---|---|
| **K1** | the wait behaviour on the REAL state set: `resolve` stops parking `Failed` on a missing required dependency and parks `Resolved`; `dm_drain` gains the waiter-advance pass; **public verb tails call `dm_drain`** (install/resolve/start/stop/uninstall success paths); `Failed` semantics narrowed to real failures; `DepPolicy` set becomes Wait(default, no duration) + FailFast, `Fallback` removed; a typed refusal on manual start while waiting | cargo test + **the new two-bundle harness** (see K2) + full check.sh |
| **K2** | the harness: a provider fixture bundle (a new crate under `test-bundles/rs/`, registered in the workspace + lane table + census) and a test that installs provider AND consumer, starts the provider, and asserts the consumer is ACTIVE **when the call returns** (no extra drain call by the test) | the new test is the decisive proof; lane-table + census green |
| **K3** | docs: module 02 §2 (policy = Wait default), module 03 §1 (a `Resolved` bundle may be waiting; `Failed` = real failure), module 05 (policy field is now real); the nine "six-state" sentences corrected by hand | gate-docs, doc-refs |
| **K4** | config landing: wire `Kernel`'s config store to the installer's `<data>/<id>/` (a real seam - the kernel must learn its root); `set_config` gains its first tests; the decisive test: install -> set -> uninstall -> the data dir (with the config) is gone | cargo test + the new config tests; stage demos re-run cold |
| **K5** | manifest `[config]` defaults + canon statement of the proto/manifest split (proto = structure, manifest = shipped defaults); parser round-trip test | cargo test; a manifest fixture carrying defaults |
| **K6** | closure: the gap ledger in `docs/plans/_archive/bundle-pack/PLAN.md` flips to RESOLVED with the landing commits; H3 stays labelled (a bundle still cannot read its config) | full check.sh; the ledger reads true |

Ordering: K2 precedes K1's final commit because K1's decisive claim needs the
harness to exist (the panel's finding); K3 rides K1/K4 text; K4 and K5 are
independent; K6 is the truth-keeping pass.

## 4. Verification ledger (each line is a command, not a wish)

| Slice | The command that must pass, and what it proves |
|---|---|
| K1 | a test in which the provider is started through the kernel and the consumer reaches ACTIVE **by the time that start() returns** - no manual `dm_drain` in the test; proves R4's in-stack advancement |
| K1 | a test asserting a manual start while waiting returns the typed refusal; proves R2 |
| K2 | lane-table + census show the new crate; the two-bundle test installs BOTH in ONE kernel - the harness the repo never had |
| K3 | `check-doc-refs.sh` green AND `grep -c "six-state" docs/ crates/` = the intended count (manual check, recorded in the commit body) |
| K4 | install -> set_config -> uninstall -> assert the `<data>/<id>/` directory is gone; today it survives |
| K5 | a fixture manifest with a `[config]` section round-trips through the parser; the printed defaults match the file |

## 5. Risks

- **`Resolved` is now overloaded**: "stopped-then-restartable" and
  "waiting-for-a-dependency". `--ops=dm`'s `present` column disambiguates; the
  docs must say so explicitly, or an operator will misread a stopped bundle as
  a waiting one.
- **Verb-tail advancement widens every lifecycle call**: a `stop` now may
  advance some OTHER bundle. The re-entrancy depth guard already exists
  (`dm_depth`); the tests must cover a nested case.
- **`Failed` narrowing may break existing tests** that expect FAILED on a
  missing dependency. That is the point of the change, but every such test must
  be re-read rather than flipped.
- **K4's seam is new architecture**: the kernel learning its install root is a
  constructor change rippling into every caller (hosts, examples, tests).
- **No count-lint means the "six-state" debt can return**: accepted (R5), but
  the ledger records the risk rather than pretending it is closed.

## 6. Out of scope

- a config-reader ABI (H3): the D87-frozen face, and the semantics (sync read?
  string? missing-key behaviour? change notification?) need their own ruling;
- a kernel event thread (the celix shape): refused for now - no consumer;
- build-time content addressing (I1 forbids it);
- any tool-volume piece (`inspect`, `--dry-run`, `list`, `graph`, sets,
  in-place upgrade) - they live in the bundle-pack plan's candidate pool;
- signature work - trigger-gated on the first untrusted-tier bundle.

## 7. Change log

- 2026-11-26 revision 2: SECOND PANEL FOLDED IN. The central ruling was
  retracted on evidence: celix's waiting state is on the DM COMPONENT tier, not
  the bundle tier, and neither donor has a FAILED bundle state. Re-adjudicated
  R1-R5: wait parks `Resolved` (no 9th state, no frozen-face change), `Failed`
  narrows to real failures, refusal reuses the existing code, policy set
  becomes Wait(default)+FailFast with `Fallback` deleted, advancement stays in
  the caller's stack wired into verb tails (the previous draft's "next
  interaction" claim was factually false - the verbs never drained), and a
  provider fixture + two-bundle harness is added because the repo has none.
  Corrected facts written into 1.1-1.3, including the four gate claims the
  first draft got wrong.
- 2026-11-26 revision 1: volume drawn to carry G1-G4, H1-H3, I1 (superseded by
  revision 2's R1-R5).