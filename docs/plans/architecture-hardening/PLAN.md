# Architecture hardening - rounds of record

> STATUS: PLAN OF RECORD v6, ADJUDICATED, awaiting execution authorization
> (2026-12-18). v1 six rulings (B,B,B,A,A,B), v2 six rulings
> (A,A,A,C,A,A), and v3-v6 review/open-item/P0 record adjudications are
> recorded in sections 6-10. No implementation work is authorized by this
> record yet.

## 0. Why this round

A read-only 38-dimension review at HEAD `4466b5f` examined architecture,
design, implementation, goals and mainstream practice. It found four priority
gaps whose remedies needed a maintainer ruling before scheduling: trust and
capability enforcement, the unwired `modukit-transport` seam, kernel
concurrency and callback re-entrancy, and the split between the two C ABI
rungs and mixed placement. Two supporting rulings cover process-wire evolution
and gate/CI governance. This record fixes the six rulings so follow-up work
can be scheduled without reopening the same debates.

## 1. Adjudication ledger (2026-12-18, user-adjudicated one by one)

| # | Decision point | Ruling | Consequence |
|---|---|---|---|
| 1 | Trust boundary and capability enforcement | **B** | Staged safety floor. Step 1: capability hard-check, fix the install-time dlopen probe (H2), source/signature verification, and reject untrusted `dl` under an explicit trust policy while preserving the trusted-local default. Step 2: OS sandbox and quotas before accepting truly untrusted third-party bundles. |
| 2 | `modukit-transport` seam positioning | **B** | Control plane stays on frozen `proc_wire v1` plus the current copy bus; `modukit-transport` is explicitly the future media/large-payload data plane. Add a boundary decision record and a minimal integration/contract check now; no core dependency is added. |
| 3 | Kernel concurrency and callback re-entrancy | **B** | Step 1: guardrails, re-entrancy tests and contract docs. Step 2: command-queue/single-thread kernel actor, explicit re-entrancy rules and event-based host wake. Keep C ABI signatures; do not introduce a heavy async runtime. |
| 4 | C ABI rungs and instance handles | **A** | Correct the docs to "one ambient kernel per rung per process"; do not add a handle API now. Record the handle-based instance API as a future tail-add when a real multi-instance or mixed-embed creditor appears (prefer tail-add then; never break the existing C ABI). |
| 5 | Process wire evolution and parsers | **A** | Keep frozen `proc_wire v1` and lean core; add fuzz/property tests, protocol schema docs and a version compatibility matrix. Add a schema/streaming v2 channel only on real demand; no big-bang IDL rewrite. |
| 6 | Gate and CI governance | **B** | Pin CI actions to commit SHA and activate the existing CI mirror running the same `pixi run ci`; measure first, then parallelize or tier while the full gate remains the merge/release gate. Do not delete or weaken checks. |

## 2. Scope and non-goals

In scope when execution is authorized: the six rulings above, in the order and
slices recorded below. Every slice keeps `bash scripts/check.sh` as the single
gate source and adds red/green checks where behaviour changes.

Out of scope for this round: breaking changes to the C ABI, a rewrite of
`proc_wire v1`, an async kernel runtime, implementation of the media data
plane, deletion or weakening of any gate, the wasm executor, and remote
carriers. Those remain trigger-gated in their existing plans.

## 3. Work packages (pending authorization)

### H1 - Trust safety floor, step 1

Make declared capabilities effective, remove executable install-time probing
(H2), add source/signature verification and an explicit untrusted policy that
keeps the trusted-local default working. Do not add OS sandboxing or quota
enforcement in this slice; record them as H1b.

### H2 - Transport boundary record

Record the two-plane boundary (control vs media/large-payload data plane) in
the architecture/transport docs and add a minimal contract check or boundary
test for `modukit-transport`. Do not add a core dependency.

### H3 - Concurrency guardrails

Document the re-entrancy and single-writer contract, add regression tests for
the forbidden callback path and timeouts, and inventory unsafe Send/Sync
invariants. The command-queue/event-wake actor slice is H3b and follows after
this safety work.

### H4 - C ABI wording correction

Update the host-cardinality wording to "one ambient kernel per rung per
process" and name the handle-based instance API as a future tail-add without
adding symbols.

### H5 - Wire parser discipline

Add fuzz/property tests for `proc_wire`, manifest parsing, embed codecs and
bundle file lists; write the protocol schema and version compatibility matrix.
No wire framing changes.

### H6 - CI pin and mirror activation

Pin GitHub Actions to commit SHAs and enable the existing CI mirror so it runs
the same `pixi run ci` as local. After measuring runtime, optimize with
grouping/parallelism if needed while keeping the full gate mandatory for merge
and release.

## 4. Open items and triggers

- OS sandbox and quota enforcement (H1b): trigger is the first truly untrusted
  third-party bundle.
- Command-queue actor and event-based wake (H3b): follows H3 guardrails; no
  separate creditor needed, but schedule after mixed-placement-host closes.
- Handle-based instance API: trigger is a real same-process multi-instance or
  mixed-embed creditor; use a tail-add, never a breaking rewrite.
- Schema/streaming v2 wire channel: trigger is a concrete streaming or
  structured-message consumer; keep v1 frozen until then.
- Media/large-payload data plane integration through `modukit-transport`:
  trigger is the first real media consumer; keep the control plane unchanged.
- Windows PAL, remote carrier, wasm executor and other P2 items remain governed
  by their existing plans and triggers.

## 5. Change log

- 2026-12-18 v1: round created from the 2026-12-18 architecture review; six
  adjudications walked one by one and ruled B, B, B, A, A, B; waiting for
  execution authorization.
- 2026-12-18 v2: second-round review at HEAD `2d2ec80`; six further
  adjudications walked one by one and ruled A, A, A, C, A, A; added as H7-H12
  below; waiting for execution authorization.
- 2026-12-18 v3: appended section 7 review adjudications (trust carrier,
  signature, capabilities, probe helper, untrusted admission, H8 boundary,
  H12 narrow gate and carried contract details); waiting for execution
  authorization.
- 2026-12-18 v4: appended section 8 second-review adjudications (capability
  source, trust layout, signature fixtures, H8 error code, H5 mechanism);
  waiting for execution authorization.
- 2026-12-18 v5: appended section 9 open-item adjudications (H2 test path, H3
  inventory document, H4 gate assertions, H12 assertions/review checklist);
  waiting for execution authorization.

## 6. Revision v2 (2026-12-18) - second-round review adjudications

A second read-only review at HEAD `2d2ec80` found six further decision points.
All six were walked one at a time and ruled by the maintainer: A, A, A, C, A,
A. No implementation is authorized yet; these map to pending work packages
H7-H12 under the same execution gate as H1-H6.

| # | Decision point | Ruling | Consequence |
|---|---|---|---|
| R2-1 | Load-time artifact integrity and object-store reuse | **A** | **H7**: installed-root load rehashes every checklist member (small `.so`/scripts included) and verifies existing object-store content before reuse; the direct manifest dev tree stays lightweight and documented as a dev path. |
| R2-2 | Config persistence atomicity and corruption handling | **A** | **H8**: temp+fsync+rename+directory-fsync writes; corrupt or unreadable persisted config returns a typed error; CLI and Host fail explicitly instead of silently falling back to defaults. |
| R2-3 | Manifest id/version validation and version semantics | **A** | **H9**: reverse-DNS id and numeric dot-segment version validation are unified across manifest parsing, kernel install, root markers, config CLI and persistence paths; pre-release/build versions are rejected for now; SemVer 2.0 stays a future trigger. |
| R2-4 | `protoc-gen-modukit` protocol shape | **C** | **H10**: keep the `@fdset` batch mode and existing goldens; add a standard stdin `CodeGeneratorRequest` to stdout `CodeGeneratorResponse` plugin mode sharing the emitters, plus a dual-entry output consistency test. |
| R2-5 | `unsafe` SAFETY comments and audit gate | **A** | **H11**: production `unsafe` blocks require adjacent `// SAFETY:` rationales; generator templates emit the rationale and regenerate goldens; test code is exempt by rule; enforce via clippy/lint gate. |
| R2-6 | Documentation drift and gate coverage | **A** | **H12**: correct `SECURITY.md`, `docs/env.md` and `README.md` drift and align README with Adjudication 2-B; add a narrow doc gate for machine-checkable command/task facts; full generated docs remain a future option. |

Open triggers added by v2: SemVer 2.0 support only when a real pre-release
consumer appears; full documentation generation only when repetitive doc drift
exceeds the narrow gate; media/video schema and WebSocket/WebRTC bridges stay
under their existing trigger-gated plans.

## 7. Revision v3 (2026-12-18) - review adjudications

From the v1-readiness-program expert-panel review adjudications (maintainer
ruled A one by one on 2026-12-18):

- H1 trust policy carrier: external root/host trust policy file plus install-time
  trust record; manifest grammar stays unchanged.
- H1 signature verification: detached signature over manifest plus hash
  checklist, pure-Rust Ed25519 verification, keys as trust anchors in the policy;
  dependency audited before implementation.
- H1 capability vocabulary: single machine-readable `org.modukit.*` source with
  generated/checked table, resolve hard-check, existing `CAPABILITY_DENIED`;
  `com.vendor.*` stays opaque.
- H1 install-time probe: run the D7 identity probe in a disposable child helper;
  installer never dlopens a bundle; keep typed errors.
- H1 untrusted admission: until H1b sandbox/quotas land, reject all untrusted dl
  and exe; trusted-local default unchanged; fixtures prove signature/rejection.
- H8 corrupt config: keep constructors infallible, retain the typed load error
  in ConfigAdmin/kernel, make Host/CLI preflight fail explicitly, and have C ABI
  rungs return explicit errors on config-related entries instead of silent
  defaults; no ABI signature change.
- H12 doc truth: separate narrow fact gate for the `docs/env.md` deny row vs
  `pixi.toml` and the `SECURITY.md` cargo-deny/advisory statement; register it
  and the H11 lint gate in `check.sh --list`/CONSTRAINTS with red/green proofs;
  README positioning is a manual edit, semantic docs stay review.
- H9 updates the SemVer wording to numeric dot-segments and records a D83 note;
  H11 proves non-Rust generated faces stay byte-identical; H4 also corrects the
  D115 wording in `docs/architecture.md`; H7/H9 route both root loaders through
  verification; H5 names its fuzz/property mechanism before P4 authorization.

## 8. Revision v4 (2026-12-18) - second review adjudications

From the v1-readiness-program second-review adjudications (maintainer ruled A):

- R4-3 capabilities: `contracts/capabilities.toml` is the independent non-proto
  machine-readable vocabulary source; a regen/check gate keeps the kernel table
  and docs aligned; no wire proto or ABI change.
- R4-4 trust layout: fixed `<root>/trust-policy.toml`,
  `<root>/bundles/<id>/trust.toml` and `manifest.toml.sig` sidecar; install and
  `--root` load share one verification entry; C ABI two rungs are explicitly
  trusted-local only.
- R4-5 signature consumer: full Ed25519 verifier and policy matching land in
  H1 and are proven with fixture policy/keys; production policy still rejects
  all untrusted until H1b; no production bypass. The probe helper keeps a
  bounded timeout/kill and inherited-fd discipline, trusted-local only before
  H1b.
- R4-6 H8 error: append `MODUKIT_CONFIG_INVALID` (value 28) to the D51
  header/proto enum under D83 tail-add and regen; verbs that initialize/use the
  ambient kernel return it; Host/CLI still preflight fail; no signature change.
- R4-8 H5 mechanism: deterministic fixed-seed property/mutation tests plus
  negative corpora inside existing `cargo test`/gate; no new dependency or
  nightly tool.

## 9. Revision v5 (2026-12-18) - open-item adjudications

From the v1-readiness-program explicit-open-item adjudications (maintainer
ruled A):

- R5-1 H2 boundary test: add `crates/modukit-transport/tests/boundary.rs`
  parsing the workspace dependency graph and asserting `modukit-core` has no
  direct or transitive `modukit-transport` dependency; it runs under
  `cargo test --workspace` and does not widen `vendor_lock.rs` scope.
- R5-2 H3 inventory artifact: create
  `docs/modules/12-concurrency-and-unsafe.md` as the centralized listing of all
  `unsafe impl Send/Sync` invariants/coverage plus the re-entrancy and
  single-writer contract, linked from relevant module docs.
- R5-3 H4 verification: extend the H12 narrow doc-fact gate with the required
  "one ambient kernel per rung per process" phrase and future handle-API
  tail-add note, and forbid the stale `one ambient kernel per process` / D115
  `one-kernel-per-process as a standing rule` wording; existing
  capability-ledger/embed parity proves no new C ABI symbols; prove red on a
  planted mismatch before green.
- R5-5 H12 assertions: narrow gate compares the `docs/env.md` deny line against
  the `pixi.toml` deny task value; `SECURITY.md` must contain the current
  command token and forbid the listed stale sentence fragments while checking
  the true `deny.toml` advisory fact; README manual review uses the fixed
  three-item checklist and records the verdict in the H12 ledger.

## 10. Revision v6 (2026-12-18) - P0 record correction

Execution P0 record hygiene (append-only; no ruling changed):

- Header pointer updated to advertise all revision sections (v1-v6, sections
  6-10).
- The v1 ledger/work-package reference to the install-time dlopen probe as
  "(H2)" in section 1 row 1 and section 3 H1 is clarified: the probe is part
  of H1 trust safety floor (repaired per R3-5); H2 is the transport boundary
  record in section 3 and R5-1. No work-package scope changed.
- v1-readiness-program PLAN v4 section 7 baseline refreshed to HEAD `8e140f9`
  with full-gate `ok=41 skip=1 fail=0`, skip name `book-check (script or
  build/book absent)`; recorded in its execution ledger.
