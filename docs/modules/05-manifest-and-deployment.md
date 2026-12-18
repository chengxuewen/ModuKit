# 05 — Manifest and Deployment

<!-- module-status: partial - manifest grammar and install shipped; the deploy-tier file type and TOML seeder are recorded waits; the config hot lane landed (S3-2) -->
Fields and semantics are adjudicated (D2/D3/D4); the file format is **TOML** per D7 (single
format — JSON rejected as policy debt). Where each field physically lives, and how file-vs-
binary lying is policed: §6.

## 1. Identity and entry

| Field | Meaning | Notes |
|---|---|---|
| `id` | stable bundle identity | reverse-DNS style per CLAP precedent (`clap-plugin-abi.md:58`); survives renames | <!-- vocab:plugin:allow external term or file name -->
| `version` | bundle version | numeric dot-separated segments only (H9, D83 note: validation tightened; pre-release/build suffixes rejected until a future trigger); independent of ABI version (04 §3) |
| `entry.kind` | `dl` / `exe` / `wasm` | the placement floor declared by the bundle |
| `entry.artifact` | path to the `.so` (or runner payload) | `dl`/`exe` share the artifact (01 §2) |
| `entry.runner` | optional: interpreter path for script bundles — absolute existing path or bare command name resolved through `PATH` at spawn; a value with a separator must be absolute (B3) | the language axis (01 §1) — a site fact: a bare name follows the host `PATH`, an absolute path needs updating and re-packing when interpreters move; `modukit doctor` reports resolved interpreters; pack manifest mode preserves it |

Deployment may override `entry.kind` upward (`dl -> exe -> wasm`) — never downward without a
trust review. Overriding is config; the bundle never rebuilds to change placement (D2).

## 2. Placement and supervision fields

```text
placement:  floor = dl              # host may raise (01 §5, 07 in architecture)
start_level: 30                      # boot tiers (03 §3)
start_timeout: 5s
host_id: cockpit                     # host instance name (D36, deploy-level, not per-bundle);
                                     #   default = machine hostname; collision on the carrier
                                     #   (cloned machines) = startup warning + forced explicit
                                     #   distinct ids
stop_timeout: 2s                     # shutdown budget per bundle (D34): on expiry,
                                     #   exe = SIGKILL the process, wasm = cancel execution
                                     #   (engine epoch), dl = mark FAILED and move on
                                     #   (in-process code cannot be killed; host never blocks
                                     #   the shutdown sequence past the budget)
restart: { policy: on-failure, max_retries: 5, backoff: 1s..30s, cooldown: 5m, window: 1h }
```

**Capability freeze (D34)**: the capability set is fixed at install time and re-evaluated on
every boot - there is no runtime revocation. Restart IS the revocation mechanism (D8
semantics); anything finer waits for the multi-vendor trigger.

**Duplicate identity (D34)**: installing a second bundle with the same id (any version) is
rejected at staging - identity is unique per host, not per version. Version supersession is
an UPDATE (D8), never a parallel install; `modukit-bundle update` verifies and stages the
new version under `<bundles>/<id>/<version>` with `update.pending` for the next host boot
(the O7, 2026-12-15 landing), leaving the old tree and data slot untouched.

`restart` is honored by the supervisor; under `dl` the host is already dead when the bundle
"crashes" (01 §4), so these fields are inert for `dl` — recorded in the state machine docs,
not hidden. The optional `window` duration (default `1h`, D123) is the time window for
`max_retries`: attempts older than the window stop counting.

## 2.1 Team tag (D40)

Optional manifest field `team` (default `default`): a pure LABEL for audit/accounting
aggregation (D22/D18/D21 outputs group by team; audit events carry it as kv). It has NO
permission semantics - access control remains D37 prefix RBAC; anyone trying to use team
as a permission key is corrected by this line. Cross-check ignores it (optional, no
integrity claim).

## 2.2 Capability additions: net-listen, net-connect, workdir (D54)

Three verbs named for exe bundles (any language, Node/Web included - no special
privilege): `org.modukit.net-listen` (bind port; address/port in deploy `[net] listen`,
default loopback, format cross-checked), `org.modukit.net-connect` (outbound third-party
calls; optional target allowlist in deploy), `org.modukit.workdir` (one writable
`<data-root>/<bundle-id>/` per bundle, boundary not configurable, uninstall removes it,
data corruption is the bundle's business). All ride D26 machinery: manifest declaration,
install-time freeze, ring audit, minimum grant. Vocabulary now 13 words.
D56 extends the net-listen value grammar with port ranges and multicast
group joins (DDS discovery declares a range, not a single port - still one
word, forms verified at the D7 cross-check).

## 3. Dependency and capability declarations

```text
requires: [
  { service = "com.yourco.hmi.CanBus",    required = true,  policy = wait, version = ">=1.2,<2" },
  { service = "com.yourco.hmi.Telemetry", required = false, on_down = block },
]
provides: [ { service = "com.yourco.hmi.NavEngine", ranking = 100, parallel_ok = false } ]
aliases = { "CANBus" = "com.yourco.hmi.CanBus" }   # bundle-scoped sugar (D9), never crosses wire/ABI
capabilities: [ shm, gpu-share ]     # checked at resolve against host discovery
topics = {
  publish   = [ { topic = "com.yourco.hmi.Gear",  qos = "latest" } ],
  subscribe = [ { topic = "com.yourco.hmi.Speed", slow = "drop" } ],
}
export = []                          # bridged planes see NOTHING unless listed (D11)
```

- `requires` is validated at `RESOLVING` (03 §1) for `required = true`: under the default
  `wait` policy an absent dependency parks the bundle on `Resolved` until the provider appears;
  `failfast` (local extension) makes it a deterministic boot failure. Either way no bundle code
  runs first, and the boot graph can say "who waits on whom". The timed `wait(<t>)` form and
  `fallback` are retired words (kernel-gaps-plan R3).
- `requires.version` (S2, ruling S2-3 A) is an optional comparator range (`>=1.2,<2`; operators
  `>=`/`<=`/`>`/`<`/`=`, comma-conjoined, zero-padded numeric compare). The provider's version
  rides the `service.version` property; an absent or non-matching version is a deterministic
  resolve failure. Cascade-start of a matching provider is NOT built (trigger-gated, plan §8).
- Service strings are canonical reverse-DNS ids (D9, 02 §1); `aliases` map short names to
  canonical ids within this bundle's parse scope only — resolution happens at manifest read
  time, everything downstream (cross-check, wire, registry) sees canonical strings.
- `requires`/`provides` are the **declared ledger** feeding D18's declared-vs-observed
  analysis (modules/10 §6): dead declared deps and undeclared runtime use both surface here.
- `capabilities` (whitepaper §3 principle 3: declarations beat assumptions), two namespaces
  per D26:
  - `org.modukit.*` — **kernel-owned, hard-checked at resolve** (missing => failure).
    Initial vocabulary, one word per already-adjudicated mechanism: `shm-pool` (D14),
    `gpu-share`, `dma-buf` (D15 trigger lane), `input-inject` (compositor track),
    `precise-clock` (D20 domains), `multi-host` (D11 carriers), `sandbox` (wasm executor),
    `rt-sched` (deployment `resources{}`/`rt_policy` family). The list lives in the ledger
    (D13), never as string literals in code.
  - `com.vendor.*` — **self-registration**: the kernel never interprets these; they are
    notes for policy consumers (bridge export gates D11, quota engine D22, trust routing
    D1). A soft word grants nothing by itself — a note, not a key, read by the policy
    layer that reads them.
- **Media-vocab audit (D72, 2026-10-15):** existing words cover the media-server base (pool/GPU/clock/net lanes accounted); raw device entrances (capture nodes, encoder render nodes) ride deployment `resources{}` + `com.vendor.*` notes - no new hard word until its enforcement mechanism is adjudicated (iron rule above; D56 precedent).
- `export` / `import` (D124, D83 tail-add): optional top-level topic-id lists
  for bridged planes (D11). Absent keeps the legacy non-bridge wall behaviour;
  present opts the bundle into the host gate, where an empty list means
  NOTHING crosses (the default-nothing posture). `export` gates subscriptions
  leaving the bus to the bridge; `import` gates publishes entering it.
- `provides.ranking` is reserved storage only in year 1 (02 §1, invariant 4).
- `provides.parallel_ok` is an author semantics claim (D8): cross-checked between tiers like
  every other descriptor field, inert until Stage-2 multi-instance routing exists. Nobody may
  set it to `true` speculatively and be surprised when two versions run — or when they don't.

## 4. Bundles: logical unit, open physical form, verification ladder (D28, D125)

The kernel defines **what a bundle is, not what it looks like**:

```text
logical bundle = manifest (this doc) + artifact(s) + ledger refs + content-hash
install:       staging dir -> cross-check (D7 three tiers + hash integrity)
               -> atomic rename into INSTALLED (03 §1 semantics)
physical forms accepted: directory (dev rigs) | archive (shipping)
               -- both expand into the SAME pipeline; zero resolve-logic fork
```

**Install-root marker contract (D125):** after the D28 rename the tree is
`<host-root>/bundles/<id>/<version>/`. Two host-owned markers live beside the
version directories at `<host-root>/bundles/<id>/`:
- `active` - the version selected by the next host boot; written atomically
  (temp file + rename) by `modukit-bundle install`;
- `update.pending` - the validated next-start candidate staged by
  `modukit-bundle update`, written atomically; it never changes `active`.

`modukit-host --root <host-root>` selects `update.pending` (validated) over
`active`, or the single installed version when no marker exists; every marker
and target is validated (version directory, manifest id/version, artifact
presence), and errors refuse boot instead of falling back. Promotion to
`active` and clearing `update.pending` happen only after a successful start.
Host shutdown leaves the disk tree intact; `modukit-bundle uninstall` removes
the id directory (both markers) and the data slot. `scripts/demo-install-root.sh`
is the standing black-box proof.

**Load-time integrity (H7):** installed-root loads (`modukit-host --root`,
CLI `--root` status/graph), deploy-directory loads and
`InstalledBundle::verify_for_load` rehash every `[[files]]` / `[[resources]]`
checklist member (small `.so` files and scripts included); object-store reuse
rehashes an existing object before linking it. The single-manifest
`modukit-host <manifest.toml>` / `modukit status <manifest>` path is the
direct-manifest dev tree: it stays lightweight and is not a production install
boundary.

Verification ladder, each rung owned by a trigger, not by taste:

| Rung | Defends against | Arrives |
|---|---|---|
| content-hash + ledger cross-check | corruption, drift | **year 1** (tens of lines on the resolve path) |
| signature chain | malice | trigger: first untrusted-tier bundle (joins D1/D7 trust axis; D121: the trigger must name the install-probe fix + capability hard-check + trust veto + quotas as ONE piece, not signing alone) |
| repository/OTA semantics | fleet logistics | trigger: production OTA need — split then: platform updater (A/B, swupdi class — general knowledge) vs `modukit-cli` packaging |

**The manifest is the trust root, stated plainly.** `modukit.toml` carries the
member checklist but is not itself a member (`bundle_files.rs` has no
self-entry; `bundle.rs` reads the file as the source of truth). The
consequences follow directly and are not defects to engineer around:

- the checklist defends **corruption and drift** — a member that rotted, a
  build that drifted, a transfer that truncated;
- a **coordinated edit** (checklist and artifact edited together) passes the
  hash check. The defence against that is the signature rung above, not hiding
  the checklist: an embedded checklist (the CppMS resource-compiler shape) is
  appended binary data, exactly as editable as a text file, and it would couple
  every bundle language to the build system while destroying the ability to
  read a bundle's manifest BEFORE installing it;
- `id`/`version` are the exception: D7's install-time cross-check
  (`bundle.rs` `cross_check`) dlopens the artifact and compares the descriptor,
  so tampering with those two fields is caught regardless of the checklist;
  **D121 panel H2 caveat**: this probe dlopens IN the installer process and runs ELF
  initializers/C++ static constructors regardless of the bundle's declared placement (forces Dl
  kind, `bundle.rs:358-365`; RTLD_NODELETE keeps code resident) — it defeats exe isolation at the
  install door. Fix shape (hearing, before first untrusted bundle): probe in a disposable child,
  or read the descriptor without dlopen; the same fix addresses the macOS dyld static-init hazard;
- therefore, **until the signature rung lands, a bundle's safety equals the
  trustworthiness of its distribution channel** — say so, rather than implying
  protection that does not exist.
- the packer (`modukit-core::pack`) writes that trust root deterministically —
  stable walk order, fixed key order, no timestamps/host paths — so a re-pack
  is byte-identical and a future signature can be re-derived on the target.
  It never loads the artifact it packs (identity comes from the build config),
  which is what makes packing a cross-build safe.

Explicitly deferred with owners: archive format choice (decided at CLI packaging day),
rollback policy (D16 neighborhood), delta distribution. `min_host` stays the forward-compat
anchor.

## 5. Resources: one bundle, two doors, pass-by-trust (D30)

Resources are non-code assets a bundle ships: icons, layouts, i18n catalogs, model weights,
calibration curves. They are bundle members per D28 - no second packaging layer, no
embedded-array compilation (CppMS-style resource compilers couple every bundle language to
the build system; Qt rcc external mode works but its container would duplicate the archive
we already have).

- **Tree organization (adjudication 28, D31)**: the directory tree under `resources/` IS the route
  table - runtime path = tree path, no prefix/alias layer (a `.qrc`-style remap duplicates the
  declaration we already verify; renaming is `git mv`, not a second source of truth). The
  only hard rule: `resources/` is the root and the window's single allowed path prefix.
- **Declaration**: the verification checklist lives in the manifest's `[resources]` section
  (path, size, sha256) - same file the cross-check already reads, covered by the same
  integrity envelope, tool-fillable (`modukit resource scan`, CLI-day trigger) without
  touching hand-written annotations (toml_edit preserves comments). A separate index file
  (`resources.idx`) was evaluated and rejected: a second truth source that can drift from the
  manifest (D28 forbids half-new/half-old states); an archive central-directory-as-index was
  rejected because directory-form bundles (the year-1 primary) have none - the two D28 forms
  must fork nothing. The D7 cross-check verifies presence + hash at install; undeclared
  resources are invisible across the boundary (year-1 white-list semantics). Lying fixtures
  join the D7 liar family.
- **Reading**: one semantic answer for all three placements (D2). The kernel mounts a
  ResourceService (ledger-native, introspect-trio shape: list / stat / open):
  - **Fast lane (pass-by-trust)**: in-process `dl` bundles at trusted tier receive a plain
    fd at activation (same process, zero boundary cost) and read natively.
  - **Window lane (everyone else)**: `exe` (isolation semantics must stay intact; fds are
    irrevocable and would bypass the accounting gate), `wasm` (no filesystem by design),
    untrusted tier, and archive-form bundles - open() through the service; bytes or a
    scoped read stream come back. wasm receives data through its linear-memory door, exe
    through the D14 attach-once channel if a stream is needed.
- **Guards at the window**: capability check (D26), quota + accounting (D22), hash
  verification on first open.
- **Cross-bundle references**: in-bundle references use plain relative paths resolved
  against the caller's own bundle (Qt's `:/` scheme is unnecessary inside one bundle).
  Reading another bundle's resources is denied by default; a
  `org.modukit.share-resources` capability word (D26) and a `res://<bundle-id>/...`
  reference convention are both deferred to their triggers - first cross-bundle need
  (capability + policy hearing), first UI-compositor theme mixing (URI convention, with
  the Stage-2 theme day). Qt-style runtime mount/unmount (registerResource) is
  deliberately not provided: resources update with the bundle under D8 semantics; a
  second hot channel would fork the update model. The fast lane skips live accounting by design (accepted for
  trusted in-process bundles; install-time hashes remain).
- **Concurrency**: the window lane may run reads on a pool behind the gate (D6 sync-boundary
  semantics preserved; pool = implementation note, not architecture; build it only when a
  real bundle shows batch-read latency - second trigger after the window itself).
- **Compression**: a packaging-tool concern, not a manifest field. Per-entry strategy by
  type (store already-compressed formats, deflate/zstd text) belongs to the future
  packaging CLI - same trigger day as the archive-format choice (D28).
- **Year 1**: directory-form bundles + `resources[]` declaration + cross-check only.
  The ResourceService itself, the fd fast lane, and the window are trigger-gated on the
  first bundle that needs resources across a boundary (first wasm/exe resource consumer).
- **Evaluated and rejected**: compiling resource packs as wasm modules (code container for
  data: format/latency/memory/update-granularity taxes, zero industry adoption); bundle-side
  direct file reads as the universal path (wasm has no filesystem; archives would need
  unpacking; breaks D2's one-answer rule).

## 6. Configuration: schema in the contract, values in deploy, live keys opt-in (D29)

Configuration is data, so it goes through doors that already exist:

- **Schema** lives in the bundle's own `.proto` (a `Config` message per D13/D12) - typed,
  code-generated cross-language, validated by the same contract gates as any field.
- **Values** live in the deploy-TOML; the D7 cross-check verifies names and value sanity at
  resolve, together with everything else it already checks.
- **Change = restart with new values** (D8 stop-based semantics; zero new machinery). Restart
  is the default and the only year-1 lane.
- **Hot lane is opt-in**: a bundle may declare `config_live = ["key", ...]` in its manifest.
  Declared keys additionally receive change events as ordinary topics; the bundle must
  tolerate mixed old/new values in flight. Undeclared keys never hot-apply - a bundle that
  assumes hot-apply without declaring it is a liar fixture (same family as the D7 liar).

Year 1 implements schema declaration + value read + cross-check only. The hot-lane event
specification above is now LANDED (S3-2, 2026-11-24 — the maintainer plan was the trigger):
`config_live` parses (unique non-empty keys), `set_config` refuses undeclared keys with a
typed error (the liar enforcement point), accepted keys publish on `config/<bundle-id>`
with `QoS::LatestValue` (a late joiner reads the current value immediately).

Persistence and shipped defaults are LANDED too (K4/K5, kernel-gaps-plan 2026-12-11):

- **Landing place (K4)**: accepted values persist at
  `<install data root>/<bundle-id>/config.toml` — the bundle's data slot under the
  installer's `data` directory. The host names that root at kernel construction
  (`with_clock_and_executor_at_root`); an uninstall removes the slot WITH the config,
  so no value outlives the bundle it belongs to. The default wiring root is still
  `build/config-live` for hosts that own no install tree.
- **Shipped defaults (K5)**: the split is canon — the proto carries the STRUCTURE
  (key names), the manifest's `[config]` table carries the VALUES a bundle ships with.
  The kernel seeds those defaults at install; a persisted value or an explicit host
  `set` wins over the shipped one, and defaults themselves are never persisted.

Values are strings until the proto `Config` schema lands; the deploy-TOML seeder arrives
with the deploy-tier file type (M7+) and stays the value source.

**Operator path (B5, 2026-12-17)**: `modukit config set|get|list --root <host-root>
<bundle-id> ...` validates the installed manifest's `config_live`, stores accepted overrides
in `<root>/data/<bundle-id>/config.toml` (manifest `[config]` defaults < persisted
overrides), and refuses undeclared keys with the same NotLive wording. `modukit-host --root`
loads the persisted slot, applies the overrides through the kernel config door at boot
(emitting the normal `config/<bundle-id>` event), and uninstall removes the data slot with
its config. Script bundles can declare `config_live` and subscribe to `config/<bundle-id>`,
but the scaffolded script templates do not subscribe by default.

## 6.1 Layout, precedence, and effect timing (D37)

File layout (per host tree; directory IS the instance boundary - one host_id, one tree,
configs never shared across hosts in writing):

```text
runtime.toml    host itself: host_id, carrier endpoints, log sinks, shutdown budget
deploy.toml     bundle instance values ([bundle-id] sections, D29)
overlay.toml    optional field overrides, deployment-floor hand edits (last word)
bundles/<id>/<ver>/modukit.toml   author-owned manifest + proto defaults (immutable on-site)
```

Precedence: overlay > deploy > manifest defaults (layered overrides, kustomize/drop-in
pattern). Effective value resolution at load; missing keys take the `.proto` default;
surplus stale keys warn (rollback-friendly, upgrade-critical); type mismatch fails resolve
(D37 follow-up from the Cordis/DSH study: overlay sections target bundle ids - patches are
id-addressed, the shape fleet orchestrators will replay; `modukit config dump` prints the
resolved effective tree annotated by source layer - one-screen answer to "where does this
value come from")
(D7 family). Schema migration is the bundle author's job (docs + migration guide); no
framework migration DSL (trigger-gated).

Effect timing: the atomic unit of configuration effect is THE STARTUP OF WHAT IT DESCRIBES -
bundle values ride bundle restart (D29), live keys ride the hot lane (D29 trigger),
overlay edits wait for the next explicit restart (no file watching - predictability, D3),
host config rides host restart (changing host_id at runtime = split brain), bundle
manifest never "takes effect" - changing it means replacing the bundle (D28). There is no
half-applied state.

## 6.2 ConfigService, hot-lane writes, RBAC, and audit (D37 - built at the D29 trigger)

The live hot lane gets a full design now (built when the first `config_live` bundle
arrives):

- **ConfigService** (ledger-native, D4/D9 identity): `set(bundle, key, value)` gates -
  schema check (.proto types, free from D13), constraint check (range/enum extensions in
  proto), live-key verification (undeclared = reject, event recorded per D35 gate/audit),
  capability check (`org.modukit.config-write`, D26 vocabulary +1), then publishes the
  change event (ordinary topic, `org.modukit.*` names) and atomically swaps the bundle's
  Config snapshot (immutable object; old references stay valid - lockless, no half-old).
- **Persistence**: the new value is asynchronously written back to the overlay layer -
  the FILE remains the single source of truth; disk-write failure = event alarm + old
  value returns on next restart (honest mode, restart semantics unchanged).
- **RBAC, deliberately thin**: identity = the bridge bundle's deployment declaration
  (runtime.toml `identity`/`allowed_roles`); NO account system year 1 (solo+AI, D5) -
  a real identity service is platform-level work (D35 orchestrator side). Role-to-key-
  prefix mapping lives in runtime.toml (`ops: ["*"]`, `biz: ["app-biz/*"]`, `viewer: []`);
  prefix = D36 naming discipline as permission boundary, zero new concepts. ABAC rejected,
  trigger-gated on a real attribute-rule requirement. Local CLI = full rights; bridge
  identity authenticity rests on filesystem permissions of the deployment tree (physically
  controlled environment; remote untrusted environments are the bridge's own TLS/token
  problem - D35 three-nos). Audit is forensic-grade NOT claimed (local root can edit
  rings); compliance-grade audit = external compliance system, trigger-gated.
- **Self-build boundary**: the whole permission/audit surface is ~200 lines riding
  existing machinery (ring/capability gates/name prefixes) - no RBAC framework dependency
  (casbin-class frameworks out-weigh the need), no login/token system (bridges co-sign;
  remote scenarios handle their own tokens).

## 6.3 Web admin stance (D37): read = free rider, write = never in the framework

Read-only views (current values/source layer/bundle health) ride the D32 live-view page
tabs (trigger shared with D32) - data from introspect only, zero new machinery. Web WRITE
paths never enter host or framework: the only sanctioned write path is FILES + version
control (GitOps posture; K8s dashboard/kubectl division, rqt-parameter anti-lesson).
A full Web admin (write forms/RBAC UI/audit) is a STANDALONE TOOL hearing if a real
ops-team need materializes - with RBAC + audit + double-confirm + git persistence, still
bound by D37 effect semantics (files first, restart to apply). AccessBase evaluation
(adjudicated): not a submodule (TS stack + door-access domain mismatch), not a hosted
bundle (it assumes itself the authority - conflicts with file-as-truth; permission model
translation loss; lifecycle black box); adopted only as audit-ledger FORMAT reference
(who/what/when/evidence) - a forwardable compatibility note exists; conditional future
path: "external-authority mode" (pluggable persistence + pure-RBAC simplified mode +
stateless web) would make it a candidate at the standalone-tool hearing.

## 6.4 Admin web stack, when that day comes (D37)

Form/admin pages: Svelte 5 + Vite + TS (signals fit form-dense state, compiler-borne
performance, smallest bundle for weak environments). Online IDE cabin (script/blueprint/
DSL debugging, D33 layers): Monaco (editor, language-agnostic) + react-flow (blueprint
canvas, de-facto standard) - that cabin is React-flavored. Monitoring/log STORAGE is never
self-built: Grafana/Loki-class external infrastructure fed by our sinks (D19 posture);
Foxglove stock panels tried first for debug views (D32). Coexistence principle: multi-stack
allowed, prefer SEPARATE-PAGE isolation (per-page builds, plain navigation links) over
in-page microfrontends; single-stack collapse (all-React) explicitly allowed at project
day; re-evaluate React-first if frontend work goes to a larger team. Anything web: a
standalone tool, never in the host (D17 constitution).

## 6.5 Unified web-admin blueprint (D39 - hearing exhibit, zero year-1 work)

The full-form admin web (all seven sections) is designed now, built only at its
triggers - this section is the exhibit for the D37 standalone-tool hearing:

- **Shape**: IDE skeleton + cockpit bays - fixed navigation (seven sections: bundles /
  communication / services / debugging / logs / audit / settings), panel-based interior
  (draggable layout, Foxglove/Grafana style). Shell = Svelte 5 (nav + RBAC facade +
  identity bridge); bays = separately-built static packages on separate pages (D37
  coexistence principle; microfrontends only as fallback).
- **Data law**: every bay speaks exactly three protocols - introspect calls (read),
  EventStream subscriptions (streams), ConfigService (live-key writes). New panels never
  add new protocols (D17 constitution, positive form). The web produces viewports, not
  data; the host remains untouched.
- **Multi-host view**: host switcher fed by carrier discovery (D36); every panel
  annotates data with host_id.
- **Sections** (panels / data source / trigger): bundles (list/detail/install via D28 /
  introspect+dump / D32 bell); communication (topology live-view D32, topic browser with
  D16 replay, D21 rates / EventStream+Snapshot / D32 bell); services (three-view graph
  D32, edge table D18 / Snapshot+EventStream / D32 bell); debugging (online script/
  blueprint/DSL IDE per D33 - Monaco+react-flow, DAP shells D17, replay control D16 /
  bridge debug channel / NEW trigger: first remote-debugging need); logs (live stream +
  historical search via Loki - external, we ship the sink D19 / EventStream+Loki /
  deployment-scale trigger); audit (config-change history = ConfigService event replay,
  governance events per D35 / EventStream / D32 bell); settings (layer-annotated config
  dump, live-key editing under D37 RBAC, role-prefix map view / ConfigService+dump /
  ops-team trigger).
- **Reference designs**: DSH bundle-manager (settings from schema, adopted D38),
  Foxglove (panel layout/replay - tried first at the D32 bell), Grafana (embedded, never
  rebuilt), VS Code Web (IDE cabin), Portainer-class light ops consoles (install/log
  forms).
- **Trigger ladder**: (1) D32 bell -> shell + bundles/communication/services read-only
  (live-view expansion, weeks-scale); (2) first remote-debugging need -> debugging bay;
  (3) ops team appears -> D37 write-path hearing + settings unlock + full RBAC;
  (4) deployment scale -> Loki; (5) compliance export need -> audit export format.

## 6.6 Build-to-bundle: `modukit build` (D55)

> **Landing state (2026-12-17): design-only, not landed.** No `modukit build` command exists
> yet; the shipped path is the CMake pack adapter plus `modukit-bundle pack` (manifest +
> `[[files]]` checklist) and D28 install. The text below is the D55 design record.

The build endpoint for a bundle is a deploy-ready bundle. The design for `modukit build` detects the
author's build system (CMake/Cargo/build.zig), compiles into a temp area, assembles the
standard layout (modukit.toml + artifact + lib/ + vendor/ + resources/), locks $ORIGIN
RPATH, collects dependencies, and emits the hash manifest -
output installs via the D28 protocol directly. Dependency privatization: private deps
build in; OS base libs from the documented whitelist (libc/libstdc++/libm); third-party
.so per-bundle in lib/ (OpenCV 3 and 4 coexist on one host); venv/node_modules in
vendor/. No dependency version ranges - privatization removes the negotiation. The
framework is a packager, never a builder; env-chaining (colcon setup.bash) deliberately
absent (the host computes its own paths). Build systems the detector cannot classify ride the D58 recipe path (modukit.toml `[build]` author-declared command strings) - classification, not ecosystem knowledge, is the detector's job. `modukit pack` (archive + compression) stays
on the D28 CLI-day trigger; cross-machine dedup is orchestrator-side (D35).

**Content addressing happens at INSTALL, not at build (ruled 2026-11-26).** The packer
stays entirely out of it: it walks the directory, hashes every member, and writes the
checklist. The installer is what promotes >1MiB members into `<objects>/sha256/<hex>` and
leaves a hardlink behind (`bundle_files.rs`). An earlier draft of this section put the
object store on the build side; that would have been wrong twice over - a pre-built
`.modukit/objects/` tree either doubles the checklist or becomes an UNLISTED file that
rides the install rename in unverified (only listed members are verified).

## 7. What a year-1 manifest deliberately does not solve

**Config never mounts code (D37, Cordis/DSH cautionary lesson)**: DSH-style "config rows
mount code" (patching config to load arbitrary modules) is rejected - our config carries
values only; anything executable arrives as a bundle (D28) through the contract door (D13).
Letting config pull code is the first step around the contract door and collapses the
trust model.

Script dependency pinning (runner-level), i18n metadata, UI contribution points (compositor
track, demoted), license/marketplace metadata. Each has a named owner stage in
architecture.md §12 — none of them changes the kernel object model.

## 8. Three-tier residence and cross-check (D7)

| Tier | Carrier | Fields | Owner |
|---|---|---|---|
| **deploy** | bundle `modukit.toml` (TOML by adjudication 28: human annotations + typed + nested tables + Cargo-grade parser; INI cannot nest the resource tree, JSON cannot carry comments, YAML's indentation minefield and parser divergence are deployment-floor hazards; `resources[]`/config ride the same envelope) | `entry.kind` floor (raise-only), artifact/runner, `start_level`, `start_timeout`, `stop_timeout` (D34), `host_id` (D36, host-level config), `restart{}`, requires `policy`/`on_down`, `capabilities[]`, `min_host`, `resources[]` (D30), `[net] listen` (D54/D56 grammar), `[ros2]` (D59) | ops / packaging |
| **self-report** | `BundleAbiV1` descriptor fields (04 §3) | `id`, `version`, `provides[]` (+ ranking, `parallel_ok`), requires + `topics[]` summaries (D10) | bundle code — or its runner, for script bundles |
| **verification** | pre-dlopen ELF/Mach-O/PE parse | link/dependency sanity | kernel, stage-5 only (former numbering: the polyglot line dissolved into stage-4 wave-2 by the D95 §12 amendment; Stage 5 now means remote WebRTC); a guard, never a truth source |

Ledger note (D13): the cross-check reads the `.proto`+`fdset` originals in the repo —
manifest payload names must resolve in the ledger; descriptor self-reports must match their
ledger entries; anything missing from the ledger cannot be wired at all. Carrier
choice (`shm-first | compressed line | WebRTC | zenoh`) is a deployment-side manifest
field (D14, 07 §4): the type side never encodes how cargo moves. Pool geometry
(`cell_bytes`, depth — the deployment face of the ticket, D15 08 §2) lives here too.

- **Boot DAG builds from the deploy tier alone**: zero bundle code loaded before the ordered
  `RESOLVING` pass (the cockpit boot-budget requirement; same motivation that made VST3
  publish headless scan metadata — industry knowledge).
- **Cross-check rule**: at resolve, deploy ↔ self-report must agree on `id`, `version`, and
  the provides/requires summary; disagreement = resolve failure before any `start()`.
  The contract suite carries a *liar fixture* (manifest claims v1, binary reports v2 ->
  must fail). This is what makes the file tier safe to trust for ordering at all.
- Policy fields (`restart{}`, `on_down`, placement overrides) are deliberately not
  code-verifiable — ops-owned by design, enforced by host policy only.

## 9. ROS 2 bundles via pixi (D56-D60)

ROS 2 exe bundles (rclcpp processes built on RoboStack/pixi conda environments)
are ordinary exe bundles - D34 lifecycle, D54 capabilities, D55 packaging apply
unchanged. Five rulings close the ROS-specific gaps:

- **Network (D56)**: `net-listen` value grammar extends to PORT RANGES and
  MULTICAST GROUP JOINS (DDS discovery is inherently a range: participant-id
  ports 7400-7600, multicast 239.255.0.1; the author cannot name the ports in
  advance). Still one word; forms verified at the D7 cross-check. Coarse
  per-middleware words rejected (audit porridge + one-word-per-middleware
  floodgate); the industry puts port ranges in deploy config (Docker `-p`
  ranges, K8s NetworkPolicy endPort) - our declare+audit model matches that
  tier, not the sandbox-bit tier.
- **Environment (D57)**: the pixi/conda environment rides D55 class FOUR into
  `vendor/` (pixi-pack output shape env/ + activate.sh; pixi.lock ships as the
  pin, satisfying no-version-ranges D33 by construction). Activation: DEFAULT
  static injection - the host computes PATH/LD_LIBRARY_PATH (+DYLD on mac)/
  CONDA_PREFIX/AMENT_PREFIX_PATH/PYTHONPATH from the single conda prefix plus
  manifest `[env]` extras; activate.d scripts are not run. ESCAPE HATCH
  `env_mode = "activate-script"` (opt-in, wrapper contents ring-audited): a
  generated wrapper sources the bundle's activate.sh and execs the bundle -
  the script runs in the BUNDLE's process. PERMANENT: the host process never
  executes bundle-borne shell. GB-size environments are the content-addressed
  dedup's main stage (D55), never a reason to skip packaging.
- **Build (D58)**: `modukit build` executes author-declared recipe strings
  (modukit.toml `[build]`: build_cmd / env_pack_cmd / artifact paths, e.g.
  `pixi run colcon build` + `pixi-pack`). The framework runs strings; it does
  not learn colcon workspaces, ament package types, or pixi-pack flags.
  Recipes ship in D23 templates (`modukit new --template ros2`); detector
  auto-classification stays for known systems (Cargo.toml/CMakeLists).
- **Site settings (D59)**: `ROS_DOMAIN_ID`, `RMW_IMPLEMENTATION`,
  `ROS_LOCALHOST_ONLY` are site deployment facts in deploy-TOML `[ros2]` -
  host_id logic (D36) applied to the network domain. The host translates the
  table into environment variables via D57's static path; all ROS bundles on
  one host share the domain by construction. Bundles carry no runtime values.
  Bridge bundles read the same `[ros2]` table like any bundle (D59).
- **Lifecycle (D60)**: ordinary D34 semantics; documented recommended deploy
  override `stop_timeout = 3s` for rclcpp graceful participant departure
  (suggestion, not mechanism). Discipline: ROS knowledge lives in templates,
  recipes, and author declarations - the host stays middleware-illiterate by
  construction (D25/D11 mirrored onto the build/deploy side).

Interop with a live ROS 2 graph remains bridge-only (07, D11/D25): a bundle's
DDS traffic is its own declared network surface; the kernel and the object
table never learn DDS.
