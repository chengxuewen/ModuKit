# Architecture hardening - rounds of record

> STATUS: ADJUDICATED, awaiting execution authorization (2026-12-18). Six
> adjudication points from the 2026-12-18 expert-panel architecture review were
> walked one by one and ruled by the maintainer: B, B, B, A, A, B. No
> implementation work is authorized by this record yet.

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
