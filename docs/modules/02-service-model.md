# 02 — Service Model: C+ (static binding, dynamic events)

<!-- module-status: implemented - registry, S1 filter/find and S2 events/tracker/ranges landed; the factory refusal stands (D4) -->
D4. Type-safe discovery and dependency injection (whitepaper §4.1), operationalized as:
**dependencies declared in the manifest, validated at resolve; a dynamic event stream for
presence; a frozen object model so OSGi-grade vocabulary can arrive later without touching
call sites.**

## 1. Registration and lookup

**Host identity and name resolution (D36)**: bundles keep their contract names (D9, written in `.proto`) - the host_id is a door plate, not part of the contract. Cross-host addressing composes `host_id/name`; resolution: unqualified = this host first (never looks outward if found locally); cross-host access is always explicit (qualified name) or explicitly wildcarded. Same-app multi-path replicas = two hosts installing the same bundle under different host_ids - names never collide. Runtime renaming (ROS-style remapping) is REJECTED: names are contract + deployment fact, nothing else (D13 single door).

**Gate/audit split (D35)**: checks stay at their own gates (install = bundle integrity, D28; resource window = path + capability, D30; executor = trust tier, D2; direct calls = no extra hop, this section). Every gate's allow/deny decision lands as an ordinary event on the observation ring (10 §5) - audits are pure walks over that ring (D17). Cross-tier calls are unrestricted in direction; a callback INTO a lower trust tier passes that tier's capability gate (D26).



```text
Registry::register::<S>(Arc<S>, props) -> RegistrationId
Registry::acquire::<S>() -> Option<ServiceRef<S>>
Registry::acquire_by_service_id::<S>(&ServiceId) -> Option<ServiceRef<S>>
Registry::release(&ServiceRef<S>)Registry::subscribe(Filter) -> Receiver<ServiceEvent>
Registry::snapshot(Filter) -> Vec<RegisteredService>
```

- **Handles, never raw instances** (invariant 1). `ServiceRef` derefs to the instance locally;
  across a process boundary the same handle routes a proxy. Consumers write against `acquire`;
  a consumer that names its target writes against `acquire_by_service_id` (D113), which picks
  among the type-`S` entries carrying that id with the same tie-break.
- `RegistrationId`: monotonic `i64` (invariant 2). Identity for events and properties.
- Properties: flat `BTreeMap<String, Value>` with **case-insensitive keys** (invariant 3) —
  the string-keyed future host of LDAP vocabulary. A C/C++ bundle sets them through the v4
  runtime context (D115 ruling 2): one tab-separated `key=value` text, numeric values ride
  as integers, so comparison filters and the reserved `ranking` key work on registrations
  that never touch Rust.
- `ranking: i64` reserved, tie-break only in year 1 (invariant 4).
- Events (invariant 5): `Registered{id, props}` / `Unregistered{id, props-at-last-known}` /
  `Modified{id, props}`. A new subscriber first receives `snapshot()`, then events — late-join
  is defined, not accidental.
- Acquire/release pairs are mandatory at call sites even though the year-1 local transport
  keeps refcounts internally (invariant 6) — per-bundle leases later require no consumer edits.

**Canonical service identity (D9)**: the true key is a reverse-DNS string (`com.<vendor>.
<area>.<Service>` — the CLAP id grammar, `docs/reference/clap-plugin-abi.md:58`), carried in <!-- vocab:plugin:allow external term or file name -->
the registration `properties` map under `service.id`; versions never embed in the name
(invariant 3 carries them). Rust code never hand-writes the string: `#[modukit_service("...")]`
(v0: a plain `const SERVICE_ID`) derives typed lookups from it; manifest short names resolve
through **bundle-scoped aliases** (05 §3) that never cross the wire or the ABI. The
cross-check (05 §6) compares canonical strings only — the alias layer is sugar by construction.

Every call through a generated client stub also records one observation into the live
edge ledger `(caller, service, method) -> {count, last-use, latency sums, max,
slow-count}` (D18/D21, modules/10 §6-6.1).

## 2. Dependency model

Manifest-declared (05 §3), resolved at `RESOLVING`:

| Field | Values | Meaning |
|---|---|---|
| `service` | type name | what is required |
| `required` | `true` / `false` | a missing required dependency parks the consumer per `policy` (deterministic, before any bundle code); optional may appear/disappear anytime |
| `policy` | `wait` (default) / `failfast` | consumer behavior while a required dependency is absent |
| `on_down` | `restart-self` / `block` / `fail-self` | behavior after a *previously present* optional/required service vanishes |

`wait` parks the consumer on the `Resolved` tier (resolved-but-not-started); the presence
edge advances it - inside the caller's stack, never on a kernel thread (K1, kernel-gaps-plan).
`--ops=dm` shows `present: false` while it waits. `failfast` is a labelled LOCAL extension
(no donor has one; celix defaults to SUSPEND = wait): the absent dependency is a deterministic
resolve failure and the bundle parks `FAILED`. The former `fallback` word is deleted - it never
named a target. Degradation on an absent optional service is a consumer-side pattern written
atop the honest `SERVICE_UNAVAILABLE` error (D62): never blocks, never fabricates; absence
lands in the D21 counters so degradation is observable and alarmable.

**No polling path exists in the API.** A consumer either holds a `ServiceRef` or subscribes;
repeated `acquire()` loops are a review smell.

## 3. Why C+ and not the two edges

- **Not static-only**: the placement model (01) plus restart policy (03) make service churn a
  normal event — an all-static model would force process-level reboots for one service blip.
- **Not full OSGi dynamic**: property filters, `ServiceTracker`, factories and per-bundle
  leases have **no production precedent across a process wall** — CppMicroServices, the
  canonical C++ OSGi, declares "no remote/distributed story" outright
  (`docs/reference/cppmicroservices.md:80`), and its own consumer surface weighs
  ~1160 header lines (`cppmicroservices.md:38`) that every bundle author would pay.
  CTK carries "15 years of edge-case hardening" including tracker races
  (`docs/reference/ctk.md:79`). The invariants above exist so adopting those features later is
  purely additive, once a real cross-process need — not taste — demands it.

## 4. Long tasks: the job pattern (D6)

Boundary calls are synchronous by contract (04 §2). Long-running work is modeled explicitly:

```text
trait RenderService { fn submit(&self, req: Frame) -> Result<JobToken>; }
// completion: a JobToken result arrives on the registry event stream as
// { token, progress | done(result) | failed(error) }
```

- `JobToken` is a correlation id, not a future — it survives serialization, placement
  switching, and later per-language runners unchanged.
- Waiting on a job uses the same consumer-policy vocabulary as §2 (`wait | failfast`);
  cancellation, where honored, is a message (`cancel(token)`) —
  never a dropped `await`.
- Lineage: LSP request ids / Wayland's deliberate absence of sync calls (its
  `wl_display_sync` is the token ancestor); WinRT `IAsyncInfo` proves the same shape works
  across an in-process COM ABI. X11's sync roundtrip is the named trap this design avoids.
- **Timers are this pattern's purest citizen (D20)**: `timer(deadline) -> JobToken`, due as
  a `done` event — no new mechanism; waiting joins the job vocabulary (03 §6).

## 4.1 Platform extension points and dependency semantics (D40)

**Extension points = pre-registered platform service interfaces.** The host itself is an
ordinary service consumer: at startup it registers its extension interfaces on the same
handle table (transport backend factories, language runner factories, resource stores -
the list lives in the ledger, same treatment as the D26 vocabulary; changes go through
the D13 door). Bundles provide implementations as ordinary provides; the boot DAG orders
them by requires automatically. There is no second registration channel - the service
table is the only extension mechanism (kernel-framework consensus: OSGi's own later
guidance, Celix/CppMS/Cordis practice).

Two dependency semantics, made explicit: (1) bundle-to-bundle side-effect dependencies
("A needs B to have created a directory before A's init") are MODELED AS SERVICES - B
provides a readiness signal service; there is no declarative injection ordering. (2) A
shared inter-bundle key-value blackboard is REJECTED - anything shared becomes a service
(consistency through the one table; otherwise someone invents env vars).

**Job progress (D46)**: each JobToken gets a dedicated progress topic,
`org.modukit.job.<token>`, latest-value QoS (late joiners see current progress instantly,
D10). Payload shape is free (percent, items done, stage string - whatever the bundle's
proto says); the kernel routes, never interprets (D17 no business semantics). Completion
and cancel stay on the D6 event path; this channel is mid-flight only. Panels (D39) and
watch (D44) resolve progress with one rule: job -> its topic.

## 5. Deliberately not in year 1

Service-level access control (a provider declaring "only these callers may invoke me") is
not built - capabilities (D26) gate platform abilities, not inter-bundle calls. Named now,
trigger-gated on the first multi-vendor ecosystem. Also: state handover between bundle
generations during hot-update (old bundle passes state to the new one before exit) is NOT
defined - year-1 update is stop-then-start, cold state, by D8; named for the fleet-update
trigger.

`ServiceFactory` (per-consumer
instances); per-bundle lease accounting beyond internal refcount; service registry queries
across namespaces/tenants; multi-instance version routing for `parallel_ok` services
(D8 — the declaration field ships inert; the routing mechanism arrives with exe placement).

Progress (bundle-management-plan): the LDAP-subset property filter (`find`) shipped
in S1; `Modified` events (`modify_props`, canonical `service.id` immutable) and
filtered subscription (`subscribe_filtered`) and a bounded callback-driven
`ServiceTracker` (`tracker.rs`, `ServiceCustomizer`) shipped in S2. The factory
refusal above stands (D4, ruling A5); version ranges on `requires` are the
remaining S2 item.


**Node factories and work units (D70, 2026-10-15).** The kind+formats+priority capability query rides the bundle family's own contract, not the registry - the refusal above stands unchanged (kernel routes, does not interpret, D46). A bundle's work unit (per-session pipeline instance, e.g. one encoder instance per stream) is a plain object by default; it registers an EPHEMERAL service record - deregistering on completion - when it needs observation (hot-swap drain, D21 counts, leases). Default rule: drainable or countable -> must register. No new registry syntax; per-unit records are ordinary entries.
