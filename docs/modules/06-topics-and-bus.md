# 06 — Topics and the Object Table

<!-- module-status: implemented - v2/clock doors and the parent pump landed (D96/D99/D108/D110); section 7 is the pre-v2 historical snapshot -->

D10. Cross-bundle communication is one object table with four kinds of handles.

## 1. One table, four handle kinds

| Kind | Meaning | Where defined |
|---|---|---|
| service | named typed object answering calls | 02 |
| job | in-flight work with token + completion event | 02 §4 |
| **topic** | named typed multi-party data stream | this document |
| descriptor | capability to a buffer (fd / shm slot) | 07 |

What crosses any boundary is only ever: schema-shaped data, a numeric handle naming an object
on some side's table, or an OS descriptor. Never a pointer, never a language future (D6).
The registry and the bus share the same late-join discipline: snapshot then delta events
(invariant 5 shape).

## 2. Topic semantics

**Boundary and naming discipline (D36)**: four combinations, all name discipline, zero new machinery. (1) Same-host groups: topics under a component prefix (`safety/*`, `cockpit/*`) with subscribe-discipline; hard group permissions stay behind the multi-vendor trigger (same philosophy as D34 rate limits). (2) Global broadcast: topics designed fleet-wide carry unqualified names (`fleet.telemetry`) - publishing from any machine reaches all via the carrier; wanting global is the author's explicit decision, expressed in the name. (3) Same-app clusters: application-prefix namespaces (`app-a/*`) interconnect, others do not subscribe - pure convention. (4) Runtime renaming stays rejected (see 02 §1, D36). Deliberate violation of naming discipline is not a naming problem - it is malice, handled by capability gates and trust tiers (D26/D2).

System traffic - including the future config-change events for `config_live` keys (D29) -
rides `org.modukit.*` reserved names (D26 namespace discipline).

- Named by canonical reverse-DNS id (D9); payloads typed by the same single-source schemas
  (04 §1) — one definition, no per-plane dialect. Topics are declared by the
  `(modukit.topic)` option stamp in the authored `.proto` (D13); the manifest only wires
  them (who/where/policy).
- Per-topic QoS declared at publish: `latest-value` (default — the cockpit signal model:
  speed/gear/touch have a current value, history is a burden), `keep-all`, `lossy(n)`,
  `bounded(backpressure)`.
- Three commandments: topics carry **no request/response** (that is a service — topics have
  no return channel by construction); **no ordering** across publishers unless declared;
  a slow subscriber **never** pushes through the publisher (drop policy is per-subscription,
  visible in the manifest).
- Late join on `latest-value` topics receives the current value immediately.
- Payload formats per the D12 lanes: signals ride the proto envelope; batch/series topics
  declare Arrow cargo (04 §2 sidecar rule); media planes use raw descriptors (07 §2).

## 3. Tags: a topic discipline, not a mechanism (D42/D43)

Industrial point/tag workflows ride the bus unchanged:

- **Envelope by convention**: `modukit-api` (D52) ships a `TagEnvelope<T>` template -
  {value, quality good|uncertain|bad, capture timestamp} - with generated TS/Lua/Python
  counterparts. Using it is voluntary (the bus never inspects payloads - D13's door is
  for interfaces, not policing), but enveloped topics render uniformly in panels, trends
  and replay for free.
- **Run values write by publishing**: a downlink (setpoint 101.3) is an ordinary publish
  on the tag topic, gated by D26 capability + D37 RBAC. Run values and configuration
  (D29) are two lanes that never merge: transient shout vs durable intent - restarts
  keep config, forget run values.
- **Deadbands are the publisher's discipline** - the bus stays dumb and fast (no
  kernel-side change filtering).
- **Tag breakpoints belong to debuggers** (D17: DAP for native, runner hooks for
  scripts); the bus never grows a stop-the-world hook. "If value then act" is a
  watchdog bundle (ordinary subscriber), not a rule engine (config-mounts-code lesson,
  D38).
- **Observation** (D43): the tag table and trend curves are named bays of the D39 web
  blueprint (live half via EventStream, history half via the tool below). Historical
  lookup is a TOOL, not a resident store: `modukit history get <tag> --from --to` reads
  the mcap containers (D16), emits CSV/JSON for panels and scripts alike - CLI wagon
  (D23); the host stays warehouse-free (D17). Single-tag first-step trace (who
  produces/consumes this name) is an ordinary introspect query over the handle table;
  full causal chains are trigger-gated.

## 4. The bus is the instrumentation point

The recorder (module 09, D16) and the debugger (D-queue 13 — expected to merge into 09) are ordinary bus subscribers with an
`export`-gated capability — no side channels. Recorder frames store descriptors as slot
tokens, so a recording replays under the same contract suite (04 §4) as a fixture stream.

## 5. Placement over time

Year 1: in-process bus only (broadcast channels + latest-value, hundreds-of-lines scale) —
services and topics are both local objects already. Stage 2: topics cross the wire through
the transport seam (07) like everything else. Stage 4: cross-machine topic federation is a
carrier/bridge concern, not a kernel concept.

## 6. Deliberately not

Publisher-side rate LIMITS are not built in year 1 (D34): D21 counters make floods visible
(the drops/queue-high-water commandments), and year-1 handling is observation + manual
intervention. An enforcement policy (per-publisher caps, backpressure) is trigger-gated on
the first real topic-storm incident.

Also deliberately not: DDS worldviews; per-publisher sequencing guarantees; persistent/durable queues; topics for
RPC; QoS vocabulary borrowed from any vendor (the kernel owns the list, bridges translate).

**Determinism cross-ref (D120, 2026-12-14)**: ruling C clarifies the bus carries logical
replay determinism (clock HAVE, recorder drawn) + bounded outbox (HAVE), soft-RT;
zero-copy-on-bus is DRAWN (bus byte-copies today; iceoryx2 vendor-shm in the transport crate,
not on the bus production path).
The "deliberately not" list above stands — hard-RT sequencing/deadline guarantees belong to a
system-layer real-time plane outside the bus, not to the bus QoS vocabulary. Cross-node
observability is sink topology (modules/07 §5), not a bus feature.

## 7. As built (2026-10-19, S2 shipped)

> SUPERSEDED (2026-11-03): this 2026-10-19 snapshot predates the v2 bus/clock
> doors and the D108/D110 parent-to-child pump. Read it as history; the current
> wall behavior is §8, with D96/D99/D108/D110 as the decision provenance.

The bus remains the kernel-side face: in-process publish/subscribe and latest-value live
in `bus.rs`, and a bundle still receives no bus handle — §5's "Stage 2: topics cross the
wire" row is honestly UNBUILT, not quietly bridged. The cross-process clause (D81) was
resolved at the freeze hearing as an admitted direction, not a frozen door: bundle-facing
bus/clock verbs (publish, subscribe, schedule-timer) are the first residents of a future
ABI v2, signatures explicitly NOT drawn — drawing day is its own hearing (D82); v1
(register_service, byte-identical) stays STABLE (D87). The lineage continues outward: the
v1-STABLE fact fired the media-base wiring trigger (D73), recorded as D89-K7 — the
factual note to the external consumer's maintainer is pending, the wiring-hearing
proposal stays armed. §3, §4 and §6 are untouched by any of this: the bus is still the
instrumentation point, and the deliberately-not list stands.

## 8. As built 2026-11-02: parent-to-child push (D108)

The parent bus now drains every ordinary publish through one post-fan-out hook. The
supervisor installs `ParentFanout::pump_topic` at the boot seam, so a host-origin,
child-origin, or timer-topic publish follows the same subscription law: every
interested child's proxy queue is drained, then the current value is delivered as a
belt when the queue was empty. Deferred QoS still builds no queue and no DELIVER.

Wall writes are bounded, not blocking forever. Each child keeps a whole-frame outbox;
one flush attempts at most `WALL_WRITE_TIMEOUT`; a `WouldBlock`/timeout parks the
remaining bytes and counts a STALL. An over-cap outbox sheds whole frames and counts a
SHED; a dead socket deregisters the child and counts a LOSS. There is no timer thread:
a stalled child resumes on the next publish to that child. The old bell-only pump and
`HELLO_CAP_TIMER_V2` delivery gate are deleted; timer capability keeps only its DIAL
eligibility.

Registered children route STOP and DIAL control writes through the same single writer
(`ParentFanout::send`); pre-registration callers keep the direct write. A registered
child's wall registration stays live while it runs and is retired at stop, so
post-start host publishes can reach it. `MODUKIT_HOST_PUSH_OFF=1` suppresses only
host-origin publishes; child-origin traffic still crosses.

Verification is behavioral, not unit-only: legs twelve and thirteen print
`HOST PUSH PASS` for a driver-side publish, and the lever run prints
`HOST PUSH LEVER PASS` — host-origin red, child-origin green, no `LIFECYCLE PASS`.
