# Panel correctness pass - plan of record

> STATUS: PLAN OF RECORD v2, 2026-12-15 (v1 2026-12-14 + the plan-review panel's
> corrections, `HEARING.md` §7). **ARMED, NOT STARTED** (maintainer: plan
> first, no work). The ten adjudications are in `HEARING.md` beside this file
> (B,A,A,B,B,B,B,A,A,B; ledger D121). The doc-revision pre-work is DONE and
> gate-green (D120 truth correction, D121, architecture §6/§7/§11/§12, modules
> 01/03/04/05/06/10 prose, README/env Windows wording + lever names, features/AGENTS
> counts, check-doc-refs blind-spot fix, D111 S4 rename). The CODE lanes below are
> not started; no lane opens without the maintainer's go order.

## 0. Why this plan

The expert panel (HEARING.md §1) found the architecture's bones correct but the
identity outrunning the shipped surface, plus real defects on already-shipped
surfaces and doc-truth holes. The doc holes are fixed. This plan sequences the
remaining work: fix the shipped-surface defects first (TDD), then land the drawn
ops/orchestration surfaces that make the "service-governance runtime" identity true,
then prove the interop doctrine with one bridge. Identity-level hearings stay gated
on real creditors. Non-goals: MCU/no_std, fleet placement scheduling, certified
hard-RT, a kernel DDS/RTPS stack, native macOS (not a pixi platform; dl-tier dyld
static-init hazard recorded unfixed) - all identity refusals or system-layer neighbors.

## 1. Shape

Four lanes. D (defects) first; O (ops wave) after D; B (bridge) after O; H (hearings)
gated independently on named triggers. D moves no D87-frozen v1 layout (byte-identity
holds); within D, D1/D3/D5 are defect repairs completing already-declared contracts, while
D2 (register_service acceptance) and D4 (bus routing) are HEARING-AUTHORIZED SEMANTIC
FIXES (D121 ruling 2), not pure tail-add - D83's own text calls a semantic change on an
unchanged signature a breakage, which is why they carry a hearing. O needs its own
plan-of-record + DoD refinement before execution (R2 F7: the D120 ruling-4 sequencing
currently has no executable plan); its §4 DoD is PROVISIONAL until that sub-plan lands.
H opens only when its creditor appears.

## 2. Lanes

| Lane | Content | Landing | Gate | Depends | Trigger |
|---|---|---|---|---|---|
| D defects | H1 v4 guard+fixture; H3 namespace guard; H4 crash proxy teardown; H5 bus rung selector; M11 pdeathsig; M13 prose + stale counts + M12 doc | core/runtime/transport + tests + emitter | failing-fixture-first observed; check.sh; parity (v4 door reachable); coverage 80 | none | maintainer go (#2 A) |
| O ops wave (§10 sub-plan) | **O1 read-only monitors** (`modukit status` + `modukit graph --view diff` over the shipped trio/ledger/counters - genuinely zero kernel growth, opens right after D; `watch` stays D32-bell-gated and is OUT); **O2 attach + control panel** (live host attach + D44 ctl - HEARING FIRST: no attach mechanism exists today, D17 no-back-doors + D44 no-second-control-channel are in tension, all three D44 gates are unlanded, `org.modukit.control` has 0 code hits); **O3 boot DAG** (deploy list + start_level ordering + reverse shutdown - a host rework, `start_level` is parsed and consumed nowhere); **O4 ledger/counters/resources** (existing counter getters + edge-ledger fields; caller identity rides D1 v4 context, exe-origin-first); **O5 recorder D16** (mcap, opens in Foxglove Studio); **O6 replay** (virtual publisher + dial, split into two gates); **O7 D8 update verb**; **O8 MED fixes** (M8, M2, M9, M12-if-defined, QoS fold) | core/runtime/cli + demo legs | O1: two new legs in check.sh; O2: hearing + gates landed; all: §10 per-sub-lane DoD | D (O1); D + hearing (O2) | maintainer go |
| H hearings | H-untrusted (signing + capability hard-check + trust veto + quotas + H2 install-probe fix, ONE piece); H-call (CALL service-id, new wire kind + HELLO caps preferred); H-hardrt (system-layer boundary, OS substrate + latency/ordering budget + D20 PTP); H-windows (PAL project); H-ui (K2 compositor) | per-hearing | each held + recorded when its trigger fires | none | named creditors (§7) |
| B bridge | one bridge end-to-end: Foxglove-ws (D61) cheapest, doubles as ops face; type-mapping + QoS translation; export/import gating (unlanded kernel work - the D61 "zero kernel changes" rationale assumed D26/D44 gates that do not exist yet) | a bridge bundle + demo leg | bridge demo leg in check.sh; interop doctrine proven | O4/O5 mapping + export-gate pieces (NOT the whole recorder: the D61 live bridge and the D16 recorder are SIBLING bus consumers - the bridge does not feed the recorder; B after O is risk ordering, not a data-flow dependency) | maintainer go after O |

## 3. Order

D first (defects on shipped surfaces are today's embarrassment/security holes).
Then O: O1 (read-only monitors) may open right after D; O2 (attach + control
panel) opens only after its hearing; O3-O8 per the O sub-plan. B after O is risk
ordering (shared type-mapping/export-gate machinery lands once), NOT a data-flow
dependency - the D61 live bridge and the D16 recorder are sibling bus consumers
(D61(a): the recorder stays ours, foxglove-sdk never enters the recording path).
H independent, each gated on its creditor - never pre-pulled (D92: no lane without
a creditor). D and O are serial by default (shared kernel seams); H deliberation
may run parallel to D/O execution (hearing is deliberation, not code).

## 4. Definition of done

- D: every HIGH fix (and M11) has a failing fixture observed RED before the fix, then
  GREEN; the v4 door is reachable by a real major-4 dual-placement fixture via
  `tests/abi_v4_door.rs` + an exe cross column + a check.sh leg that greps its PASS
  line and FORBIDS skip-green proof (a door suite whose fixture cannot build must not
  count as acceptance); an explicit `offset_of!` layout pin for HostAbiV4 (first nine
  fields offset-equal to HostAbiV3, size delta exactly one pointer); check.sh green;
  coverage >= 80 by `pixi run -e cov cargo llvm-cov --workspace` with the D84 boundary
  exclusions; no D87-frozen v1 layout moved; M12 asymmetry documented as deliberate.
- O: RESOLVED into §10 (written 2026-12-15) - per-sub-lane landing, gate and DoD for
  O1-O8, each today-claim verified against the tree. §10 supersedes this bullet. O1 -
  `modukit status` + `modukit graph --view diff` over the shipped trio/ledger/counters
  with zero kernel growth (`watch` stays D32-bell-gated, OUT of O1); O2 - an operator can
  attach to a RUNNING host and press ctl buttons through gates landed by its hearing;
  O3-O8 per §10. "Attach" means live control of an already-running process, not today's
  boot-and-read `--ops`; nothing in the repo supports it today (see §10 O2).
- H: each hearing held when its trigger fires, recorded as a D-entry / HEARING.md.
- B: one bridge runs end-to-end as a standing demo leg, proving the bridge-only
  interop doctrine (M14) before a real OEM creditor arrives.

## 5. Lane D detail (TDD, failing fixture first; order = the adjudicated H1 -> H4 -> H5 -> H3)

- D1 H1 (v4 dead door): add a `validate_v4` arm in `executor.rs:227-259` mirroring
  `validate_v3` (`:284-298` checks size guard + start/stop non-null; descriptor shape is
  identical for all majors, so the arm is the exact missing tail-add executing the
  already-adjudicated D115). Flip the stale `unknown_major_4` rejection test
  (`executor.rs:474-490`) - it is a test CORRECTION (born in wave-2 T1 when major 4 was
  genuinely unknown), not a reversed refusal: replace that cell with a major-5/99 liar
  cell so unknown-major fallthrough stays proven. Acceptance matrix = `tests/abi_v4_door.rs`
  (per the `abi_v2_door.rs`/`abi_v3_door.rs` pattern) + an exe cross column (per
  `tests/abi_v2_cross.rs`) + a check.sh leg grepping its PASS line; the leg must FAIL when
  the fixture cannot build (no skip-green). Add an explicit `offset_of!` layout pin
  (HostAbiV4 first nine fields offset-equal to HostAbiV3; size delta one pointer) - v4 has
  NO layout pin today (v2: `abi_v2_door.rs:70-96`, v3: `abi_v3_door.rs:168-219`).
  `check-embed-parity.sh` stays TEXTUAL (names/fields/constants); it never runs `validate()`,
  which is why acceptance semantics were the ungated dimension. C++ v4 context view: the
  context struct is a different grammar (`struct modukit_runtime_context_v1 {` with inline
  fn-pointer members, `modukit_bundle.h:323`), not the `typedef struct tag` anchor
  `parse_struct_fields` handles - so EITHER a new parser arm OR a hand-written C++ context
  view with a unit pin (the parity script already anticipates hand-written, `:129-130`);
  golden regen required either way. Flipping major-4 acceptance is a sanctioned semantic
  change (the shipped header already promises majors 1..4; v2/v3 precedent) - name it in the
  D-entry, do not treat it as a break needing a hearing.
- D2 H4 (crash presence): drop proxies on the crash-stop path (or in `proc_supervisor.rs`
  poll), emit `Unregistered` at reap (`drop_proxies` `executor_proc.rs:687-695` and the
  event `registry.rs:284` already exist). Mechanism: on crash `entry()` fails post-reap so
  `stop` early-returns at `:555` before `drop_proxies` at `:627`; the FAILED handle stays
  in the table so `Drop` (`:910-921`) never runs - the fixture must assert the
  handle-RETAINED case (proxies gone at reap, on_down fires), not the handle-dropped one.
  A registering crasher fixture (REGISTER then crash; stand-ins register nothing today,
  `:246-247`; script-door fixtures make it cheap) - failing first.
- D3 H5 (bus rung asymmetry): route `subscribe` through the same active-rung selector as
  publish (`embed.rs:305-330`; `recv`/`unsubscribe` operate on `BUS_QUEUES` by queue id and
  need NO selector - scope D3 to subscribe). The alternative "document the bus as
  rung-local and stop migrating publish" is STRUCK: it reverses the accepted D110 behavior
  and reds the standing `demo-wave2-bundle-py.sh:361-369` leg (host-origin publish crossing
  the wall) - a break-by-hearing, not a free choice; re-opening D110 needs its own hearing.
  Latch semantics: `SUPERVISOR_ACTIVE` (`embed_sup.rs:43,56,83`) is set at first
  `sup_install` and NEVER reset - keep it sticky. D2 must not touch the latch: if an
  implementer "improves" the selector to track live ACTIVE bundles, a crash -> FAILED
  transition would flip the bus back to ambient and orphan existing supervisor-bus
  subscriptions (the D2 x D3 interaction). Mixed-rung bus fixture - failing first.
- D4 H3 (namespace guard): put the guard at the SHARED registry door with a KERNEL
  EXEMPTION, not at "two doorways". Every registration path funnels through
  `Registry::register` (`registry.rs:162-199`): the dl trampoline (`kernel.rs:155`), the
  embed verb `modukit_embed_register_service`, exe `install_proxies`
  (`executor_proc.rs:659-680`), the v2 host door (`host_v2.rs:93`), the v4 context door
  (`host_v4.rs:201`) - AND the kernel's own `register_platform` boot (snapshot/event_stream/
  ledger_dump/clock, `wiring.rs:32-44,97-111`). A guard only at the two named sites leaves
  the v2/v4 context doors open to impersonation; a guard inside `register` without an
  exemption rejects the kernel's own platform services and BREAKS BOOT. `register` has no
  caller-identity parameter today, so the exemption is a real design choice: a `pub(crate)`
  internal registration door (preferred) or a trusted-caller marker. The impersonation
  fixture must cover the v4-context path and the exe REGISTER path; add the reservation to
  the header comment (`modukit_bundle.h:77-84` register_service carries no namespace clause
  today - comment-only, not an ABI move). This door is load-bearing for the future
  untrusted tier (H-untrusted) - get the kernel/bundle boundary right once.
- D5 M11 (hung-runner orphan): `PR_SET_PDEATHSIG` via an `unsafe pre_exec` closure at the
  spawn site (`executor_proc.rs:244-278`, no pre_exec today) - NOT a one-liner: cfg(linux)
  gate; the signal fires when the spawning THREAD exits, not the process (cargo-test or
  worker-thread spawns would kill children while the host lives - the production host spawns
  on the main thread, `host.rs`); the fork->prctl race needs a `getppid()` re-check; the
  no-runner stand-in path (`manifest.entry.runner` optional, `:248`) needs it too. A
  hung-runner orphan test (child blocked in a long call survives host SIGKILL today) -
  failing first; RED-first binds M11 too.
- D6 cheap fold-ins: (a) stale counts - the numbers are NOT interchangeable: 16 = the
  generated-skin walk count (the skins really walk 16), 18 = the current rung-0 face, 25/26 =
  face totals at different dates. Decide the semantics per site BEFORE editing; sweep the
  siblings in one pass (`codegen/embed.rs:19-20`, `codegen/py.rs:11`, `codegen/js.rs:21`,
  `capability-ledger.md:44,52`, `executor.rs:215` "(1 or 2)"); `check-capability-ledger.sh`
  checks ROW EXISTENCE only, never counts, so the legend is gate-invisible. Side stale:
  `capability-ledger.md:154` bell payload (T2 amendment: gen ++ token ++ label, LOSSY_RING=64)
  and `modukit_bundle.h:123` guard-2 wording. (b) M13 - do NOT rewrite `modules/01:59-68`:
  it is the adjudicated D115 ruling-4 citation ("one ambient kernel per process is a standing
  design rule"). The real inconsistency is that the shipped embed face runs TWO ambient
  kernels (dl + supervisor, `embed_sup.rs`, "TWO RUNGS, TWO AMBIENT KERNELS"
  `embed.h:240-253`). Reconcile by SCOPING the rule in prose ("one per rung") as a D115
  clarification note appended to the ruling text - a ruling citation is append-only. (c) M12 -
  document the single-direction panic wall as deliberate (dl trusted tier, abort is not UB;
  `embed_codec.rs:386` guards the embed direction, host-table callbacks are unguarded).

## 6. Lane O detail (needs sub-plan + DoD before opening; split into O1-O8)

O is the D120 ruling-4 "ops faces + update first" volume and absorbs the MED dispositions
(ruling 10). It is the largest lane and is NOT executable as one unit - the plan-review
panel found its DoD named mechanisms that do not exist. Sub-lanes:

- O1 read-only monitors: `modukit status/watch/graph` (D32) over the shipped introspect
  trio + ledger + counters (`wiring.rs`, `counters.rs`, `edge_ledger.rs`). Genuinely zero
  kernel growth, zero privilege - the donor shape holds (Celix shell_tui is an ordinary
  bundle on public APIs, `.refinfo/celix/bundles/shell/shell_tui`; VSOA vcl/vcx are ordinary
  protocol clients - live fetch, unpinned). Opens right after D.
- O2 attach + control panel: HEARING FIRST. No attach-to-a-running-host mechanism exists
  (`host.rs:11` hosts exactly one manifest; `--ops` boots a FRESH kernel, runs one read-only
  command, exits; `debug_reader.rs:4-6` "does not attach to a running host"; no listener
  socket). An out-of-process tool cannot reach in-process services without a new host-side
  admin surface - which sits in tension with D17 "no back doors" and D44 "no second control
  channel". The D44 gates (D37 identity, D26 `org.modukit.control` - 0 code hits, D35 ring
  audit of denied actions) are all unlanded. The hearing decides the attach surface ONCE -
  it becomes the permanent admin channel for every future tool; deciding it under pressure
  inside a mega-lane risks exactly the second control channel D44 forbids.
- O3 boot DAG: multi-bundle host boot + deploy-level bundle list + reverse-order shutdown
  (`modules/03` §7). `start_level` is parsed and consumed nowhere; the kernel doors exist
  (`tests/two_bundle.rs` proves multi-bundle dependency-driven advance) - this is a HOST
  rework, not "consume a field".
- O4 ledger/counters/resources: edge-ledger CALL edges need caller identity across the ABI,
  which the kernel cannot attribute for dl-origin calls today (`edge_ledger.rs:11-14`); ride
  the D1 v4 per-bundle context (`host_v4.rs:316-319`), exe-origin-first (wire origin is
  attributable). D21 latency fields/CountersTick, D22 ResourceTick fold here.
- O5 recorder (D16): mcap writer; adoption health check owed (`modules/09:64-67`); opens in
  Foxglove Studio per D17.
- O6 replay: virtual publisher + dial under step/burst (`modules/09` §3) - at least as big
  as the recorder; split so the mcap check and the dial authority stay honest.
- O7 D8 update verb. O8 MED fixes.

O8 MED fixture mechanisms (feasible WITHOUT a load framework - name the recipe per MED):
- M8 DM lossy channel: `registry.rs:93` EVENT_QUEUE=64, `:113-116` try_send drops on Full
  silently - emit 65+ events without draining, assert the missed DM transition (deterministic).
  Selection mismatch: `lookup` picks first-in-id-order (`:295-302`) while `acquire` picks
  top-ranked (`:213,234`) - two registrations of one id with different rankings is RED today.
  The sub-plan names which sub-defect (channel drop vs snapshot-then-subscribe gap,
  `dm.rs:53-65`) it fixes.
- M2 timeouts: constants at `executor_proc.rs:48-63`, manifest `start_timeout` parsed and
  inert - a script runner that sleeps before HELLO/START-ack (script-door infra exists, D107)
  + a short manifest timeout.
- M9 wall pump: the hook fires after the topics lock drops (`bus.rs:270-281`), so hook order
  != publish order; `pump_topic`'s belt double-delivers under concurrent publishers. Use a
  wrapper hook + barrier (`set_publish_hook` is pub, `bus.rs:288`) - forced interleaving, NOT
  a stress loop (edit-safety #30 flake discipline). Control-frame shed: `Outbox.push` evicts
  oldest regardless of kind (`bus_wire.rs:99-120`) - fill with data frames, assert a queued
  STOP survives (deterministic unit test).
- M12 callback wall: D6 already documents the LOW asymmetry; O8 lists it ONLY if a code
  change is defined (host-table callback `catch_unwind`), else it is done by D6 - no double
  bookkeeping.

Remaining LOW dispositions: restart budget lifetime-cumulative (`proc_supervisor.rs:311-322`)
- a systemd-style window (StartLimitIntervalSec, model knowledge) is a policy change, defer;
bus QoS overwritten per publish (`bus.rs:208`) - cheap, fold into O8; dl uninstall from
ACTIVE - `modules/03` §2 legalizes RESOLVED/FAILED/INSTALLED only, defer and name the
ruling; ABBA lock order - the prior panel's finding carried NO file:line and the plan-review
lens could not reproduce a cycle from `bus_wire.rs` - pin the lock pair before folding, or
drop it (constraints.md #5 evidence standard).

## 7. Lane H triggers (named, gated - never pre-pulled; the MAINTAINER declares a trigger fired)

- H-untrusted: first untrusted-tier bundle. Lands signing + capability hard-check +
  trust-tier veto + resource quotas (D22) + the H2 install-probe fix (probe in a
  disposable child, or read the descriptor without dlopen; same fix addresses the macOS
  dyld static-init hazard) as ONE piece. The trigger wording must name the probe. This is
  the most detectable trigger (a manifest trust field / a vendor onboarding is a repo event).
- H-call: first real multi-service exe-child by-id cross-wall consumer. Mechanically a NEW
  wire kind + HELLO caps bit is record-tier tail-add (the wire ledger's own rule,
  `modukit_wire.h:201-203`; WIRE_VERSION stays 1; keep replies on RESULT; note the caps are
  child-declared only - no parent->child caps channel exists, so a host->child new kind
  needs caps gating or an old child answers nothing but a typed timeout). The HEARING is
  the maintainer's governance choice for the addressing-semantics decision under D92
  creditor discipline - not something D83 mechanically demands for a new kind.
- H-hardrt: first industrial motion-control creditor. Defines the system-layer real-time
  plane boundary (OS substrate: PREEMPT_RT/linuxptp/TSN on Linux, or a certified-OS
  neighbor; latency/ordering budget; D20 PTP interface). Hard-RT never rides the bundle
  bus (dl non-preemptible). Certified RT (ASIL-D) is not chased.
- H-windows: a Windows creditor, sequenced after the ops faces per D121 ruling 7. PAL
  project (socketpair->named-pipe/AF_UNIX shim, fdpass->HANDLE duplication,
  memfd->CreateFileMapping, event_fd->IOCP). The C contract survives any port unchanged.
- H-ui: a concrete beachhead UI demand rings K2. Ruling 8 ordered the demand + owner
  NAMED so the trigger is fireable (the HMI beachhead is its own creditor,
  `architecture.md` §1); the plan cannot invent the demand - it records that the
  maintainer names it when the beachhead project surfaces a UI-composition requirement
  (multi-process frame submission or input routing), and that until then the demotion
  stands.

## 8. Lane B detail

After O lands the shared mapping/export-gate pieces (O4/O5), build ONE bridge end-to-end -
Foxglove-ws (D61) is cheapest and doubles as an ops face. It proves the bridge-only interop
doctrine (M14:
zero bridges exist today, so the doctrine is a design claim, not a tested property),
exercises type-mapping + QoS translation + export/import gating before a real OEM
creditor. A ROS2 exe bundle (D56-D60) is the alternative second proof. The bridge
boundary copies; zero-copy never crosses it (D15). Note B is not pure bridge-bundle work:
its export/import gating needs the unlanded D26 capability enforcement (shared with O2
and H-untrusted - land the minimal enforcement seam once, with the hearing's requirements
in view).

## 9. Open items / deviations

- Code lanes D/O/B ARMED NOT STARTED; no lane opens without the maintainer's go order.
- O is NO LONGER PROVISIONAL: §10 carries the O1-O8 sub-plan (landing + gate + DoD per
  sub-lane, every today-claim verified 2026-12-15). O2 still opens only after its
  attach/control hearing; O1 opens right after D.
- The doc-revision pre-work is DONE and gate-green on this working tree, but UNCOMMITTED -
  a fresh clone does not see it; commit the pre-work + this plan before handing D to a
  fresh engineer.
- D120 stands (truth-corrected); D3 "no hard RT" unchanged; v1 frozen surfaces untouched.
  D2/D4 are hearing-authorized semantic fixes (D121 ruling 2), not tail-add.
- Hearings H are gated on creditors; the system-layer hard-RT boundary hearing is
  authorized but NOT held (D120 ruling 2 / D121 ruling 6).
- M3 zero-copy-on-bus integration stays Stage5+ (D120 open item); M10 -> H-call; M14 -> B.
- Plan-review panel (2026-12-15, four roles) folded: D2 shared-door + kernel exemption,
  D4 struck the D110-reversing branch + latch semantics, D order restored to H1->H4->H5->H3,
  D1 offset pin + acceptance matrix (no skip-green) + honest C++ context scope, M11
  right-sized, O split O1-O8 with the attach hearing, B's recorder dependency corrected
  (sibling consumers), MED fixture recipes named, H triggers carry a declarer, M13
  reconciled with D115 ruling 4 instead of rewriting it, count semantics (16/18/25/26)
  fixed per site, macOS out + Windows-after-ops carried in.
- "Ten adjudications" = the eight D121 core rulings + rulings 9/10 (follow-ups);
  D121/architecture prose says "eight rulings" for the core - both are correct, label
  carefully.
- Format lesson PIT-53: adjudication presentations must be plain language.
## 10. O sub-plan (O1-O8: landing, gate, DoD) - written 2026-12-15

This section REPLACES §4's PROVISIONAL O DoD line by line. Every "today" claim below was
verified against the tree on 2026-12-15; where the earlier prose named a mechanism the code
does not have, the correction is stated in place (PIT-45: a plan whose mechanism is fiction
is a defect, not a draft). O still does not open on this section alone - it needs the
maintainer go order, and O2 needs its hearing first.

### O0. Verified starting truth (do not re-derive)

- **CLI today**: `modukit` has exactly three subcommands - `new`, `doctor`, `version`
  (`crates/modukit-cli/src/main.rs:35-50`). There is NO `status`, NO `watch`, NO `graph`.
  D44/D32 describe them as future faces; they are not present under any other name.
- **The only ops surface today** is `modukit-host --ops=<lb|query:<filter>|dm>`
  (`crates/modukit-runtime/src/host.rs:64-99,149-152`, `run_ops` `:200-245`): it boots a
  FRESH kernel, runs ONE read-only command, prints, graceful-stops, exits. Three
  commands, read-only, no attach. Four unit tests pin it (`:261-292`).
- **`org.modukit.control` has zero code hits** (grep over `.rs/.h/.toml`: 0). The D26
  capability word, the D37 identity gate and the D35 ring audit that D44's panel depends
  on are all unlanded.
- **Data supply exists and is sufficient for read-only monitors**: platform services
  `org.modukit.snapshot|event_stream|ledger_dump|clock` register at boot
  (`wiring.rs:32-44,97-111`); `registry.snapshot() -> Vec<RegisteredService>`
  (`registry.rs:365`); `edge_ledger::EdgeLedger::{since_seq,retained,drops}`
  (`edge_ledger.rs:126,141,151`); counters as `GateCounters`/`CountersView` with
  `registry_acquires|releases|lifecycle_transitions|load_ok|load_fail|process_crashes|
  process_restarts` (`counters.rs:17-115`).
- **Correction 1**: `CountersTick` / `ResourceTick` have ZERO code hits - they are D21/D22
  record names, not shipped types. O4's honest scope is "surface the existing counter
  getters and ledger fields", not "land a tick type".
- **Correction 2**: `start_level` is parsed (`manifest.rs:101,247,396`) and consumed
  NOWHERE outside the manifest layer; the host passes a literal `0`
  (`modukit-runtime/src/main.rs:136`). O3 is therefore a host rework, not field plumbing.
- **Kernel-level multi-bundle works**: `crates/modukit-core/tests/two_bundle.rs` proves
  dependency-driven advancement. The host (`host.rs:11`, "V0 hosts exactly one manifest —
  nothing more") is what does not.

### O1. Read-only monitors (`modukit status`, `modukit watch`, `modukit graph`)

- **Landing**: three read-only subcommands, ordinary clients of the shipped trio/ledger/
  counters. `status` = one-screen snapshot (D44 year-1 face: state, services, topics with
  drop counters, jobs). `graph --view declared|observed|diff` = dot export over the
  manifest ledger and the edge ledger, `diff` default (D32). `watch` = the TUI rung, but
  D44/D32 gate it on the D32 bell (plugin count > 20 or a second team) - **O1 ships status
  + graph only**; watch stays bell-gated and is NOT part of O1's DoD.
- **Shape constraint**: the commands run over the existing `--ops` boot-and-read path or
  an equivalent one-shot over a fresh kernel. Zero kernel growth, zero new ABI verb,
  zero new privilege. If a command needs something the trio cannot serve, that is a wrong
  command, not a missing back door (D17 constitution, verbatim).
- **Gate**: two new demo legs in `check.sh` (`demo-ops-status`, `demo-ops-graph`) that boot
  a fixture host, run the command, and grep a PASS line asserting real content (a known
  service id in `status`; a known declared-vs-observed edge in `graph --view diff`).
  Red-first: each leg must be observed FAILING before the subcommand exists.
- **DoD**: `modukit status` prints a real host's snapshot; `modukit graph --view diff`
  names at least one real edge class from a fixture; both legs stand in `--list` and
  CONSTRAINTS; no kernel crate gains a public item; `check-capability-ledger.sh` unchanged
  (no new verbs).

### O2. Attach + control panel - HEARING FIRST, and the hearing is the deliverable

- **Why it cannot be folded into O1**: "attach" in the strict reading is live control of an
  ALREADY-RUNNING process. Nothing in the repo supports it: `host.rs` hosts one manifest
  and exposes no listener; `debug_reader.rs:4-6` states in its own header "does not attach
  to a running host"; `--ops` boots a fresh kernel. Reaching an in-process service from an
  out-of-process tool needs a NEW host-side admin surface.
- **Why it is a hearing and not a task**: such a surface is in direct tension with D17 ("no
  back doors") and D44 ("there is NO second control channel"). Whatever the hearing
  decides becomes the permanent admin channel for every future tool (graph UI, recorder
  control, debug adapters). Deciding it under schedule pressure inside a mega-lane is how
  the second control channel D44 forbids gets built by accident.
- **Hearing inputs (all verified, none landed)**: D44's ledger-native control panel
  (`start/stop/restart/reap` as hand-cranked twins of adjudicated automations), D37
  identity gate, D26 `org.modukit.control` capability word (0 hits), D35 ring audit of
  every action including denials. `org.modukit.control` needs a D26 vocabulary row AND
  enforcement; today it is a decision, not a word in code.
- **DoD**: a hearing recorded as a D-entry naming (a) the attach transport (the candidates
  worth tabling: a Unix socket under a host-owned path, an inherited fd, or a
  ledger-published one-shot escalation - NOT a TCP port, NOT a new wire kind), (b) the
  identity/authorization gate, (c) the audit obligation, (d) which D44 verbs go through it.
  Then: gates landed, an operator can attach to a running host and press a ctl button,
  a demo leg proves attach + one control action + its audit event, and every denied action
  lands as a ring event.
- **Stop rule**: if the hearing is not held, O2 does not exist. O3-O8 do not depend on it.

### O3. Boot DAG (multi-bundle host)

- **Landing**: `modukit-host` accepts a deploy list (or a directory of manifests) instead of
  exactly one manifest; boot order from `start_level` plus the dependency graph; reverse
  order on shutdown. The kernel already advances multi-bundle dependencies
  (`tests/two_bundle.rs`) - the host loop is the work.
- **Gate**: a demo leg `demo-host-deploy` booting three fixture bundles across two start
  levels, asserting the observed start order, the reverse stop order, and that a bundle
  whose provider failed parks rather than starts. Red-first.
- **DoD**: the three assertions above stand as one leg; the single-manifest path stays
  working (both shapes tested); `--ops` still functions over a multi-bundle host.

### O4. Ledger / counters / resources

- **Landing**: whatever of D18/D21/D22 the shipped ledgers can already express, surfaced -
  the counter getters and edge-ledger fields listed in O0. Caller identity on CALL edges
  needs attribution across the ABI, which the kernel cannot do for dl-origin calls today
  (`edge_ledger.rs:11-14`); that piece rides D1's v4 per-bundle context
  (`host_v4.rs:316-319`) and lands **exe-origin first** (wire origin is attributable).
- **Correction carried**: do not invent `CountersTick`/`ResourceTick` types; extend
  `CountersView`/`EdgeRecord` if a field is genuinely missing.
- **Gate**: a unit test asserting a dl-origin CALL edge is honestly marked unattributed
  (not silently blank); an exe-origin CALL edge carries the child's id. Red-first.
- **DoD**: `graph --view diff` and `status` show caller identity where it is attributable
  and an explicit unknown where it is not; no fabricated attribution.

### O5. Recorder (D16)

- **Landing**: an ordinary `export`-gated bus subscriber producing mcap, carrying the
  three-part header (fdset + manifest snapshot + host/ABI stamps), LOSSY gaps as a
  separate stats stream (D16 verbatim: never re-encoded, tail-skippable).
- **Adoption health check is part of the lane** (`modules/09:64-72`): a recording must open
  in Foxglove Studio. Failure there triggers the fallback container, not a format
  negotiation with the kernel.
- **Gate**: `demo-ops-record` records a fixture session and asserts the header parts, the
  record count and the gap stats; the mcap file parses back through its own reader. The
  Foxglove open is MANUAL evidence (no headless Foxglove) - recorded in the plan's ledger,
  never claimed as a gate.
- **DoD**: file round-trips through our own reader; Foxglove open recorded as manual
  evidence or the fallback container adopted with a reason.

### O6. Replay

- **Landing**: virtual publisher re-entering identical envelopes; clocks `realtime|burst|
  step`; capture timestamps preserved, timing explicitly NOT (D16's monotonic-offset rule).
- **Sizing note**: D16 and the plan-review panel both say this is at least as big as O5.
  It splits into two gates so neither half can fake the other: (a) burst feeds the contract
  suite as fixtures (deterministic, compares content); (b) a live dial under
  realtime/burst reproduces wall-time ordering as observed, not as fabricated.
- **Gate**: `demo-ops-replay` - record a step-clock session, replay burst, assert
  consumer-observed content equality and identical envelopes; a second assertion that
  replay is indistinguishable from live at the consumer boundary.
- **DoD**: both assertions stand; the replay path introduces no kernel change.

### O7. D8 update verb

- **Landing**: the stop-based update face D8 adjudicated - `dl` stages and activates on next
  boot; `exe` swaps inside STOPPING->STARTING under restart policy; consumers see exactly
  one Unregistered->Registered pair (`decisions.md` D8 verbatim). `parallel_ok` stays inert.
- **Gate**: a demo leg asserting one Unregistered->Registered pair per update and no new
  state entering the machine.
- **DoD**: the pair assertion stands for dl and exe; no new lifecycle state exists.

### O8. MED fixes (fixture recipes from §6, now scheduled)

Each MED becomes one failing test first, then the fix. The recipes in §6 stand; this
sub-lane only adds order and a gate:

- **M8** DM lossy channel: 65+ undrained events, assert the missed-DM transition; then the
  `lookup` (first-in-id) vs `acquire` (top-ranked) selection mismatch as a second test.
- **M2** start/stop timeouts: script runner sleeping past a short manifest timeout.
- **M9** wall pump order: wrapper hook + barrier (forced interleaving, not a stress loop),
  plus the `Outbox.push` STOP-survives-a-full-queue assertion.
- **M12**: only if a code change is defined (host-table callback `catch_unwind`) - otherwise
  D6's documentation closes it. No double bookkeeping.
- **Bus QoS overwritten per publish** (`bus.rs:208`): cheap, folds here.
- **Deferred, not scheduled**: restart budget lifetime-cumulative (policy change);
  dl uninstall from ACTIVE (needs a ruling, `modules/03` §2 legalizes three states only);
  ABBA lock order (unreproduced - pin the lock pair or drop it, constraints.md #5).
- **DoD**: each scheduled MED has a test that was RED before its fix; deferred items carry
  their ruling or their non-reproduction note.

### O sequencing and the one open call

O1 -> O3 -> O4 -> O5 -> O6 -> O7 -> O8, with O2 in parallel only after its hearing (it
shares no code with the rest, so its timing is free). O5 before O6 is the only hard order
inside O (replay consumes the recorder's file). **Open maintainer call**: O2-only-if-hearing
is written for the STRICT reading of "attach" (live control of a running process). On the
LOOSE reading (boot-and-read, i.e. today's `--ops` grown into `status`/`graph`), O2 does not
exist as a lane - it collapses into O1 and no hearing is needed.

## 11. Change log

- 2026-12-15 v3: §10 O sub-plan added (O1-O8 with per-sub-lane landing, gate, DoD, each
  today-claim verified against the tree); two plan-era mechanisms corrected in place
  (`CountersTick`/`ResourceTick` do not exist; `start_level` is parsed and consumed
  nowhere); `watch` explicitly bell-gated out of O1; O2's hearing inputs enumerated.
- 2026-12-15 v2: plan-review panel (four roles) folded - see `HEARING.md` §7 and §9.
- 2026-12-14 v1: plan created from D120/D121.
