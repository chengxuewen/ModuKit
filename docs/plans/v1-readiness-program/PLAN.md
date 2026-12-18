# V1 readiness program - plan of record

> STATUS: PLAN OF RECORD v4, ADJUDICATED, EXECUTING (2026-12-19): P0-P1
> CLOSED, P2+ AWAITING PHASE AUTHORIZATION. This is an umbrella execution program that sequences
> `mixed-placement-host` and `architecture-hardening` work into ordered,
> independently verifiable phases. The latest revision sections 11-12 supersede
> earlier body clauses where noted; rulings R3-1..R3-9, R4-1..R4-8 and
> R5-1..R5-6 are recorded in sections 10-12. Each phase starts only after
> explicit maintainer authorization, lands as its own revertible commit, and
> closes with evidence. The full local gate remains the merge/release authority.

## 0. Why this program

At HEAD `92be003` the two follow-up plans are adjudicated and recorded but
not authorized for execution, and the remaining open work spans validation,
persistence, artifact integrity, code generation, `unsafe` hygiene, mixed
placement, trust boundaries, transport documentation and CI governance.
Executing those items ad hoc would mix risk surfaces and make rollback
ambiguous. This program orders them into six phases, each leaving the
workspace green and each ending at a full local gate.

Inputs on record:

- `docs/plans/mixed-placement-host/PLAN.md` v1: five rulings (A,B,A,A,B) for
  the deferred composite dl+exe executor and mixed-placement host.
- `docs/plans/architecture-hardening/PLAN.md` v2: first-round rulings
  (B,B,B,A,A,B) and second-round rulings (A,A,A,C,A,A), mapped to H1-H12.
- Last recorded full gate green at `a35109c` (`ok=41 skip=1 fail=0`).
  Targeted gates passed at `92be003` (status-size, gate-i18n, doc-refs,
  doc-recon, numbering, check-promises); the full gate has not been rerun at
  `92be003`.

No implementation work is authorized by this record.

## 1. Authority and constraint ledger

This program adds no rulings. Work package behavior is governed by the source
plans above. If an execution detail needs a decision that is not already
recorded, stop and adjudicate it one item at a time; do not silently expand
this program.

Invariants across every phase:

- Frozen v1 surfaces stay frozen: no manifest grammar change, no C ABI change,
  no `WIRE_VERSION` change and no new trust tier unless the source plan allows
  it. `mixed-placement-host` keeps the two-rung embed face unchanged and still
  refuses wasm.
- Never weaken, bypass or delete a gate. Every new check is observed red
  before it is trusted (C0).
- Each work package lands as one revertible commit; every slice leaves the
  workspace compilable and tests green.
- A phase closes only after `bash scripts/check.sh` is green on the phase tip
  with counts recorded in the execution ledger, and memory disposition C5 is
  satisfied.
- No push unless the maintainer explicitly instructs it.

Non-goals unless separately authorized or triggered: wasm executor, two-way
exe-to-dl service calls, OS sandbox/quotas (H1b), command-queue actor (H3b)
outside its P5 conditional, handle-based instance API, streaming/schema v2
wire, media data-plane implementation, full generated documentation, Windows
PAL/naming, packaging and remote carriers.

## 2. Phase overview

| Phase | Work packages | Depends on | Exit gate |
|---|---|---|---|
| P0 Baseline and record hygiene | full gate baseline; fix hardening plan header and H1/H2 reference collision | none | full `check.sh` green recorded |
| P1 Validation and persistence | H9, H8, H7, H12 | P0 | tamper/corruption/invalid-input tests green; full gate |
| P2 Codegen and safety gate | H10, H11 | P1 (can swap with P3) | dual-entry consistency and SAFETY gate green; full gate |
| P3 Mixed-placement host | B1, B2, B3 | P1 | mixed host/root/status/graph proofs; full gate |
| P4 Trust and architecture boundaries | H1, H2, H4, H3, H5 | P3 for H3b scheduling | security negatives and boundary checks green; full gate |
| P5 CI mirror and long tail | H6; H3b only if authorized | P4 | CI mirror run recorded; full gate |

Recommended execution order is P0 -> P1 -> P2 -> P3 -> P4 -> P5. P2 and P3
touch disjoint surfaces and may be reordered by the maintainer if product
priority changes. P4's H3b actor remains after P3 by design.

## 3. Phase details and acceptance

### P0 - Baseline and record hygiene

- Run `bash scripts/check.sh` on the current HEAD and record the exact
  `ok/skip/fail` counts and any pre-existing flakes.
- Correct two record nits found during plan review in
  `docs/plans/architecture-hardening/PLAN.md`: the status header still describes
  only v1's six rulings, and H1 refers to the install-time dlopen probe as
  "(H2)" while H2 is the transport boundary record. Clarify the probe as part
  of H1 without changing any ruling.
- Confirm `docs/plans/README.md`, this plan and `.agents/memorys/status.md`
  agree; keep status.md under the 8000-byte budget.
- Exit: full gate green at the baseline commit; doc gates green; baseline
  counts written to section 7.

### P1 - Validation and persistence

Order: H9 -> H8 -> H7 -> H12. H9 first because id/version validation is used
by the install, root and config paths H8 and H7 touch.

- **H9 - id and version validation**: unify reverse-DNS id validation and
  numeric dot-segment version validation across manifest parsing, kernel
  install, root markers, config CLI and persistence paths; reject pre-release
  and build suffixes for now; return typed errors. Tests cover each entry
  point and valid trusted-local fixtures.
- **H8 - atomic config persistence and corruption handling**: write with temp
  file + fsync + rename + directory fsync; return a typed error for corrupt or
  unreadable persisted config; Host and CLI fail explicitly instead of
  silently falling back to defaults. Tests cover corrupt TOML, unreadable
  files and the write-then-rename path.
- **H7 - load-time artifact integrity**: installed-root and production Host
  load rehash every checklist member, including small `.so` and scripts, and
  verify existing object-store content before reuse. The direct-manifest dev
  tree stays lightweight and is documented as a dev path. Tests tamper a small
  entry file and an object-store entry and prove rejection.
- **H12 - documentation truth and narrow gate**: correct `SECURITY.md`,
  `docs/env.md` and `README.md` drift, align README with Adjudication 2-B
  (control plane vs future media data plane), and add a narrow gate for
  machine-checkable command/task facts. Observe the gate red on a planted
  mismatch before trusting it.

Exit: all new regression tests pass; invalid input and tampered artifacts are
rejected at the production paths; full gate green.

### P2 - Codegen and safety gate

Order: H10 -> H11. H11 updates generator templates and goldens after the H10
dual entry shares the same emitters.

- **H10 - protoc plugin dual mode**: keep the `@fdset` batch mode and existing
  goldens; add a standard stdin `CodeGeneratorRequest` to stdout
  `CodeGeneratorResponse` mode sharing the emitters; add a dual-entry output
  consistency test and document the invocation modes.
- **H11 - `unsafe` SAFETY discipline**: every production `unsafe` block gets
  an adjacent `// SAFETY:` rationale; generator templates emit the rationale
  and goldens are regenerated; test code is exempt by rule; enforce with a
  clippy/lint gate and a planted-defect negative proof.

Exit: dual entries produce identical output; regen-diff is clean; SAFETY gate
is red on a planted uncommented block and green on the tree; full gate green.

### P3 - Mixed-placement host

Order: B1 -> B2 -> B3, per `docs/plans/mixed-placement-host/PLAN.md`.

- **B1 - core composite executor and unified call dispatch**: add
  `CompositeExecutor` wrapping dl and exe executors, paired `Supervisor`
  wiring, and the common core call-by-id entry across `NativeService` and
  `ProxyService`; route dl-to-exe service calls through it; keep `step`
  exe-only. Tests cover dispatch, mixed boot/shutdown, dl calling exe by id,
  wasm refusal and dl non-revival.
- **B2 - runtime and CLI surfaces**: `modukit-host` single manifest, deploy
  directory and `--root` accept mixed dl+exe; `modukit status` and `graph`
  accept mixed input on the composite runtime; demos replace old mixed-refusal
  assertions with mixed proofs and keep wasm refusal.
- **B3 - docs and closeout**: update modules, features and tutorials; record
  the execution ledger and close only on a full gate green.

Exit: mixed deploy, mixed install-root, mixed status/graph, dl-to-exe call and
dl non-revival proofs pass; wasm still refuses; full gate green.

### P4 - Trust and architecture boundaries

Order: H1 -> H2 -> H4 -> H3 -> H5, per
`docs/plans/architecture-hardening/PLAN.md` v2. H5 is independent and may
move earlier inside P4 without changing its acceptance.

- **H1 - trust safety floor step 1**: make declared capabilities effective,
  remove executable install-time dlopen probing, add source/signature
  verification and an explicit untrusted policy that preserves the
  trusted-local default. Do not add OS sandboxing or quotas (H1b).
- **H2 - transport boundary record**: record the control-plane vs
  media/large-payload data-plane boundary and add a minimal contract check or
  boundary test; add no core dependency.
- **H4 - C ABI wording correction**: correct host-cardinality wording to "one
  ambient kernel per rung per process" and name the handle-based instance API
  as a future tail-add; add no symbols.
- **H3 - concurrency guardrails**: document the re-entrancy and single-writer
  contract, add regression tests for forbidden callback paths and timeouts,
  and inventory unsafe `Send`/`Sync` invariants. H3b actor stays deferred.
- **H5 - wire parser discipline**: add fuzz/property tests for `proc_wire`,
  manifest parsing, embed codecs and bundle file lists; write the protocol
  schema and version compatibility matrix. No framing changes.

Exit: security negative tests pass with trusted-local defaults preserved; no
wire or ABI break; full gate green.

### P5 - CI mirror and long tail

- **H6 - CI pin and mirror activation**: pin GitHub Actions to commit SHAs and
  enable the existing CI mirror running the same `pixi run ci` as local.
  Measure runtime first; only then optimize with grouping/parallelism while
  keeping the full gate mandatory for merge and release. Never delete or
  weaken checks.
- **H3b - command-queue/event-wake actor (conditional)**: only after P3 closes
  and only if separately authorized; otherwise it remains recorded future
  work.
- Long-tail items in section 5 stay outside this program until their triggers
  or maintainer decisions fire.

Exit: CI mirror run recorded with timing; full gate green; remaining items
recorded with triggers.

## 4. Execution and authorization protocol

1. A phase starts only after the maintainer explicitly authorizes that phase
   (or a named subset). Silence or "continue" is not authorization.
2. Each work package is executed as its own revertible commit with its own
   regression test or gate proof; no phase is squashed into one commit.
3. If a source plan conflicts with live code or another plan, stop and report
   with file:line evidence; do not invent a ruling. Plan record nits go
   through P0 or a documentation-only commit.
4. Close each phase with: targeted tests, `bash scripts/check.sh` green,
   execution ledger entry with commit SHAs and counts, plan/README/status
   updates, and a memory disposition.
5. Push remains the maintainer's explicit decision; nothing is pushed by
   default.

## 5. Open items and triggers

- OS sandbox and quota enforcement (H1b): trigger is the first truly untrusted
  third-party bundle.
- Command-queue actor and event-based wake (H3b): P3 must close first; no
  separate creditor yet.
- Handle-based instance API: trigger is a real same-process multi-instance or
  mixed-embed creditor; tail-add only.
- Schema/streaming v2 wire channel: trigger is a concrete streaming or
  structured-message consumer.
- Media/large-payload data plane integration through `modukit-transport`:
  trigger is the first real media consumer; control plane stays unchanged.
- Two-way exe-to-dl/host service calls, wasm executor, remote carriers and
  Windows PAL remain governed by their existing plans and triggers.
- Maintainer review items outside code: architecture docs, state-gap analysis,
  K7 v1-STABLE note, benchmark fresh-box/mirror debts, CodeBuddy restart
  visibility.

## 6. Risks and rollback

| Risk | Mitigation | Rollback |
|---|---|---|
| H1 trust policy breaks trusted-local default | gate existing trusted-local demos and explicit policy tests; keep untrusted path opt-in | revert H1 commit; H1b stays unstarted |
| H7 full rehash slows large-bundle startup | measure startup on fixtures and report; never exempt small executables from verification | revert H7 commit; keep dev-tree boundary documented |
| H8 fail-fast config blocks startup on corrupt config | typed error names the file and operator action; tests prove diagnosis | revert H8 commit; do not reintroduce silent defaults |
| H10 hand-written protobuf codec drift | dual-entry consistency test plus checked-in goldens | revert H10 commit; batch mode remains |
| H11 mechanical SAFETY comments become hollow | review remaining production gaps; template rationale is concrete; lint gate catches omissions | revert generator/template and golden regen together |
| H3/H3b concurrency work expands | land guardrails/tests/docs first; schedule actor only after P3 and with separate authorization | revert slice; C ABI signatures stay stable |
| H6 CI runtime grows or flakes | measure before optimizing; keep full gate mandatory; no check deletion | revert CI workflow pin/config change |
| Plan record drift (hardening header/H1 reference) causes confusion | P0 fixes it before any implementation | documentation-only revert |

## 7. Baseline and evidence

- Baseline HEAD: `92be003` (working tree clean, not pushed).
- Last full gate green: `a35109c` (`ok=41 skip=1 fail=0`).
- Targeted gates green at `92be003`: status-size (`7996 < 8000`), gate-i18n,
  check-doc-refs (688 paths, 0 dead), check-doc-recon, check-numbering,
  check-promises.
- P0 updates this section with the current HEAD full-gate counts.
- 2026-12-18 P0 baseline at `8e140f9` (working tree clean, not pushed):
  `bash scripts/check.sh` -> `ok=41 skip=1 fail=0`; skip set:
  `book-check (script or build/book absent)`.

## 8. Change log

- 2026-12-18 v1: program drafted from the maintainer's multi-phase proposal;
  sequences existing adjudicated `mixed-placement-host` v1 and
  `architecture-hardening` v2 work into P0-P5; no new rulings; awaiting phase
  execution authorization.
- 2026-12-18 v2: expert-panel review adjudications R3-1 to R3-9 all ruled A,
  recorded with carried panel corrections in section 10; awaiting phase
  execution authorization.
- 2026-12-18 v3: second-review adjudications R4-1 to R4-8 all ruled A;
  section 11 is the reconciled canonical state and supersedes stale body
  clauses; awaiting phase execution authorization.
- 2026-12-18 v4: explicit open-item adjudications R5-1 to R5-6 all ruled A;
  section 12 records their closure, leaving only the maintainer-owned mirror
  activation open; awaiting phase execution authorization.
- 2026-12-18 P0: baseline recorded at `8e140f9` (`ok=41 skip=1 fail=0`, skip
  `book-check`); hardening plan v6 record correction appended.
- 2026-12-19 P1 CLOSED: H9/H8/H7/H12 landed and full gate green at `1b3c24d`
  (`ok=41 skip=1 fail=0`); awaiting P2 authorization.

## 9. Execution ledger

Pending. Record each package's commit, red/green evidence, full-gate counts at
phase close, and memory disposition here as phases are authorized and land.

### P0 Baseline and record hygiene (2026-12-18)

- Baseline HEAD: `8e140f9` (working tree clean, not pushed).
- Full gate at baseline: `bash scripts/check.sh` -> `ok=41 skip=1 fail=0`.
  Exact skip set: `book-check (script or build/book absent)`.
- Record corrections: `architecture-hardening/PLAN.md` v6 section 10 clarifies
  the install-time dlopen probe belongs to H1 (not H2) and updates the header
  pointer; body history stays append-only.
- Baseline refresh committed as the P0 commit; memory disposition recorded in
  `.agents/memorys/status.md`.


### P1 Validation and persistence (2026-12-19)

- Commits (order): H9 `9ba1d18 feat(core): unify id and version validation`;
  H8 `49f47a1 feat(core): harden config persistence and errors`;
  H7 `143c926 feat(core): verify installed bundles at load`;
  H12 `c274658 docs(gate): align facts and add doc-facts leg`;
  follow-up `1b3c24d fix(core): align P1 checks with validation changes`.
- H12 red/green proof (C0): temporarily changing docs/env.md deny row to
  `cargo deny check licenses bans` made `python3 scripts/check-doc-facts.py`
  red (exit 1); changing SECURITY.md `deny.toml` advisory fact made it red
  (exit 1); restoring both made it green (exit 0) with the exact assertion
  message recorded in the session.
- H12 README manual review (three fixed items, Adjudication 2-B): Key
  capabilities `IPC abstraction` row now states frozen `proc_wire v1` +
  current copy bus with `modukit-transport` as future media/large-payload
  data plane (PASS); Architecture layers bullets separate core control plane,
  host supervision and extensions data plane (PASS); Roadmap Stage 2 line
  records SCM_RIGHTS + optional vendor-shm seam with control plane staying
  `proc_wire v1` copy bus (PASS).
- Full gate at P1 tip `1b3c24d` (working tree clean, not pushed):
  `bash scripts/check.sh` -> `ok=41 skip=1 fail=0`; skip set equals baseline
  (`book-check (script or build/book absent)`). Two intermediate full runs
  failed only on pre-existing timing demos (`demo-ops-bridge`, `demo-ops-replay`)
  which passed immediately when rerun standalone.
- Memory disposition: `.agents/memorys/decisions.md` D51 D83 tail-add note in
  `49f47a1`; `.agents/memorys/status.md` and `docs/plans/README.md` updated at
  phase close.

## 10. Revision v2 (2026-12-18) - expert-panel review adjudications

A four-role expert-panel review (Correctness, Evidence, Contract/ABI/Security,
Build/CI/Operations) found one Blocking, five High, eight Medium and five Low
findings. Nine decision points were then walked one by one by the maintainer
and all nine were ruled A, matching the recommendations. No implementation is
authorized by this revision; each phase still requires explicit authorization.

| # | Decision point | Ruling | Consequence |
|---|---|---|---|
| R3-1 | B1 composite executor vs frozen C ABI exe rung | **A** | `Supervisor::new()` stays exe-only; add a separate composite `Supervisor` constructor used only by the host/CLI mixed runtime; add explicit placement-kind gates in `modukit_sup_install` (exe only) and `modukit_install` (dl only), with real-artifact refusal tests; `mixed-placement-host` gets a revision correcting "every constructor". |
| R3-2 | H1 trusted/untrusted policy carrier | **A** | Root/host external trust policy file plus an install-time trust record; manifest grammar unchanged; trusted-local remains the default. |
| R3-3 | H1 source/signature verification | **A** | Detached signature over manifest plus hash checklist, pure-Rust Ed25519 verification, public keys as trust anchors in the policy; the chosen crate goes through dependency and cargo-deny review before implementation. |
| R3-4 | H1 capability vocabulary and failure exit | **A** | One machine-readable `org.modukit.*` vocabulary source with generated/checked kernel table; hard-check at resolve; existing `CAPABILITY_DENIED` error; `com.vendor.*` stays opaque. |
| R3-5 | H1 install-time D7 probe repair | **A** | Probe in a disposable child helper; installer process never dlopens a bundle; id/version cross-check and typed errors preserved. |
| R3-6 | H1 untrusted admission before H1b | **A** | Until H1b sandbox/quotas land, the policy rejects all untrusted dl and exe; trusted-local default unchanged; signature and rejection paths are exercised by fixtures. |
| R3-7 | P5 CI mirror closeout | **A** | Split local CI-ready (pin actions to full commit SHAs, fix submodule checkout for `gate-docs`, stop `agents sync` masking generated drift, make commit-shape really run, local validation) from the maintainer-owned mirror activation and timed run record, kept as an open item. |
| R3-8 | H12 narrow doc gate | **A** | Separate narrow fact gate checks the `docs/env.md` deny row against the `pixi.toml` deny task and the `SECURITY.md` cargo-deny/advisory statement; registered in `check.sh --list`/CONSTRAINTS with a planted-mismatch red/green proof; README two-plane positioning is a manual edit plus review, not a semantic parser. |
| R3-9 | H8 corrupt config boundary on C ABI/kernel constructors | **A** | Constructors remain infallible; `ConfigAdmin`/kernel retain the typed load error; Host/CLI preflight fails explicitly; C ABI rungs return explicit errors on config-related entries instead of silent defaults; no signature change. |

Carried panel corrections (part of this revision, no extra rulings):

- P0 record fixes use append-only revision sections, never in-place rewrites of
  existing plan bodies. P0 refreshes the baseline to the current HEAD (the plan
  commit itself moved it past `92be003`), records full-gate `ok/skip/fail` and
  the exact skip names on a normal-machine unsandboxed run; phase exits require
  the skip set to equal baseline or explain each addition.
- Dependencies: H3b belongs only to P5 and only after P3 closes with separate
  authorization; P4 has no P3 dependency for H1-H5; P2 is independent of P1 and
  may swap with P3; P3 keeps its P1 dependency because P1 and P3 share
  manifest/config/root surfaces; P5 does not depend on P4 for H6.
- Acceptance coverage: every phase exit covers all its work packages. P1 exit
  includes the H12 red/green proof; H2 names one concrete boundary/contract test
  (no "or"); H3 inventory names an artifact path; H5 names its fuzz/property
  mechanism and dependency policy before P4 authorization; H6 measures local
  runtime before mirror activation; P3 exit names `demo-host-deploy.sh`,
  `demo-install-root.sh`, `demo-ops-status.sh` and `demo-ops-graph.sh`; P3
  `graph --view declared` stays file-only while `observed`/`diff` accept mixed.
- Rollback: add rows for H2, H4, H5, H9, H12 and B1-B3; once later packages
  land, rollback is reverse-order to the phase base, not one middle commit. C5
  is checked by `bash scripts/check-memory.sh <base>..HEAD`. H11 lint and H12
  doc gates register in `check.sh --list` and CONSTRAINTS.
- Contract details: H9 updates the SemVer wording in
  `docs/modules/05-manifest-and-deployment.md` to numeric dot-segments and
  records any D83 note; H11 proves non-Rust generated faces stay byte-identical;
  H4 also corrects the D115 wording in `docs/architecture.md`; H7/H9 route both
  root loaders (`root.rs` and CLI `ops.rs`) through validation/rehash once P3
  adds dl/mixed roots; `status.md` had 129 bytes of headroom at revision time
  (7871 bytes) and phase entries must trim equivalent bytes.

Open items after this revision: H5's concrete fuzz/property tooling choice must
still be named before P4 authorization; no adjudication was skipped or deferred.

## 11. Revision v3 (2026-12-18) - second review adjudications and reconciled state

A second four-role expert-panel review at HEAD `3717ac9` found that the v2
rulings lived only in section 10 while earlier sections still carried
pre-review rules. Eight decision points were walked one by one by the maintainer
and all eight were ruled A. This section is the canonical reconciled state and
supersedes the stale clauses listed below. Header status metadata was updated
per R4-1; body history stays append-only.

### 11.1 Adjudication ledger (R4-1..R4-8)

| # | Decision point | Ruling | Consequence |
|---|---|---|---|
| R4-1 | Plan reconciliation and header policy | **A** | Add this v3 reconciliation with a clause-level supersedes map; header status metadata may be updated; body history remains append-only. |
| R4-2 | H7/H9 vs P3 root-loader order | **A** | P1 builds the shared verification entry and wires the existing exe root loaders (`root.rs`, CLI `ops.rs`); P3 extends dl/mixed roots through the same entry. |
| R4-3 | `org.modukit.*` vocabulary source | **A** | Use `contracts/capabilities.toml` as an independent non-proto machine-readable source with a regen/check gate; kernel table is generated/checked from it; no wire proto or ABI change. |
| R4-4 | Trust policy, trust record and detached signature layout | **A** | Fixed `<root>/trust-policy.toml`, `<root>/bundles/<id>/trust.toml`, and `manifest.toml.sig` sidecar; install and `--root` load use one shared verification entry; C ABI two rungs are explicitly trusted-local only. |
| R4-5 | Signature verification consumer before H1b | **A** | Full Ed25519 verifier and policy matching land in H1 and are proven with fixture policy/keys; production policy still rejects all untrusted until H1b; no production bypass. |
| R4-6 | H8 corrupt-config C ABI error | **A** | Append `MODUKIT_CONFIG_INVALID` (value 28) to the D51 header/proto enum under D83 tail-add and regen; verbs that initialize/use the ambient kernel return it; Host/CLI still preflight fail; no signature change. |
| R4-7 | B1 cross-type ranking under frozen wire | **A** | Exe proxy ranking is fixed at default 0; common call-by-id orders by ranking descending with a deterministic tie-break; document that exe cannot declare custom ranking; wire v2 only on a future demand trigger. |
| R4-8 | H5 fuzz/property mechanism | **A** | Deterministic fixed-seed property/mutation tests plus negative corpora inside existing `cargo test`/gate; no new dependency or nightly tool; revisit proptest/cargo-fuzz on a future need trigger. |

### 11.2 Supersedes map (canonical rules where old body text disagrees)

- Header status: superseded by the v3 adjudicated status (old `v1 DRAFTED` and
  "introduces no new rulings" wording no longer applies; R3-1..R3-9 and
  R4-1..R4-8 are recorded in sections 10-11).
- Section 0 inputs and section 3 P4 references: source plans are now
  `mixed-placement-host` v3 and `architecture-hardening` v4 (their revision
  sections 9-10 and 6-8).
- Section 2 phase-table dependencies: canonical dependencies are: P0 baseline
  first; P1 depends on P0; P2 is independent of P1 and may swap with P3; P3
  depends on P1 (shared manifest/config/root surfaces); P4 H1-H5 has no P3
  dependency, while H3b belongs only to P5 after P3 closes with separate
  authorization; P5 H6 is independent of P4. Recommended order remains
  P0 -> P1 -> P2 -> P3 -> P4 -> P5 unless the maintainer reorders P2/P3.
- Section 3 P0 record fixes: apply record corrections via append-only revision
  sections and verify header pointers, never in-place body rewrites; P0
  refreshes the baseline to the then-current HEAD on a normal-machine
  unsandboxed run, records `ok/skip/fail` and the exact skip names; phase exits
  require the skip set equal to baseline or each addition explained.
- Section 3 P1 exit: covers H9, H8, H7 and H12, including the H12
  planted-mismatch red/green proof; H7/H9 shared verification is wired to the
  existing exe root loaders in P1 and reused for dl/mixed in P3 (R4-2).
- Section 3 P4 scope: H1 details follow R4-4/R4-5; H8 follows R4-6; H5 follows
  R4-8; H2 must name one concrete boundary/contract test (not "or"), H3
  inventory must name an artifact path and H4 must name a verification method
  before P4 authorization (these three names remain pre-P4 items).
- Section 3 P5 exit: local CI-ready only (pin actions to full commit SHAs, fix
  the detached submodule check for `gate-docs`, stop `agents sync` masking
  generated drift, make commit-shape really run, local validation); the
  maintainer-owned mirror activation and timed run is an open item; H3b stays
  conditional in P5 after P3 closes.
- Section 3 P3 ranking and graph: `graph --view declared` stays file-only while
  `observed`/`diff` accept mixed; exe proxy ranking is default 0 with a
  deterministic tie-break (R4-7).
- Section 5 open items: add "Maintainer-owned GitHub mirror activation and
  timed CI run (R3-7)"; existing items remain.
- Section 6 rollback rules: add the canonical rows below; after later packages
  land, rollback is reverse-order to the phase base, not one middle commit.

| Package | Rollback |
|---|---|
| H2 | revert boundary doc/check commit |
| H4 | revert wording and verification commit |
| H5 | revert tests/schema/matrix commits (no production behavior change) |
| H9 | revert validation and fixture updates together |
| H12 | revert doc edits and narrow gate commit together |
| B1 | revert composite constructor/dispatch; keep `Supervisor::new()` exe-only |
| B2 | revert runtime/CLI/demo changes |
| B3 | revert docs/closeout commit |

- Section 7 baseline: the `92be003`/`7996 < 8000` numbers are historical only;
  P0 records the execution-start HEAD and fresh full-gate counts plus skip
  names. `status.md` size and header pointers are checked at commit time.

Open items after this revision: H2 concrete test name, H3 inventory artifact
path, H4 verification method, P5 local CI-ready simulation commands, H12 exact
`SECURITY.md` token assertions/logic, and maintainer-owned mirror activation.
No adjudication was skipped or deferred.

## 12. Revision v4 (2026-12-18) - explicit open-item adjudications

The six explicit open items were walked one by one by the maintainer and all
six were ruled A. This section records the canonical closure; only the
maintainer-owned mirror activation remains open.

| # | Open item | Ruling | Consequence |
|---|---|---|---|
| R5-1 | H2 concrete boundary/contract test | **A** | Add `crates/modukit-transport/tests/boundary.rs`, parsing the workspace dependency graph and asserting `modukit-core` has no direct or transitive `modukit-transport` dependency; runs under `cargo test --workspace`; may share manifest-reading helpers without changing `vendor_lock.rs` scope. |
| R5-2 | H3 inventory artifact path | **A** | Create the centralized audit document `docs/modules/12-concurrency-and-unsafe.md` listing every `unsafe impl Send/Sync`, location/object/safety invariant/lock ordering/test coverage, the re-entrancy and single-writer contract, and links from the relevant module docs. |
| R5-3 | H4 verification method | **A** | Extend the H12 narrow doc-fact gate with fixed phrasing checks: require "one ambient kernel per rung per process" and the future handle-API tail-add note, forbid the stale "one ambient kernel per process" and D115 "one-kernel-per-process as a standing rule" wording in the named docs; existing capability-ledger/embed parity proves no new C ABI symbols; plant a mismatch and observe red before green. |
| R5-4 | P5 local CI-ready acceptance | **A** | Fixed local checks: action references are 40-char commit SHAs; workflow does not mask generated drift with a pre-gate `agents sync` (or fails on post-sync diff); simulate a detached submodule and prove `scripts/gate-docs.sh` is red, then green after the workflow fix; create tracked generated-file drift and prove the CI flow fails; prove commit-shape really checks under shallow/no-upstream with `MODUKIT_C3_BASE`/fetch depth; actionlint/act are optional if available and their absence is recorded. |
| R5-5 | H12 exact token assertions and README review criterion | **A** | Narrow gate compares the `docs/env.md` deny line against the `pixi.toml` deny task value; `SECURITY.md` must contain the current cargo-deny command token and must not contain the listed stale sentence fragments, while checking the still-true `deny.toml` advisory fact; README manual review uses a fixed three-item checklist (Key capabilities `IPC abstraction` row, Architecture layers bullets, Roadmap Stage 2 line) against Adjudication 2-B and records the verdict in the H12 ledger. |
| R5-6 | Maintainer-owned GitHub mirror activation and timed run record | **A** | Keep as an explicit open item in the plan and `status.md`: owner=maintainer; trigger=explicit authorization to push/create or enable the GitHub mirror; acceptance record template=commit SHA, workflow run URL/ID, `pixi run ci` ok/skip/fail plus skip list, duration; P5 local CI-ready closes without waiting for it. |

Canonical closure: the H2/H3/H4/H12/P5 local open items from section 11 are
resolved by R5-1..R5-5; the only remaining non-trigger open item is the
maintainer-owned mirror activation and timed run record (R5-6), with the
owner/trigger/acceptance template above. All prior phase authorization gates
and trigger items remain unchanged.
