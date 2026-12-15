# Panel correctness pass - plan of record

> STATUS: PLAN OF RECORD v6, 2026-12-15 (v1 2026-12-14; v2 folded the plan-review
> panel, `HEARING.md` §7; v3-v4 folded the O sub-plan and its ten adjudications,
> `HEARING.md` §8 + §11; v5 folded the second review of the plan and its four
> rulings, `HEARING.md` §9; v6 records the attach-reading ruling B, `HEARING.md`
> §10). **O WAVE + B BRIDGE LANDED** (maintainer go order given; D lane and
> O1/O3/O4/O5a/O5b/O6/O7/O8 landed; O2 closed by ruling B; B bridge landed as D124;
> H hearings stay gated on named creditors). Two ten-ruling walks are recorded: the D121 review
> (B,A,A,B,B,B,B,A,A,B; `HEARING.md` §3; ledger D121) and the O sub-plan review
> (A,A,B,A,A,A,A,A,A,A; `PLAN.md` §11; `HEARING.md` §8), plus a four-ruling
> re-review (A,A,A,A; `HEARING.md` §9) and the attach ruling (B; `HEARING.md`
> §10). The doc-revision pre-work is DONE, gate-green and COMMITTED
> (`fbeb963`/`ced7c7f`/`b141468`/`ac31f89`/`b4613ac`; D122 minted).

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
holds); within D, D1 (v4 door), D2 (crash presence) and D5 (pdeathsig) are defect repairs
completing already-declared contracts, while D3 (H5 bus rung routing) and D4 (H3
namespace guard: register acceptance) are semantic changes on an unchanged signature
(D83 calls that a breakage) - they are authorized as defects-first fixes by D121 ruling 2,
not as pure tail-adds. O's plan-of-record + DoD live in §10 (adjudicated 2026-12-15, §11,
and re-reviewed with four more rulings, HEARING §9); O2 additionally needs its hearing
first. H opens only when its creditor appears.

## 2. Lanes

| Lane | Content | Landing | Gate | Depends | Trigger |
|---|---|---|---|---|---|
| D defects | H1 v4 guard+fixture; H3 namespace guard; H4 crash proxy teardown; H5 bus rung selector; M11 pdeathsig; M13 prose + stale counts + M12 doc | core/runtime/transport + tests + emitter | failing-fixture-first observed; check.sh; parity (v4 door reachable); coverage 80 | none | maintainer go (#2 A) |
| O ops wave (§10 sub-plan, adjudicated §11) | **O1 read-only monitors** (`modukit status <manifest>` + `modukit graph [--view V] <manifest>...` in `modukit-cli`; declared read from manifest files; Supervisor exe only; zero kernel growth; `watch` bell-gated OUT); **O2 attach + control panel** (CLOSED 2026-12-15 by attach ruling B: loose reading, merged into O1; no hearing; live control deferred to a future creditor); **O3 boot DAG** (manifest directory, `start_level` ordering, reverse shutdown; exe script bundles only); **O4 ledger/counters** (existing getters/fields only; CALL edges -> H-call-edge (§7)); **O5a header prerequisites** then **O5b recorder D16** (mcap after its D-entry + baseline amendment; headless file check in gate); **O6 replay** (pacing knob vs kernel clock domain; measurable DoD); **O7 D8 update verb** (stop -> RESOLVED -> install -> resolve -> start; in-process fixture drives; bundle CLI staging only; online trigger waits on O2; modules/03:189 fix owed); **O8 MED fixes** (+ restart budget window, modules/03:57 fix; M8, M2, M9, M12-if-defined, QoS fold) | core/runtime/cli + demo legs | O1: two new legs in check.sh; O2: hearing + conditional gates; all: §10 per-sub-lane DoD | D (O1); D + hearing (O2); no O1->O3 wait | maintainer go |
| H hearings | H-untrusted (signing + capability hard-check + trust veto + quotas + H2 install-probe fix, ONE piece); H-call (CALL service-id, new wire kind + HELLO caps preferred); H-hardrt (system-layer boundary, OS substrate + latency/ordering budget + D20 PTP); H-windows (PAL project); H-ui (K2 compositor) | per-hearing | each held + recorded when its trigger fires | none | named creditors (§7) |
| B bridge | one bridge end-to-end: Foxglove-ws (D61) cheapest, doubles as ops face; type-mapping + QoS translation; export/import gating (unlanded kernel work - the D61 "zero kernel changes" rationale assumed D26/D44 gates that do not exist yet) | a bridge bundle + demo leg | bridge demo leg in check.sh; interop doctrine proven | O5b record model/mapping (NOT the whole recorder: the D61 live bridge and the D16 recorder are SIBLING bus consumers - the bridge does not feed the recorder; B after O is risk ordering, not a data-flow dependency); B's export gating rides the unlanded D26 seam (no export gate exists, §10 O5) | maintainer go after O |

## 3. Order

D first (defects on shipped surfaces are today's embarrassment/security holes).
Then O: O1 (read-only monitors) may open right after D; O2 closed 2026-12-15
by attach ruling B (loose reading, merged into O1; no hearing); O3-O8 per the
O sub-plan. B after O is risk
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
  `modukit status` + `modukit graph --view diff` in `modukit-cli` over the shipped trio/
  ledger/counters with zero kernel growth (`watch` stays D32-bell-gated, OUT of O1); O2 -
  CLOSED 2026-12-15 by attach ruling B (loose reading): boot-and-read is what O1 already
  delivers; O2 collapses into O1 and no hearing is held; live control of a running host is
  deferred to a future creditor and its own hearing; O3-O8 per §10. Re-review rulings:
  O1 takes positional manifest paths and boots
  the exe-only `Supervisor`; O7 is driven by an in-process fixture (CLI stages only; the
  online trigger waits on O2); the restart window is an optional `[restart] window`
  manifest field; the CALL edge family sits under a new H-call-edge hearing.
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

## 6. Lane O detail - SUPERSEDED by §10

This section is kept only as a pointer: the O1-O8 sub-plan, its per-sub-lane landing, gate
and DoD, and the ten rulings live in §10 and §11. The pre-adjudication prose that stood
here was RETRACTED by the 2026-12-15 write-back (it named CALL edges in O4, the
`exe-origin-first` order, `CountersTick`/`ResourceTick`, `watch` in O1, the `burst` clock,
the wrapper-hook recipe without its limit, and deferred the restart window - all opposite
to what §10 now says). Do not implement from this section; read §10.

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
  creditor discipline - not something D83 mechanically demands for a new kind. Gate
  bookkeeping the tail-add touches: `check-wire-parity.sh:78` pins the frame census at 14
  (`-ne 14`); the wire goldens need regen; and the capability-ledger Section E `MSG_*` row
  is pinned name AND value both directions (`check-capability-ledger.sh:117-155`).
- H-call-edge: first real "who calls whom" observability consumer (the CALL edge family
  moved out of O4 by §11 ruling 1; re-review ruling 4 split it off H-call). The
  attributable path is the dl v4 context (`RuntimeContext.bundle`, `host_v4.rs:57`); the
  wire MSG_CALL is host -> child only (`proc_wire.rs:44-45`), so this creditor is NOT the
  exe cross-wall one. Adding the edge family touches frozen `modukit_event_kind`
  (`contracts/modukit_embed.h:102-110`), a codec arm (`embed_codec.rs:130-137`) and golden
  regen; the event enum is unchecked by `check-embed-parity.sh` today (the script checks
  the host tables only).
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

After O lands the recorder (O5b) and its record model, build ONE bridge end-to-end -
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
- O is adjudicated: §10 carries the O1-O8 sub-plan (landing + gate + DoD per sub-lane,
  every today-claim verified 2026-12-15) and §11 records the ten one-by-one rulings
  (A,A,B,A,A,A,A,A,A,A). O2 still opens only after its attach/control hearing; O1 opens
  right after D.
- The doc-revision pre-work is DONE, gate-green and COMMITTED (`fbeb963` / `ced7c7f` /
  `b141468`); the O sub-plan, its ten rulings and the D122 ledger entry are committed too
  (`37014e2` / `ac31f89` / `b4613ac`). The working tree is clean.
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
- "Ten adjudications" names TWO different walks: the D121 review (HEARING §3) = eight core
  rulings + follow-ups 9/10, and the O sub-plan review (§11, A,A,B,...). Name the round
  whenever the phrase is used. D121/architecture prose says "eight rulings" for the core -
  both are correct.
- Re-review (2026-12-15, four roles, HEARING §9; all four approve-with-corrections) found
  the write-back had left §6 and the header/§9 stale; §6 is now a pointer to §10 and the
  header is v5. Four design questions were walked (A,A,A,A; §11 second pass): O7's driver,
  O1's argv grammar + executor, the restart window parameter, the H-call creditor split.
- Format lesson PIT-53: adjudication presentations must be plain language.
## 10. O sub-plan (O1-O8: landing, gate, DoD) - written 2026-12-15, adjudicated 2026-12-15

This section REPLACES §4's PROVISIONAL O DoD line by line. Every "today" claim below was
verified against the tree on 2026-12-15; where the earlier prose named a mechanism the code
does not have, the correction is stated in place (PIT-45: a plan whose mechanism is fiction
is a defect, not a draft). A four-role review panel audited the first draft (HEARING §8);
ten adjudications were walked one by one and drawn **A,A,B,A,A,A,A,A,A,A** (§11). A second
four-role review of the whole plan (HEARING §9) closed with four more rulings (A,A,A,A; §11
"second pass") - all folded below. O still does not open on this section alone - it needs
the maintainer go order, and O2 needs its hearing first.

### O0. Verified starting truth (do not re-derive)

- **CLI today**: `modukit` has exactly three subcommands - `new`, `doctor`, `version`
  (`crates/modukit-cli/src/main.rs:35-50`). There is NO `status`, NO `watch`, NO `graph`.
  D44/D32 describe them as future faces; they are not present under any other name.
- **The only host-side ops surface today** is `modukit-host --ops=<lb|query:<filter>|dm>`
  (`crates/modukit-runtime/src/host.rs:64-99,149-152`, `run_ops` `:200-245`): it boots a
  FRESH kernel, runs ONE read-only command, prints, graceful-stops, exits. Three
  commands, read-only, no attach. Four unit tests pin it (`:261-292`). The other read-only
  face is `modukit-debug-reader` (`debug_reader.rs:4-6`), which boots a TestHost and
  states in its own header it does not attach either.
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
- **Executors are single-kind**: `Supervisor` pairs `ProcessExecutor` (exe only,
  `executor_proc.rs:210-215`); `Kernel::new` is dl only (`executor.rs:327-332`); no
  composite dispatcher exists; `with_executor` takes one box (`kernel.rs:181`).
- **Declarations are not exposed by the kernel**: `BundleView` is `{id,state,placement,
  version}` (`introspect.rs:60-66`); `dm_report` returns required `requires` rows only
  (`kernel.rs:731-758`); NO public accessor for `provides` exists. `Manifest::
  from_toml_str` is public (`manifest.rs:142`) and `modukit-cli` already depends on core.
- **No export gate exists in code** (0 hits for export_gate/export-gated/export_allowed);
  D16's "default nothing" allowlist has no machinery today.

### O1. Read-only monitors (`modukit status`, `modukit graph`) - adjudications 4, 5; re-review 2

- **Owner (adj 4-A)**: both commands live in `modukit-cli` as `modukit status` and
  `modukit graph` (the names D44/D32 already give them). `modukit-cli` depends on
  `modukit-core`; `Supervisor` is re-exported at the public path
  `modukit_core::executor::Supervisor` (`executor.rs:27`; the module `proc_supervisor`
  itself is private, `lib.rs:59`). The ~60-line boot/one-shot flow is copied from `host.rs`
  with a "same source as host.rs" comment. `modukit-runtime` has no `[lib]` and `run_ops`
  is a bin-private fn (`host.rs:200`) - the CLI does not call it.
- **Invocation grammar (re-review 2-A)**: `modukit status <manifest.toml>` (ONE positional
  manifest path); `modukit graph [--view declared|observed|diff] <manifest.toml>...` (one
  or more positional paths; default view `diff`). `declared` reads the files without
  booting (D32 "drawable without running"); `observed`/`diff` boot a `Supervisor` (exe
  only) over the given manifests. dl bundles are NOT served by O1 (executor is exe only; a
  dl branch can be added later). Fixtures: py/js script bundles (the `modukit new py/js`
  scaffold path, `demo-cli.sh:145-165`); scaffolded manifests carry no requires/provides
  (`scaffold.rs`), so the graph fixture writes its own manifests with requires/provides.
- **Landing**: `status` = one-screen snapshot over the shipped trio/ledger/counters
  (state, services, topics with drop counters - NOT "jobs": the trio carries no jobs).
  `graph --view declared|observed|diff`: declared = the manifest files read through the
  public `Manifest::from_toml_str` (adj 5-A); observed = the edge ledger/registry; `diff`
  default. For a meaningful diff the CLI installs the given manifests itself (kernel
  `install` takes one manifest at a time; `tests/two_bundle.rs` proves the multi-install),
  so **O1 does NOT wait on O3**.
- **Shape constraint**: zero kernel growth, zero new ABI verb, zero new privilege, no new
  public item in any kernel crate. If a command needs what the trio cannot serve, that is a
  wrong command, not a missing back door (D17 constitution, verbatim).
- **Gate**: two new demo legs in `check.sh` (`demo-ops-status`, `demo-ops-graph`) that run
  the CLI against a fixture (status: a known service id printed; graph: two fixture
  manifests with a known declared-vs-observed diff). Red-first: each leg observed FAILING
  before the subcommand exists. `examples/rs/ops_demo.rs` stays the `--ops` face (not
  duplicated).
- **DoD**: both commands work on the fixture; both legs stand in `--list` and CONSTRAINTS;
  no kernel crate gains a public item; `check-capability-ledger.sh` unchanged (no new
  verbs).

### O2. Attach + control panel - CLOSED 2026-12-15 by attach ruling B (merged into O1)

**Ruling B (2026-12-15, `HEARING.md` §10):** "attach" is read LOOSELY - boot-and-read,
which is what O1 already delivers (`modukit status` / `modukit graph`). O2 collapses into
O1: no hearing is held, no admin channel is built, no control panel code is owed. Live
control of an already-running host stays a future creditor-triggered lane that must open
with its own hearing under D17/D44/D92. The original conditional text below is kept as
the historical record.

- **Why it cannot be folded into O1**: "attach" in the strict reading is live control of an
  ALREADY-RUNNING process. Nothing in the repo supports it: `host.rs` hosts one manifest
  and exposes no listener; `debug_reader.rs:4-6` states in its own header "does not attach
  to a running host"; `--ops` boots a fresh kernel. Reaching an in-process service from an
  out-of-process tool needs a NEW host-side admin surface.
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
- **DoD (CONDITIONAL, adj 9-A)**: a hearing recorded as a D-entry naming (a) the attach
  transport (the only three shapes D17/D44 would entertain: a Unix socket under a
  host-owned path, an inherited fd, or a ledger-published one-shot escalation - NOT a TCP
  port, NOT a new wire kind), (b) the identity/authorization gate, (c) the audit obligation,
  (d) which D44 verbs go through it. IF attach is approved: gates landed, an operator can
  attach to a running host and press a ctl button, a demo leg proves attach + one control
  action + its audit event, and every denied action lands as a ring event. IF the hearing
  refuses: O2 closes with that D-entry as its record - no implementation is owed.
- **Stop rule**: if the hearing is not held, O2 does not exist. O3-O8 do not depend on it.

### O3. Boot DAG (multi-bundle host) - adjudication 6 (A)

- **Landing**: `modukit-host` accepts a directory of manifests (the only existing shape; a
  new host-level deploy-list grammar is not invented - D87 freezes the manifest grammar)
  instead of exactly one manifest; boot order from `start_level` plus the dependency graph;
  reverse order on shutdown. The kernel already advances multi-bundle dependencies
  (`tests/two_bundle.rs`) - the host loop is the work.
- **Same-kind demo (adj 6-A)**: three exe script bundles (the py/js runners already work
  under `Supervisor`); NO composite executor is built (mixing dl+exe has no creditor).
  Fixture plumbing is named: `pack-rs-bundles.sh` passes only `--id --version` (no
  `start_level`), and `test-bundles/rs/*` carry no `modukit.toml` on disk - the fixture
  writes three manifests with explicit `start_level`s beside three script bundles.
- **Gate**: a demo leg `demo-host-deploy` booting the three fixture bundles across two start
  levels, asserting the observed start order, the reverse stop order, and that a bundle
  whose provider failed parks rather than starts. Red-first.
- **DoD**: the three assertions above stand as one leg; the single-manifest path stays
  working (both shapes tested); `--ops` still functions over a multi-bundle host.

### O4. Ledger / counters / resources - adjudication 1 (A)

- **Landing (adj 1-A)**: ONLY what the shipped ledgers can already express, surfaced - the
  counter getters and edge-ledger fields listed in O0. **CALL edges are OUT of O4**: no CALL
  edge family exists (`EdgeKind` = Registered/Unregistered/Transition/ModuleLoaded,
  `edge_ledger.rs:27-37`), and adding one is a new event family + a tail-add to the frozen
  `modukit_event_kind` enum (`contracts/modukit_embed.h:102-110`) + a codec arm
  (`embed_codec.rs:130-137`) + golden regen - an order of magnitude bigger than "surface
  fields", and the event enum is unchecked by `check-embed-parity.sh` today (the script
  checks the host tables only; `:128-131` is the HostAbiV4 block with the hand-written C++
  context note).
- **CALL edges move to H-call-edge (§7)** under a named creditor (the first real "who
  calls whom" consumer; the schema is known then). Note for that day: MSG_CALL is host ->
  child only
  (`proc_wire.rs:44-45`, sole sender `proc_proxy.rs:92`), the exe runner builds no v4
  table (`modukit-runtime/src/main.rs` 0 hits), so the attributable path is the dl v4
  context `RuntimeContext.bundle` (`host_v4.rs:57`) - NOT "exe-origin-first".
- **Correction carried**: do not invent `CountersTick`/`ResourceTick` types; extend
  `CountersView`/`EdgeRecord` if a field is genuinely missing.
- **Gate**: a unit test pinning the surfaced getters/fields against a churned fixture.
  Red-first against a missing field.
- **DoD**: `status` / `graph` show the surfaced counters and edge fields honestly; nothing
  is fabricated as attribution.

### O5. Recorder (D16) - adjudications 2, 3

**O5a - self-describing header prerequisites (adj 3-B)** - lands BEFORE the recorder with
its own gate. The three-part header D16 names has no source on a real host today:

- fdset: `Kernel::set_contract_ledger` (`kernel.rs:222`) has NO production caller
  (`host.rs` never calls it; only `tests/contract_ledger_fdset.rs:51` and
  `examples/rs/stage1_demo.rs:157` do) and `introspect.rs:281-289` says "Empty until the
  seam is fed" - the host boot must feed it. Name the file: the seam test pins
  `contracts/org.modukit.runtime.proto.fdset` (`contract_ledger_fdset.rs:32`). Gate: a
  booted real host's `LedgerDump::contract_ledger()` is non-empty and byte-equal to it.
- manifest snapshot: `Manifest` derives no `Serialize` (`manifest.rs:96-115`); the host
  reads the TOML text at boot (`host.rs:104-112`) and drops it - keep the raw text at boot
  and expose it on the ledger dump (or add serialization). Gate: the recorded header
  carries the exact manifest, byte-compared to the file.
- host/ABI stamps: D36 gives the default host id (machine hostname); `host_id` has 0 code
  hits - O5a names where it is read from, plus the ABI version.
- clock domain in force (`real|sim|step`, `modules/09:55`): O6 relies on it being in the
  header - O5a stores it too (today it is not recorded anywhere).

O5a DoD: a real host boot exposes all four header parts (fdset, manifest, host/ABI stamps,
clock domain) non-empty and correct.

**O5b - recorder proper (adj 2-A)** - after O5a:

- **Dependency (adj 2-A)**: mcap is the container D16 names and modules/09 puts first; it
  is NOT in the workspace and D78 said "no mcap dependency enters" until its re-activation
  trigger fires (real cross-process traffic + tooling demanding records - both true today).
  Land the paperwork FIRST: a D-entry firing that trigger (minted 2026-12-15 as **D122**),
  the `APPROVED_CRATES_IO` baseline amendment
  (`crates/modukit-transport/tests/vendor_lock.rs:29-49`; the "slipped" assertion is at
  `:186-190` and reds the workspace test on any new crates.io package), a `deny.toml`
  license line, and an exact pin (D25). The own-TL
  fallback container stays the fallback triggered by a failed adoption health check
  (`modules/09:64-72`) - never the first choice.
- **Landing**: a bus subscriber producing mcap with the O5a header, records as delivered
  (never re-encoded, tail-skippable), LOSSY gaps as a separate stats stream. **No export
  gate exists** (O0): the recorder takes an explicit topic allowlist (default none - D16's
  "default nothing"); mirroring the D61 bridge export gates arrives with B.
- **Gate**: `demo-ops-record` records a fixture session and asserts the O5a header parts,
  the record count and the gap stats, and validates the file HEADLESSLY by parsing it back
  with the mcap crate's own reader (the DoD reader - no separate CLI tool is assumed) so
  the gate can fail. The Foxglove Studio open is MANUAL evidence recorded in this round's
  ledger (HEARING §8), never a gate.
- **DoD**: the file validates headlessly and round-trips through the mcap crate's own
  reader; Foxglove open recorded as manual evidence, or the fallback container adopted
  with a reason.

### O6. Replay - adjudication 8 (A)

- **Landing (adj 8-A)**: virtual publisher re-entering identical envelopes. TWO separate
  axes, not one: **pacing** is a replay-layer knob (`realtime` wall pacing | `burst`
  bus-max, feeds the contract suite | `step` one message at a time); the **kernel clock
  domain** is the shippable three (`Real|Sim|Step`, `clock.rs:53-61`) and the file header
  records which was in force (the header field is O5a's, see O5a). No `burst` clock
  variant is added to the kernel.
- **Sizing note**: D16 and the plan-review panel both say this is at least as big as O5.
  Two gates so neither half can fake the other: (a) burst feeds the contract suite as
  fixtures; (b) realtime/step pacing under the dial.
- **Gate / DoD (measurable, adj 8-A)**: `demo-ops-replay` - record a step-clock session,
  replay burst, assert (1) envelope bytes identical, (2) `capture_ts` preserved, (3) seq
  fields rewritten to the replay clock, (4) consumer-observed ordering preserved.
  Wall-clock timing is EXPLICITLY NOT preserved (D16's "content deterministic, timing
  explicitly NOT"). "Indistinguishable from live" is struck as a criterion - it was
  literally false (capture_ts survives, wall time does not).

### O7. D8 update verb - adjudication 7 (A); re-review 1 (A)

- **Landing (adj 7-A)**: the legal stop-based path the state table actually has: stop ->
  RESOLVED -> install the new artifact (allowed over RESOLVED, `kernel.rs:326-331`) ->
  resolve -> start -> ACTIVE. `dl` stages and activates on next boot as D8 says; `exe`
  rides the same stop -> RESOLVED -> install -> resolve -> start steps. No
  `Stopping -> Starting` edge is added (none exists, `lifecycle.rs:62-78`).
- **Doc fix owed**: `modules/03-lifecycle-state-machine.md:189` claims the exe swap uses
  "existing §2 edges" via `ACTIVE -> STOPPING -> ... -> STARTING`; there is NO
  `Stopping -> Starting` edge - the sentence is false against its own table. Correct it in
  the same landing.
- **Entry point (re-review 1-A)**: none exists today (`modukit-bundle` has
  pack/install/uninstall/verify; no update). `modukit-bundle` is an OFFLINE tool over the
  install tree and cannot touch a running host. Split: (a) `modukit-bundle update <dir>`
  stages the new artifact for the NEXT host boot (the dl path); (b) the in-kernel sequence
  stop -> RESOLVED -> install -> resolve -> start is exercised by an IN-PROCESS fixture
  (a Rust test/harness over `Supervisor`/`Kernel`), which is the gate. The online trigger
  for a running host waits on O2's admin channel (its hearing decides it); O7 does not
  create a second control channel (D44).
- **Gate**: an in-process fixture asserting, per update, exactly one
  Unregistered->Registered pair AND that the loaded version actually changed (a gate
  asserting only the pair would pass on a plain restart); the CLI staging path covered by
  a test too.
- **DoD**: pair + version-change assertions stand for dl and exe; no new lifecycle state
  and no new edge exists.

### O8. MED fixes (fixture recipes, now scheduled) - adjudication 10 (A); re-review 3 (A)

Each MED becomes one failing test first, then the fix.

- **M8** DM lossy channel: 65+ undrained events, assert the missed-DM transition; then the
  `lookup` (first-in-id) vs `acquire` (top-ranked) selection mismatch as a second test.
- **M2** start/stop timeouts: script runner sleeping past a short manifest timeout.
- **M9** wall pump order: wrapper hook + barrier. NOTE (panel R1): `set_publish_hook`
  REPLACES the slot (`bus.rs:174,288-292`) and the live supervisor installs its own hook
  (`kernel.rs:206-210`), so the wrapper recipe works only on a bare `Bus` unit test - name
  that limit or assert on the bare bus only. Plus the `Outbox.push`
  STOP-survives-a-full-queue assertion.
- **M12**: only if a code change is defined; otherwise D6's documentation closes it.
- **Bus QoS overwritten per publish** (`bus.rs:208`): cheap, folds here.
- **Scheduled now (adj 10-A)**: restart budget becomes a time-window reset (attempts older
  than the window stop counting; attempts never reset today,
  `proc_supervisor.rs:313,322`). The window is an optional `[restart] window = "..."`
  field in the manifest grammar (re-review 3-A; a D83 tail-add needing a ledger record
  when landed; `RawRestart` `manifest.rs:258-290`; default value named there). Also fix
  the self-contradicting `modules/03:57` row ("any" from-column vs "from
  RESOLVED/FAILED/INSTALLED direct" - the code allows any -> UNINSTALLED,
  `lifecycle.rs:62-64`, `kernel.rs:688-696`).
- **Still deferred (only this one)**: ABBA lock order (unreproduced - pin the lock pair or
  drop it, constraints.md #5).
- **DoD**: each scheduled fix has a test that was RED before it; the one deferred item
  carries its non-reproduction note.

### O sequencing

O1 -> O3 -> O4 -> O5a -> O5b -> O6 -> O7 -> O8. O5 before O6 is the only hard order
inside O (replay consumes the recorder's file). O1 no longer waits on O3 (adj 5-A). O4
is small now (adj 1-A). **Attach reading ruled B (2026-12-15)**: the loose reading wins -
boot-and-read is O1's delivery; O2 collapses into O1, no hearing is held, and live
control of a running host waits for a real creditor and its own hearing under D17/D44/D92.

## 11. O sub-plan adjudications (2026-12-15, user-adjudicated one by one)

Panel review: `HEARING.md` §8 (four isolated roles: R1 correctness BLOCK, R2 evidence
approve-with-corrections, R3 ABI approve-with-corrections, R4 ops approve-with-corrections;
all 14 findings re-verified against the tree by the lead).

| # | Topic | Ruling | Consequence |
|---|---|---|---|
| 1 | O4 CALL edges | **A** | O4 surfaces only existing getters/fields; CALL edge family moves to H under a named creditor |
| 2 | O5 mcap dependency | **A** | paperwork first: D122 fires D78's trigger; vendor baseline amendment, deny license line, exact pin |
| 3 | O5 header | **B** | split O5a (host feeds fdset, manifest snapshot, host stamp) before O5b recorder |
| 4 | O1 command owner | **A** | commands live in modukit-cli; boot flow copied from host.rs with a same-source comment |
| 5 | O1 declared view source | **A** | CLI reads manifest files with Manifest::from_toml_str; no kernel item; no O3 wait |
| 6 | O3 mixed placement | **A** | demo is three exe script bundles; no composite executor |
| 7 | O7 update path | **A** | legal stop -> RESOLVED -> install -> resolve -> start; fix modules/03:189; gate asserts version changed |
| 8 | O6 clocks & DoD | **A** | replay pacing separate from kernel clock domain; measurable DoD; "indistinguishable" struck |
| 9 | O2 positioning | **A** | DoD conditional on the hearing; §4 clause made conditional |
| 10 | O8 deferred items | **A** | restart budget time-window reset + modules/03:57 wording fix scheduled; ABBA stays deferred |

### Second pass - re-review adjudications (2026-12-15, A,A,A,A)

Review: `HEARING.md` §9 (second four-role review; all four verdicts
approve-with-corrections). Four design questions were walked one by one:

| # | Topic | Ruling | Consequence |
|---|---|---|---|
| 1 | O7 driver | **A** | in-process fixture drives stop -> install -> start; `modukit-bundle update` stages only; online trigger waits on O2 |
| 2 | O1 grammar + executor | **A** | `modukit status <manifest>`, `modukit graph [--view V] <manifest>...`; Supervisor (exe) only |
| 3 | restart window parameter | **A** | optional `[restart] window` manifest field (D83 tail-add, ledger record when landed) |
| 4 | H-call creditor split | **A** | H-call keeps the exe cross-wall by-id call (+ gate bookkeeping); new H-call-edge carries the CALL edge family (dl v4 context) |

No item was skipped or deferred by the maintainer. The one open call (attach strict vs
loose) was ruled by the maintainer on 2026-12-15:

### Third pass - attach reading (2026-12-15, ruling B)

| # | Topic | Ruling | Consequence |
|---|---|---|---|
| 1 | attach strict vs loose | **B** | loose reading: boot-and-read = O1; O2 collapses into O1, no hearing, no admin channel; live control deferred to a future creditor + hearing (D17/D44/D92) |

## 12. Change log

- 2026-12-15 v6: attach-reading ruling B recorded (`HEARING.md` §10): loose reading wins
  (boot-and-read = O1); O2 collapses into O1 and closes with no hearing; live control of a
  running host deferred to a future creditor. Header updated to IN EXECUTION (D lane and
  O1 landed, next O3); §2/§3/§4/§10/§11 updated.
- 2026-12-15 v5: second four-role review (HEARING §9) folded + four rulings (A,A,A,A;
  §11 second pass): O7 driven by an in-process fixture (CLI stages only; online trigger
  waits on O2), O1 argv grammar fixed (positional manifest paths, Supervisor exe only),
  restart window is an optional `[restart] window` manifest field, H-call split
  (H-call-edge for the CALL edge family + gate bookkeeping on H-call). Text fixes: §6
  replaced by a pointer to §10 (pre-adjudication prose retracted), header v5 + both
  ten-ruling walks named, §1 D2/D4 labels and provenance corrected, §9 UNCOMMITTED fixed,
  §2/§8 export-gate dependency corrected, O5a names fdset + clock-domain field + stamp
  source, vendor_lock path/lines, Supervisor public path, hypothetical-gate wording.
- 2026-12-15 v4: four-role review of §10 (HEARING §8) and ten one-by-one adjudications
  written back (A,A,B,A,A,A,A,A,A,A; §11): O4 shrinks (CALL edges to H), O5 splits
  O5a header prerequisites before O5b with the mcap paperwork first, O1 lives in
  modukit-cli and reads manifests itself (no O3 wait), O3 is exe-only, O7 uses the legal
  stop -> install -> start path (doc fix owed on modules/03:189), O6 splits pacing from
  clock domain and gets measurable DoD, O2's DoD is conditional, O8 absorbs the restart
  window and the modules/03:57 fix; stale PROVISIONAL line, O1 title, "jobs", export-gate
  note, M9 hook limit corrected.
- 2026-12-15 v3: §10 O sub-plan added (O1-O8 with per-sub-lane landing, gate, DoD, each
  today-claim verified against the tree); two plan-era mechanisms corrected in place
  (`CountersTick`/`ResourceTick` do not exist; `start_level` is parsed and consumed
  nowhere); `watch` explicitly bell-gated out of O1; O2's hearing inputs enumerated.
- 2026-12-15 v2: plan-review panel (four roles) folded - see `HEARING.md` §7 and §9.
- 2026-12-14 v1: plan created from D120/D121.
