# Bundle-pack plan - build outputs become installable bundles

> STATUS: PLAN OF RECORD, 2026-11-25 (revision 2 - rulings R1-R4 closed
> one by one; the design pivoted on evidence: identity comes from the BUILD
> CONFIG, never from loading the artifact). **EXECUTED 2026-12-11 as WP2 of
> `docs/plans/adoption-closeout/PLAN.md`**: W1 pack core, W2 `modukit-bundle`
> (pack/install/uninstall/verify), W3 generated identity (cmake header +
> cargo build.rs), W4 adapters (cmake POST_BUILD + rs script) with the
> cmake-smoke census, W5 verify/docs/m1 assertions, W6 rehearsal. Two
> recorded deviations: `cpp-example`'s bundle id became reverse-DNS-valid
> (`com.example.modukit.cpp-example`; it was `com.modukit.demo.DemoService`,
> which the install grammar refuses) and the bin gained an `uninstall` verb
> so the W6 rehearsal runs only documented commands.

## 0. The target shape

```text
build/presets/<preset>/bundles/<name>/
  modukit.toml      id + version from the build config (R1), [entry] kind=dl
                    artifact=<so>, [[files]] sha256 + size for every member
                    (the artifact AND every resources/ file)
  <artifact>.so     the compiled body, whose descriptor strings are GENERATED
                    from the same build config (R2) - one id, written once
  resources/        optional non-code assets, plain directory members (D30/D31:
                    no resource compiler, the tree IS the route table)
  lib/ vendor/      reserved members for D55, empty today
```

One command installs it. The build tree finally speaks the deploy tree's shape.

## 1. Decision provenance

- Maintainer requirement: the build directory must hold the COMPLETE package
  (manifest + hash checklist), not today's bare artifact.
- Community survey (local clones, evidence): celix generates the manifest at
  BUILD time from cmake parameters (`BundlePackaging.cmake:98` - `SYMBOLIC_NAME`
  / `VERSION`) and zips it in; deployment only copies the finished bundle
  (`ContainerPackaging.cmake:442-447`). OSGi/bnd reads `bnd.bnd`, Maven reads
  `pom.xml`, npm reads `package.json`, vsce reads `package.json`
  (memory-grade). NO mainstream packer loads the artifact to discover its
  identity.
- Retracted on evidence (twice, honestly recorded): the first draft read
  identity by dlopen'ing the artifact. That breaks under cross-compilation
  (README's target domain is smart cockpit / HMI embedded boards), and dlopen
  runs ELF constructors - a packer must not execute what it packs. The D7
  cross-check that DOES dlopen is correct because it runs at INSTALL time, on
  the target, where the artifact is loadable by construction.
- Rulings R1-R4 (walked one by one, all A): R1 identity lives in the build
  config; R2 the compiled descriptor strings are generated from that config;
  R3 A-prime - one language-agnostic pack core with thin per-build-system
  adapters (ROS's `package.xml` + bloom shape, NOT colcon's build orchestration);
  R4 install consumes the build-tree directory (D28's atomic rename), documented
  as-is.

## 2. Contract facts the packer must honor (verified)

| Fact | Evidence | Consequence |
|---|---|---|
| Install cross-checks the manifest against the artifact's descriptor | `bundle.rs:337-372` (`cross_check` -> `DlopenExecutor::load().self_report()`); id AND version must match or `BundleError::CrossCheck` | The manifest's id/version must equal what the artifact self-reports - hence R2 generates both from one config value |
| The hash checklist is verified before any write | `bundle.rs:236-248` | `[[files]]` lists every member with exact sha256 + size |
| The artifact must be listed | `bundle.rs:238-242` (`ArtifactNotListed`) | `[[files]]` always includes `entry.artifact` |
| `[[resources]]` entries join the same verification list | `bundle_files.rs:28-36,60` | `resources/` members are listed there; no second index (D30) |
| The manifest itself is NOT in the checklist - it is the trust root | `bundle_files.rs` has no self-entry; `bundle.rs:224` reads it as the source | Anti-malice is the SIGNATURE rung (`05 §4`), not hiding the manifest; record the boundary honestly (see §3.4) |
| `install(staged_name)` takes a name RELATIVE to the install root's staging dir | `bundle.rs:222-223` | Install copies the directory under `<root>/staging/<name>` first |
| Install RENAMES the staged directory into `<bundles>/<id>/<version>/` | `bundle.rs:268-270` | Installing consumes the build-tree directory (R4) |
| Reverse-DNS grammar on id | `bundle.rs:313-315` (`check_grammar`) | The config's id must be reverse-DNS |
| Script-door entries (runner + non-.so) skip the probe | `bundle.rs:349-357` | Out of scope: their runner path is a site fact |

## 3. Design

### 3.1 One pack core, language-agnostic (R3 = A-prime)

```text
modukit-core::pack            the core: takes (dir, id, version, artifact name),
                              walks the directory, hashes every member with the
                              SAME sha256 module the installer verifies with,
                              writes modukit.toml, then re-parses the result
                              with Manifest::from_toml_str + bundle_files::parse
                              before returning (a self-check: a manifest the
                              installer would reject cannot be produced).
                              NEVER loads the artifact.

modukit-bundle                the bin: subcommands pack / install / verify.
  pack <dir> --id <rdns> --version <semver> [--artifact NAME]
  install --root <host-root> <dir>
  verify <dir>                native hosts only: dlopen the artifact and assert
                              its descriptor equals the manifest (a pre-flight
                              for the install-time check; SKIPPED, with a printed
                              note, when the artifact cannot be loaded here)
```

Thin adapters, each a dozen lines, all calling the same core:

| Build system | Adapter reads | Calls |
|---|---|---|
| cmake (today, 8 targets) | target properties `MODUKIT_BUNDLE_ID` / `MODUKIT_BUNDLE_VERSION` | `modukit-bundle pack` |
| cargo (rs fixtures, today) | `Cargo.toml`: `[package.metadata.modukit] id` + `package.version` (zero duplication - the version already exists) | same bin |
| python (future) | `pyproject.toml` `[tool.modukit]` | same bin |
| dotnet (future) | `.csproj` `ModukitBundleId` property | same bin |

Why a bin and not cmake-only: the pack ACTION is build-system-agnostic
(read identity, hash files, write text), while cmake cannot reach cargo-built
artifacts. celix can be cmake-only because it never promised polyglot; we do.

### 3.2 Identity flows one way (R1 + R2)

```text
CMakeLists.txt  MODUKIT_BUNDLE_ID "com.ex.t2.echo"   ─┐
                                                      ├─ configure_file
templates/bundle_identity.h.in  ("#define ...")      ─┘   ->  build/gen/.../bundle_identity.h
                                                            |
t2.cpp  #include "bundle_identity.h"  ─────────────────────►descriptor id/version =
                                                            MODUKIT_BUNDLE_ID / _VERSION
```

cargo side: `build.rs` emits the same header from
`[package.metadata.modukit] id` + `CARGO_PKG_VERSION`. A bundle author writes
the id ONCE, in its build config; the descriptor strings and the manifest both
derive from it. A typo cannot desynchronize the two tiers - the D7 cross-check
passes by construction instead of catching typos.

### 3.3 Cross-compilation: three stages, three answers

| Stage | Works under cross-compilation? | Why |
|---|---|---|
| **pack** | YES, by construction | it only reads bytes, computes sha256, writes text - it never loads the artifact; an x86 host packs an ARM `.so` without trouble |
| **install** | YES, but it RUNS ON THE TARGET | the D7 cross-check dlopens the artifact, which is legitimate there: install happens on the machine that will load it |
| **verify** | OPTIONAL / SKIPPED on a cross build | it dlopens too, so it prints "skipped: artifact not loadable here; the install-time check stands" instead of failing |

Portability details pinned by the core (not left to callers):
`[[files]]` paths always `/`-separated, TOML newlines always `\n`, sizes in
bytes, sha256 over bytes - all architecture-independent.

A cheap proof that `pack` never loads anything: a unit test feeding a FAKE
artifact (arbitrary bytes named `.so`) asserts pack SUCCEEDS. If pack ever
probed the artifact the test reddens. That beats standing up an ARM toolchain
to prove the same property.

### 3.4 The trust boundary, recorded (not engineered away)

The manifest is the trust root: it is not covered by its own checklist, so a
coordinated edit (manifest + artifact together) passes the hash check. What
the checklist actually defends is corruption and drift. Anti-malice is the
signature rung (`05 §4`), already recorded and trigger-gated on the first
untrusted-tier bundle. This plan does NOT hide the manifest inside the binary:
- embedding it (the CppMS resource-compiler shape) couples every bundle
  language to the build system and gains ZERO security - binary tails are as
  editable as text files;
- keeping two copies (dir + embedded) creates a second source of truth that
  must drift (the same reason D30 rejected `resources.idx`).

Instead: `docs/modules/05-manifest-and-deployment.md` §4 gains one honest
paragraph - "manifest = trust root; corruption/drift covered today; malice =
signature rung, trigger-gated; until then a bundle's safety equals its
distribution channel's".

### 3.5 Out of scope (with reasons)

- Script bundles (py/js door fixtures): their manifest carries an ABSOLUTE
  runner path - a site fact, not a build fact. They stay staged by their legs.
- Exe-kind bundles: same runner-path reason.
- D55's dep privatization / `$ORIGIN` RPATH / object-store dedup / vendor/:
  need real consumers (trigger-gated). `lib/ vendor/` join `[[files]]` when
  present, empty today.

### 3.6 Tool boundary: what this layer does and refuses (discussion 2026-11-26)

One line draws the whole family: **we build nothing ON TOP of the build
systems; we work on top of their OUTPUT.** That is bloom's side of the
bloom/colcon split, and it decides the four neighbouring tools by itself.

| Candidate | Verdict | Why |
|---|---|---|
| dependency graph over manifests (`graph <dir...>`: "who DECLARES an unsatisfied dependency in this set?") | **candidate, cheap** | fills a real hole - the runtime knows `requires`/`provides`/`on_down` (`dm.rs`, `--ops=dm`) but nothing checks a bundle SET before install. The claim stays narrow on purpose: manifest `provides` never enters the registry (`kernel.rs:276-334`), so runtime satisfaction is decided by code, not by the file |
| pre-install inspection (`inspect <dir>`: id/version/requires/members/hash self-consistency/dep satisfaction) | **candidate, highest value** | reuses the pack parser, the verify probe and the graph; terminal text, with JSON output so a future UI can consume it |
| deployment orchestration (install a SET in topological order) | **candidate, natural next step after graph** | provider-before-consumer is a runtime fact, not a build convenience |
| build orchestration (colcon's actual job: drive cmake/setuptools across packages) | **REFUSED** | cmake and cargo are already incremental and parallel; a scheduler over them buys one command and costs a rotting abstraction. D55 names the framework a packager, never a builder |
| qrc-style resource compilation (embed resources into the artifact) | **REFUSED, permanently** | D30 already ruled it: it couples every bundle language to the build system, destroys "read the manifest/resources BEFORE installing", and buys NO security (binary tails are as editable as files). The one real case - single-blob OTA delivery - belongs to D28's ARCHIVE form, not to embedding |
| GUI preview | **REFUSED for now** (D89-K2) | the UI tier stays demoted until a real beachhead; the right shape today is a subcommand, and the JSON output above is the seam a future UI reads |

Priority if only one of the candidates ever gets built: `graph` (fills the
missing build-time dependency check), then `inspect`, then ordered install.
None of them is in W1-W6; they are a candidate pool for a later volume.

## 4. Rulings (closed 2026-11-25, walked one by one, all A)

| # | Point | Resolution |
|---|---|---|
| R1 | identity source: build config vs `bundle.toml` vs read-the-artifact | build config - celix's `SYMBOLIC_NAME`, Maven's `pom.xml`, npm's `package.json`; cargo side writes zero duplicates (id in metadata, version from the package) |
| R2 | the descriptor strings in code: generated vs hand-written twice | generated (`configure_file` / `build.rs`) - with one source the D7 cross-check becomes a tamper guard, not a typo catcher |
| R3 | tool shape | A-prime: one language-agnostic pack CORE (in `modukit-core`) + thin adapters + one bin; ROS's package.xml+bloom shape, explicitly NOT colcon's orchestration |
| R4 | install consumes the build dir (D28 rename) | documented as-is - the atomic rename guarantees the INSTALL POINT's integrity; the real flow is copy-into-`<root>/staging` -> staging consumed by the rename -> the build tree survives. Build and install trees coexist; only >1MiB members converge through the object store |

### 3.8 Candidate pool: what a tool volume would carry later (T1-T4, closed A)

A two-lens panel (kernel correctness / ecosystem prior art) audited what a tool
around `pack` must eventually carry. The rulings are recorded; NOTHING here is
scheduled - W1-W6 deliver the installable bundle, and this pool waits for a
real adopter. Order matters and is fixed by the evidence:

| # | Piece | Closes | Why at this rank |
|---|---|---|---|
| 1 | `inspect <dir> [--json]` | the pre-install blind spot EVERY donor shares - celix and CppMS expose diagnosis only AFTER install (`shell`'s `lb`/`query`, `--ops=dm`); reuses the pack parser and the verify probe; prints inert fields as inert | it is the base the later pieces stand on, and the cheapest entry |
| 2 | `install --dry-run` | a write command that dlopens and renames with no plan. Terraform's `plan`, Helm's `--dry-run` and dora's `hub --dry-run` treat this as the product itself | the bridge between "can install" and "dare install in production" |
| 3 | `list` / `status` + a host that accepts (install-tree, id) | the install tree is write-only today: `BundleInstaller` has no enumerator, and `modukit-host` takes one manifest path | it is the only actual CONSUMER the install tree has |
| 4 | `graph` (as the inspect summary view) | "who DECLARES an unsatisfied dependency in this set" - deliberately narrow: manifest `provides` never enters the registry (`kernel.rs:276-334`), so runtime satisfaction is decided by code, not the file | a summary of 1, not a separate product |
| 5 | `product.toml` SET descriptor (member list + pinned versions, whole-set install / remove / upgrade) | nothing today says WHICH bundles a product contains: `deploy.toml` holds values, `overlay.toml` holds overrides, `runtime.toml` holds the host. Karaf features / Helm chart / dora `cluster.yml` fill this elsewhere, and celix CANNOT (its `containers.md:118-129` admits `make install` is unsupported - no install root) | differentiation we can own precisely because we have a staging->rename install root |
| 6 | `install --replace` (in-place upgrade; the ONLY kernel-touching piece) | today `<bundles>/<id>` existing rejects a second version (`bundle.rs:251-256`), and the only workaround (uninstall -> install) DELETES `<data>/<id>/` (`bundle.rs:297-308`) - upgrading a bundle destroys its run-time data. D8 says supersession is UPDATE; no upgrade function exists | required by piece 5 (a set must upgrade as a set), so it must land with or after it |

Two cross-cutting invariants are pulled INTO W1 rather than deferred, because
they cost almost nothing there and everything later depends on them:

- **deterministic manifest bytes** - stable walk order, total key order, no
  timestamps / hostnames / build paths. This is the precondition for any future
  signature (a signature over non-reproducible bytes cannot be re-derived on
  the target), and it upgrades "re-pack is idempotent" from a hope to a gate.
- **checklist completeness** - every staged file must appear in the checklist.
  Today only listed members are verified (`bundle.rs:242-248`), so an unlisted
  stray file rides the rename into the install tree unverified.

### 3.9 Known-gap ledger (recorded, deliberately NOT fixed here - T1)

The same audit found three places where the repo WRITES something the kernel
does not DO. They were kernel accounts, not the packer's; two needed a
semantics ruling before any code. **All three are RESOLVED by the
adoption-closeout WP1 landing (2026-12-11, `docs/plans/_archive/kernel-gaps/PLAN.md`
K1-K6); H3 stays labelled.**

| Gap | Resolution | What a reader must still NOT assume |
|---|---|---|
| `requires` policy (`wait` / `failfast` / `fallback`) is parsed and NEVER read - **RESOLVED: R1-R5 (3.10), landed as K1** | `DepPolicy` is now `Wait` (default) + `FailFast` (`fallback` and the timed form deleted); a missing required dependency parks the bundle `Resolved`-and-waiting, the provider's appearance advances it inside the caller's stack, every public verb tail drains, and a manual `start` while waiting returns `DEPENDENCY_MISSING`. Proof: `tests/two_bundle.rs` + `tests/dependency_wait.rs` | the timed form and `fallback` no longer parse; `--ops=dm`'s `present: false` is how an operator sees a waiting bundle |
| configuration has no landing place - **RESOLVED: K4/K5** | Values persist at `<install data root>/<bundle-id>/config.toml` (the kernel learns that root via `with_clock_and_executor_at_root`), uninstall removes the slot WITH the config, and the manifest's `[config]` table ships defaults that seed the store (persisted/explicit values win). Proof: `tests/config_landing.rs` + `demo-wave2-config` | **H3 stays**: a bundle STILL cannot read its own config (no ABI reader); key names are discoverable, expected values are not |
| content addressing is documented at BUILD time, implemented at INSTALL time - **RESOLVED: I1 ruling; docs corrected** | `docs/modules/05` (D55 section) now says install-time; the packer pre-addresses nothing | unlisted build-tree members would ride the rename unverified - keep the build tree out of the envelope |

Consequence for W1: `inspect` (pool piece 1) must print these fields as INERT,
and the packer stays out of all three.

### 3.10 Gap 1 resolution: the wait SEMANTICS, ruled (R1-R5)

Gap 1 (policy parsed, never read) is no longer just recorded - the SEMANTICS are
adjudicated, and the FIRST attempt at them was retracted.

**What the first attempt got wrong (kept as history, not as guidance).** Its
argument was that "two donors express waiting as a STATE", citing celix's
`WAITING_FOR_REQUIRED` and OSGi DS. The second panel checked the source: that
state lives in `celix_dm_component_state_t` - the state of a DM COMPONENT, a
sub-unit INSIDE a bundle. celix's BUNDLE enum has seven states and no waiting
member (`celix_bundle_state.h:29-48`); CppMS's has six and no waiting member
(`Bundle.h:121-192`); and NEITHER donor has a FAILED bundle state, so our
"park it FAILED" is a local idiosyncrasy rather than a design. Correcting it
would also have forced a frozen-face change (state number 8) that no gate in
this repo can verify.

**The first ruling set (G1-G4) was retracted by the second panel - it rests on a
category error (celix's waiting state is on the DM COMPONENT tier, not the bundle
tier; neither donor even has a FAILED bundle state). R1-R5 replace it and are the
only live rulings:**

| # | Ruling (live) | Note |
|---|---|---|
| R1 | a missing required dependency parks **`Resolved`**; `Failed` is reserved for real failures | no donor has a bundle-level waiting state; `Failed` on a missing dependency is a local idiosyncrasy, and adding a 9th state would touch a frozen face that no gate verifies |
| R2 | manual `start` while waiting is refused, reusing the existing `DEPENDENCY_MISSING` code | the reason is already queryable (state + `--ops=dm`'s `present` column); do not grow the D51 table for it |
| R3 | policy set = **`Wait` (default) + `FailFast`**; `Fallback` deleted; `FailFast` labelled a local extension | celix's default is SUSPEND (=wait) and no donor has a fail-fast strategy; `Fallback` never defined its target |
| R4 | the kernel stays thread-free; advancement happens inside the caller's stack, wired into the PUBLIC VERB TAILS | the previous draft's "next interaction" claim was false - the verbs never drained; a kernel thread for an unused capability is architecture-first |
| R5 | a provider fixture + a two-bundle harness is part of the volume; the nine "six-state" sentences are fixed by hand, no count-lint | the repo has no test that installs two bundles in one kernel, so the core behaviour had no proof |


Consequences to schedule when this gap is taken up (now queued as docs/plans/_archive/kernel-gaps/PLAN.md K1-K3, still NOT in W1-W6):

- `manifest.rs`: `DepPolicy` becomes `Wait` (default, no payload) + `FailFast`;
  `Fallback` is deleted; parser + docs;
- NO state-enum change: `Resolved` carries the wait, so the frozen face, the
  generated bands and every closed-set assertion stay untouched;
- the PUBLIC VERB TAILS must actually call `dm_drain` (they never did - the only
  two call sites are inside `KernelDm`), and `dm_drain` gains the waiter-advance pass;
- `inspect` must print the state name truthfully (it is now real, not inert).

### 3.11 Gaps 2-3 resolution: configuration and content addressing, ruled (H1-H3, I1, all A)

| # | Ruling | Note |
|---|---|---|
| H1 | **configuration values move to `<data>/<id>/`** (per bundle, under the install root), not the hardcoded shared `build/config-live` | the design (D26 / 05 §6.1) already said this; the code lagged. The clincher was the uninstall path: it deletes `<data>/<id>/`, so a shared config location means uninstall leaves half the bundle behind |
| H2 | **defaults live in the manifest** (a `[config]` section: key / default / optional type) | defaults are "what this bundle ships as", so they belong with the bundle. The proto/manifest split must be stated in canon first: proto = structural schema, manifest = shipped defaults - otherwise this becomes a second schema |
| H3 | **no config-reader ABI yet**; recorded as trigger-gated | adding a slot to the host table touches the D87-frozen face and forces a 4-band regeneration for a consumer that does not exist. Until then the honest statement is: config can be stored and defaulted, but a bundle cannot read it. `inspect` must say exactly that |
| I1 | **content addressing is INSTALL-time**; the D55 prose was corrected, the packer stays out of it | a pre-built `.modukit/objects/` in the build tree either doubles the checklist or becomes an UNLISTED member that rides the install rename in unverified (only listed members are verified) |

Consequences to schedule when these are taken up (now queued as docs/plans/_archive/kernel-gaps/PLAN.md K4-K5, still NOT in W1-W6):

- `wiring.rs`'s config path becomes the install root's `<data>/<id>/`; tests and demo
  roots follow; the current scratch configs stay unmigrated (they hold no user data);
- `manifest.rs` gains the `[config]` defaults section + parser + docs, and canon states
  the proto/manifest division;
- `inspect` prints "a bundle cannot read its config yet" rather than implying it can.

## 5. Slices

| Slice | Delivers | Key gates |
|---|---|---|
| W1 | `modukit-core::pack` (dir walk + sha256 + manifest write + self-check through the installer's own parsers; never loads) with unit tests: fake-artifact pack succeeds, silent-id fails typed, re-pack is idempotent | cargo test, clippy |
| W2 | `modukit-bundle` bin `pack` + `install`; integration: pack -> install -> resolve -> start on a scratch root | D28 tests, install green |
| W3 | identity generation: `templates/bundle_identity.h.in` + cmake `configure_file` + cargo `build.rs`; 13 fixtures stop hand-writing id/version | m1/m2/wave2 legs, all bundles still start |
| W4 | adapters: `cmake/ModuKitBundlePack.cmake` (target properties -> pack) for 8 targets; cargo side packs the rs fixtures' copies (R3: one core, both builders); `--id`/`--version` flags documented | `ls`: every `bundles/<name>/` carries `modukit.toml`; cold rebuild from an empty tree |
| W5 | `verify` subcommand (native only, skips with a note); `docs/env.md` gains the build-output path + the R4 "install moves the directory" sentence; module 05 §4 gains the trust-boundary paragraph; m1 asserts manifest presence AND that the hash verifies | demo legs, check.sh full |
| W6 | Closure rehearsal: pack -> install -> resolve -> start -> stop -> uninstall on a scratch root, from a cold tree; the log is the acceptance evidence | the rehearsal log |

## 6. Verification ledger

Every slice ends `bash scripts/check.sh` green. W4 adds per-directory `ls`
evidence. W6 runs exactly the commands the docs teach, from a cold tree.

## 7. Risks

- A stale `modukit.toml` after a rebuild: POST_BUILD re-packs on every build,
  so the window is one build; m1's assertion (W5) catches a stale pair at gate
  time.
- Pack must run before any consumer reads the manifest: the adapter's
  dependency edge makes the order structural, not temporal.
- `configure_file` adds a generated header per bundle: it is a build artifact,
  gitignored, and the same pattern the repo already uses for embed faces.

## 8. Change log

- 2026-11-26 revision 6: SECOND PANEL FOLDED IN; the gap-1 ruling set was
  RETRACTED and replaced. G1-G4 assumed celix/OSGi express dependency waiting
  with a bundle-level STATE - the survey was a category error: celix's
  `WAITING_FOR_REQUIRED` belongs to the DM COMPONENT tier, its BUNDLE enum has
  seven states and no waiting member, and neither donor has a FAILED state at
  all. R1-R5 replace it: park `Resolved` (no 9th state, no frozen-face change),
  narrow `Failed` to real failures, refuse a manual start with the existing
  code, `Wait`(default)+`FailFast` with `Fallback` deleted, advancement inside
  the caller's stack wired into the verb tails (they never drained - the
  previous "next interaction" claim was factually wrong), and a provider
  fixture + two-bundle harness because the repo has none. Four gate claims the
  first draft got wrong are corrected in `docs/plans/_archive/kernel-gaps/PLAN.md` 1.3.

- 2026-11-26 revision 5: gaps 2-3 are no longer merely recorded either - their
  SEMANTICS are ruled (H1-H3, I1, all A): config values move into the install
  root's per-bundle data dir; defaults live in the manifest with the
  proto/manifest split stated in canon; no config-reader ABI yet (D87-frozen
  face, no consumer); content addressing is install-time and the D55 prose was
  corrected. Consequences listed in 3.11, still OUTSIDE W1-W6.
- 2026-11-26 revision 4: gap 1 recorded as ruled (G1-G4). SUPERSEDED - see
  revision 6; the survey behind it was a category error.
- 2026-11-26 revision 3: two-lens panel folded in as SECTIONS ONLY (no new
  volume, no new slices): 3.8 records the candidate pool in evidence order
  (inspect -> dry-run -> list -> graph -> set descriptor -> in-place upgrade),
  3.9 records the three known gaps (policy never read, config has no landing
  place, content addressing documented at the wrong phase). T1-T4 closed A one
  by one. Determinism and checklist completeness pulled into W1. Two text
  fixes from the correctness review: R4 matches the real copy-into-staging
  flow, and the graph claim is narrowed to DECLARED dependencies.
- 2026-11-26 revision 2a: discussion folded in as section 3.6 - the tool
  boundary (graph / inspect / ordered install are candidates; build
  orchestration, qrc-style resource compilation and a GUI preview are
  refused, each with its reason). No scope change to W1-W6.
- 2026-11-25 revision 2: pivoted the identity source from "read the artifact"
  to "the build config, with the descriptor strings generated" after the
  cross-compilation and dlopen-side-effect findings; R1-R4 closed one by one;
  R3 landed as A-prime (language-agnostic core + thin adapters, bloom not
  colcon); the trust boundary is recorded rather than engineered away;
  slices re-cut W1-W6.
- 2026-11-25 revision 1: drawn from the full-version ruling, the donor survey
  and the D7 evidence; P1-P3 ARMED (superseded by R1-R4 in revision 2).