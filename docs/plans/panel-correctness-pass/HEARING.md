# Panel correctness pass - hearing record

> STATUS: HEARING HELD 2026-12-14. A five-role isolated expert panel reviewed the
> architecture post-D120; ten adjudications were walked one by one and drawn
> **B,A,A,B,B,B,B,A,A,B** (user-adjudicated one by one; results §3). Ledger: D120
> truth-corrected by ruling 1, D121 records the panel + rulings + follow-ups.
> Execution lanes: `PLAN.md` beside this file - **ARMED, NOT STARTED** (maintainer:
> plan first, no work). The doc-revision pre-work (D120/D121 + architecture +
> modules prose + gate blind-spot fix + D111 S4 rename) is DONE and gate-green.
> **Rev 2026-12-15**: a second four-role panel reviewed the PLAN itself; its
> corrections are folded into `PLAN.md` v2 (record §7). A third four-role panel
> reviewed the O sub-plan; ten rulings were drawn one by one and written back
> into `PLAN.md` v4 + §11 (record §8). A fourth four-role panel re-reviewed the
> plan; four rulings were drawn and written back into `PLAN.md` v5 + §11 second
> pass (record §9).

## 1. Panel roster and verdict

Five read-only roles in isolated parallel contexts (expert-panel-review parallel
track; no role saw another's draft before the merge pass):

- R1 correctness/consistency; R2 evidence/devil's-advocate; R3 ABI/portability/
  tailorability; R4 ops/robustness/security; R5 extensibility/scenario/long-term.

Verdict: the bones are correct and honestly gated (closed-executor/open-language,
below-worldview transport seam, append-only freeze + ABI-major negotiation,
single-host sovereignty + external fleet, two-layer determinism boundary, trigger
discipline). The gap is NOT design: the identity outruns the shipped surface, plus
real code defects on shipped surfaces, plus doc-truth holes. D120 is internally
consistent (R1) and stands; the problems are as-built/prose drift, not D120 conflicts.

Consensus-illusion check: roles genuinely diverged - R1 found crash-presence/bus-rung/
CALL-id defects R4's robustness lens missed; R4 found install-probe/namespace holes
R1/R3 missed; R3 ran parity gates live + the Windows compile blocker; R2 attacked
doc-truth + the VSOA "proves" overclaim; R5 census-checked zero bridges. The v4 dead
door converged independently (R1 live test + R3 code read) - real corroboration.

## 2. HIGH findings (evidence base for the lanes)

| Id | Finding | Evidence |
|---|---|---|
| H1 | v4 runtime-context door (D115) unreachable through the real dl handshake; validate() has no v4 arm; only a FakeExecutor mock test; header promises majors 1..4 | `executor.rs:227-259`, `host_v4.rs:533-544`, `modukit_bundle.h:279-281`; R1 ran `unknown_major_4` live = passes asserting rejection; commit 1014949 touched no executor.rs |
| H2 | install-time dlopen probe runs untrusted native code in the installer, forces Dl kind regardless of declared exe, RTLD_NODELETE residency | `bundle.rs:358-365`, `executor.rs:121-123,136-147` |
| H3 | `org.modukit.*` reserved namespace has no registration guard; shipped py/js script bundles can impersonate platform services | `registry.rs:162-199`, `executor_proc.rs:659-680` |
| H4 | exe crash leaves dead child services advertised; on_down never fires at crash (stop early-returns before drop_proxies) | `proc_supervisor.rs:184-192`, `executor_proc.rs:548-555,627` |
| H5 | cross-rung bus asymmetric: publish migrates to supervisor bus, subscribe always dl ambient -> mixed-placement bus partitioned | `embed.rs:305-313,330`, `embed_sup.rs:43,56,83` |
| H6 | kernel Unix-hardwired, zero cfg(windows) in core/runtime/transport, cannot compile on native Windows | `proc_wire.rs:16`, `executor_proc.rs:20,228`, `bus_wire.rs:25`, `seam.rs:11`, `fdpass.rs:23` |

MED (M1-M15) and LOW findings: full text in the session merge report; dispositions
in §3 ruling 10 and `PLAN.md` lanes. Key MED: M1 ops/orchestration drawn-not-landed
(CLI only new/doctor/version; ops read-only; control panel D44 0 grep hits; boot DAG
start_level parsed not consumed; edge ledger D18 records presence/transition not
caller-service-method; no CountersTick/ResourceTick; recorder unbuilt); M2 manifest
timeouts inert; M3 zero-copy-on-bus drawn not have; M8 DM lossy channel +
lookup/acquire selection mismatch; M9 wall pump duplicate/reorder + outbox sheds
control frames; M10 CALL carries no service-id (frozen wire); M11 orphan proof only
parked runners; M12 panic wall one direction; M14 zero bridge bundles.

## 3. The ten adjudications (walked one by one)

| # | Ruling | Decision |
|---|---|---|
| 1 | B | D120 truth correction: zero-copy-on-bus have->drawn (bus byte-copies today); VSOA proves->exemplifies (cross-substrate unproven); M3/M4 open items added. EXECUTED. |
| 2 | A | Correctness/security defects FIRST (H1->H4->H5->H3), TDD failing-fixture-first; H2 into first-untrusted hearing; then ops faces per D120 ruling 4; bridge after. |
| 3 | A | H2 severity HIGH (conditional: exe rung + shipped script bundles already cross the boundary); untrusted-trigger wording must name the install probe alongside signing/capability-hard-check/trust-veto/quotas as ONE piece; deadline before first untrusted bundle. |
| 4 | B | Gate blind-spot fix (C0 observe red) + cheap truth now; file rename an independent careful sweep completing D111 S4. EXECUTED (ruling 9). |
| 5 | B | modules/04:42 false prose corrected (by-id stops at registry); CALL service-id frozen-wire hearing gated on a real multi-service exe-child by-id consumer. |
| 6 | B | System-layer hard-RT boundary hearing gated on an industrial motion-control creditor; D20 PTP interface gated. |
| 7 | B | Windows honest wording now (native kernel not compilable, PAL project required); PAL gated on a Windows creditor / after ops; macOS out. |
| 8 | A | UI K2 demotion stands + trigger made fireable (name the concrete beachhead UI demand + owner; the HMI beachhead is its own creditor). |
| 9 | A | Complete D111 S4 rename + gate blind-spot fix (coupled, C0 red->green). EXECUTED: check-doc-refs awk+PATH+LINK guards resolve against file dir; git mv 01-plugin->01-bundle-placement-model.md; features.md:30 link updated; 391 checked 0 dead, self-test OK; decisions.md append-only anchors left historical (not gate-scanned). |
| 10 | B | HIGH defects first; MED (M2/M8/M9/M12) into v2 ops wave with test scenarios; cheap fold-ins to defect volume (M11 pdeathsig, M13 prose, stale counts); M12 rated LOW + single-direction asymmetry documented as deliberate. |

## 4. Preserved disagreements (not forced to consensus)

- D1 H2 severity: R4 HIGH (exe rung/script bundles already cross the boundary) vs
  MEDIUM-deferred (strict trusted-only year1). Both agree the fix deadline: before
  the first untrusted bundle. Ruled HIGH-conditional (ruling 3).
- D2 governance headline: R2 "label shipped core governance, mark orchestration/ops
  drawn" vs R1/R5 "D120 sound scope statement, stands". Reconciled: D120 stands;
  user-facing prose marks drawn surfaces (ruling 1 + modules/10 corrections).
- D3 M12 panic-wall severity: R3 MEDIUM (undocumented direction asymmetry) vs LOW
  (dl trusted, abort safe-by-abort). Ruled LOW + document deliberate (ruling 10).
- D4 next-move priority: R1 defects-first vs R4 ops-first vs R5 bridge-first vs R2
  plan-first. Ruled defects-first then ops then bridge (rulings 2/10).
- D5 UI K2 demotion vs HMI beachhead tension (R5): the beachhead is its own creditor,
  the gate must fire. Ruled trigger-fireable (ruling 8).
- D6 carrier-now (R5 dissent): K3 creditor discipline correct, pre-pulling zenoh
  repeats dora's coupling cost. Stands gated.

## 5. Evidence calibers (community)

Pinned donors (first-hand): CLAP (ABI governance; profile checkout at
`~/.cache/modukit-research/clap` @ a47f6ba - a research clone, NOT a `.refinfo/` clone),
zenoh (`.refinfo/zenoh`; its negative Rust-ABI loader precedent is older-zenoh evidence,
memory-grade against the current pin, which carries compile-time plugins only), CppMicroServices
(no stable ABI past activation, DS race churn), Celix (DM maturity, shell_tui operator surface,
RSA), iceoryx2 (-cal runtime backend, more portable than the mandatory core), dora (zenoh-for-all
forfeit #3428, 28-day silent hang). Live fetch (vendor/standards, unpinned): VSOA docs.acoinfo.com
(soft bus + SylixOS hard-RT + ECSM/ECMP fleet + vcl/vcx + Position Server + ASIL-D), EtherCAT DC
docs.etherlab.org, PROFINET IRT/PTCP ethercat.org, IEEE1588/gPTP/TSN tsn.readthedocs.io.
Model knowledge (no repo profile, not re-verified online): OSGi security/
ConditionalPermissionAdmin, ROS2 rmw/lifecycle, AUTOSAR AP ara::com, systemd
StartLimitIntervalSec, Linux PREEMPT_RT not certified-RT, PR_SET_PDEATHSIG thread semantics.

## 6. Closure

Write-back: D121 (decisions.md) records the panel + ten rulings + follow-ups (9/10
executed). Open items: `PLAN.md` lanes (defect volume TDD, ops wave plan-of-record,
gated hearings, bridge). Format lesson: PIT-53 (adjudication must be plain language;
the user corrected a jargon-piled presentation mid-walk).

## 7. Plan-review panel (2026-12-15) - the PLAN itself reviewed

Four roles (R1 correctness, R2 evidence/devil's-advocate, R3 ABI, R4 ops/executability) in
isolated parallel contexts reviewed `PLAN.md` v1. Verdict: approve-with-corrections - spine
sound, defect census substantiated (all anchors re-verified by three roles), but not yet
executable by a fresh engineer. Folded into `PLAN.md` v2 (all file refs in the plan):

- HIGH: D2 namespace guard at "two doorways" would either break platform boot (the kernel's
  own `register_platform` goes through the same registry door) or leave v2/v4 context doors
  open - moved to the SHARED door with a kernel exemption + full caller census (R1+R3).
- HIGH: D4's "stop migrating publish" branch reverses accepted D110 behavior and reds a
  standing demo leg - STRUCK (R2+R4); latch stickiness + the D2 x D3 interaction named (R1).
- HIGH: O's DoD named "attach to a running host" with no mechanism and unlanded D44 gates -
  O split into O1 (read-only, opens after D) / O2 (attach + control, HEARING FIRST) / O3-O8;
  DoD marked PROVISIONAL (R4+R2).
- MED: D order restored to the adjudicated H1 -> H4 -> H5 -> H3 (R1); B's "bridge feeds the
  recorder" corrected - sibling bus consumers, sequencing not data-flow (R1+R4); D1 gained the
  missing v4 offset_of pin, the no-skip-green acceptance matrix, and an honest C++ context-view
  scope (R3); M11 right-sized (thread-death semantics, fork race, stand-in path) (R2+R4); MED
  fixture recipes named - feasible without a load framework (R4); M13 reconciled with the D115
  ruling-4 citation instead of rewriting it (R2+R1); 16/18/25/26 count semantics fixed per
  site (R2+R3); H triggers carry a declarer - the maintainer (R2).
- LOW: eight-vs-ten labeling, uncommitted pre-work, macOS out + Windows-after-ops carried in,
  "D120 ruling 6" -> D121, M3 open item, M12 double-booking, ABBA finding unpinned (reproduce
  or drop), HEARING §5 caliber corrections (CLAP research clone, zenoh current pin).

Preserved disagreement from this round: R4 reads "attach" strictly (live control of a running
process) and the plan's DoD now says so explicitly; if the maintainer meant the loose reading
(boot-and-read like today's `--ops`), O2 collapses into O1 and the attach hearing is not
needed - a maintainer call, not a panel one. R3 notes H-call's hearing is a governance choice
under D92 creditor discipline, not a D83 mechanical requirement - recorded in `PLAN.md` §7.
## 8. O sub-plan review and adjudication (2026-12-15)

A four-role isolated panel (R1 correctness - BLOCK; R2 evidence/devil's-advocate -
approve-with-corrections; R3 ABI/contract - approve-with-corrections; R4 ops/executability -
approve-with-corrections) reviewed `PLAN.md` §10 (the O1-O8 sub-plan). Every finding below was
re-verified against the tree by the lead before the walk. Fourteen findings stood; ten were
walked with the maintainer one by one and ruled **A,A,B,A,A,A,A,A,A,A** (recorded in `PLAN.md`
§11).

Core findings (all confirmed against the tree):

- O4 named CALL edges that do not exist: `EdgeKind` has four variants, no Call
  (`edge_ledger.rs:27-37`); the wire's MSG_CALL is host->child only (`proc_wire.rs:44-45`),
  so "exe-origin-first" is inverted - the attributable path is the dl v4 context
  (`host_v4.rs:57`).
- O5 reversed D78's "no mcap dependency enters" (`decisions.md:546`) with no decision, and a
  new crates.io package reds the frozen vendor baseline (`vendor_lock.rs:186-190`).
- O5's three-part header has no source on a real host: `set_contract_ledger` has no
  production caller; `Manifest` has no serializer; `host_id` has 0 code hits.
- O5 named an "export gate" that has 0 code hits.
- O6 named a `burst` clock that `ClockDomain` does not have (`Real|Sim|Step`), and its
  "indistinguishable from live" DoD is literally false and unmeasurable.
- O7 restated a `Stopping -> Starting` transition the state table forbids
  (`lifecycle.rs:62-78`); `modules/03:189`'s "existing §2 edges" is false against its own
  table; the gate passed on a plain restart.
- O1 never said where `status`/`graph` live (`modukit-cli` has no boot code; `run_ops` is a
  bin-private fn; `modukit-runtime` has no `[lib]`), and `graph --view declared|diff` had no
  data source (`dm_report` gives required `requires` only; no `provides` accessor) while its
  DoD forbade kernel public items.
- O3's three-bundle demo could not boot mixed placement: no `CompositeExecutor`, `Supervisor`
  is exe-only, `Kernel::new` is dl-only.
- O2's DoD committed an outcome the hearing may lawfully refuse; O8's deferral list broke
  O8's own DoD (restart budget lifetime-cumulative; `modules/03:57` self-contradiction).

Rulings (PLAN.md §11): 1 O4 shrinks, CALL edges -> H; 2 O5 mcap paperwork first; 3 O5 split
O5a header prerequisites / O5b recorder; 4 O1 lives in modukit-cli; 5 O1 reads manifest
files (no kernel item, no O3 wait); 6 O3 exe-only demo; 7 O7 legal stop/install/start path +
doc fix; 8 O6 pacing vs clock domain + measurable DoD; 9 O2 conditional DoD; 10 O8 absorbs
the restart window and modules/03:57 wording fix.

Preserved disagreement (unchanged): the attach strict-vs-loose reading remains a maintainer
call (`PLAN.md` "O sequencing"). Evidence caliber: all findings in-repo first-hand; no
online verification was run this round.

## 9. Plan re-review and adjudication (2026-12-15)

A second four-role isolated panel (R1 correctness/consistency, R2 evidence/devil's-advocate,
R3 ABI/contract, R4 ops/executability) re-reviewed `PLAN.md` after the ten-ruling write-back.
Verdicts: all four approve-with-corrections. They agreed the §10 spine is sound and the
ruling transcription matches in every place; the failures were the write-back leaving stale
text behind.

Findings (all re-verified by the lead):

- HIGH: §6 still carried ~45 lines of pre-adjudication O prose that contradicted §10 in
  eight places (`watch` back in O1, CALL edges / `exe-origin-first` / `CountersTick`, no
  O5a/mcap, `burst` clock, wrapper-hook recipe without its limit, restart window deferred,
  deploy-list grammar). Fixed: §6 is now a pointer to §10.
- HIGH: the STATUS header said v2 / only the first ten rulings (and missed §11/D122); fixed
  to v5 naming both ten-ruling walks and the four-ruling re-review.
- HIGH/MED: O1 had no invocation grammar / executor / fixture provenance; O7's
  `modukit-bundle update` cannot drive a live kernel; §2/§8 promised export-gate pieces
  from O4/O5 that §10 removed; §1's D2/D4 labels were mis-attached after the reorder and
  cited D121 ruling 2 wrongly; §9 still said UNCOMMITTED.
- MED/LOW: H-call creditor vs CALL-edge attribution path mismatch and unstated gate
  bookkeeping (frame census 14, golden regen, Section E row); O5a missing fdset name,
  manifest/stamp gate targets and the clock-domain field; O3 script-bundle fixture source;
  restart-window parameter home; D122-vs-PLAN D8 wording; mcap headless tool unprovisioned;
  private `proc_supervisor` path; `vendor_lock.rs` path/lines; hypothetical "old gate"
  wording.

Four design questions were walked one by one and ruled **A,A,A,A** (PLAN §11 second pass):

1. O7 driver - an in-process fixture drives stop -> install -> start; `modukit-bundle
   update` stays offline staging; the online trigger waits on O2.
2. O1 grammar + executor - positional manifest paths; `modukit status <manifest>`,
   `modukit graph [--view V] <manifest>...`; `Supervisor` (exe) only.
3. Restart-window parameter - optional `[restart] window` manifest field (D83 tail-add,
   ledger record when landed).
4. H-call creditor split - H-call keeps the exe cross-wall by-id call plus gate
   bookkeeping; new H-call-edge carries the CALL edge family (dl v4 context).

Evidence caliber: all findings in-repo first-hand; no online verification this round.


## 10. Attach reading adjudication (2026-12-15)

The one open call from the re-review (`PLAN.md` "O sequencing"): whether O2's "attach"
means live control of an ALREADY-RUNNING host (strict) or boot-and-read like today's
`--ops` (loose). The maintainer walked it one by one and ruled **B**:

- **Ruling B (loose reading)**: boot-and-read is what O1 already delivers (`modukit status`
  / `modukit graph`, landed in `136306f`). O2 collapses into O1: no hearing, no admin
  channel, no control-panel code is owed. Live control of a running host remains deferred
  until a real operator creditor appears, and any future lane must open with its own
  hearing under D17/D44/D92.
- **Write-back**: `PLAN.md` v6 (§2/§3/§4 O2 clauses, §10 O2 closed + sequencing, §11
  third pass, §12 change log); `docs/plans/README.md` row; D122 clarification appended in
  `.agents/memorys/decisions.md`.

Evidence caliber: all facts in-repo first-hand (`host.rs` no listener; `debug_reader.rs`
does not attach; O1 commit `136306f`). No online verification this round.
