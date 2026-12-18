# Mixed-placement host - plan of record

> STATUS: PLAN OF RECORD v3, ADJUDICATED (2026-12-18) - AWAITING EXECUTION
> AUTHORIZATION. The five design points for this round were adjudicated by
> the maintainer one by one on 2026-12-18 (ledger in section 1; detail in
> `HEARING.md`): A, B, A, A, B. Revisions v2-v3 (sections 9-10) add exe-rung
> isolation, root-loader sequencing and proxy-ranking clarifications. This
> round opens the composite dl+exe executor / mixed-placement host that was
> explicitly deferred by D121 O3 and closed in adoption-followups section 7.
> No manifest grammar, C ABI, process-wire version or trust tier changes.
> Every batch lands with a standing gate; the round closes only when the full
> local gate is green.

## 0. Why this round

The adoption-followups round closed the user-facing follow-ups and left one
product gap explicit: mixed `dl + exe` deployments had no host path
(`docs/plans/adoption-followups/PLAN.md:307-308`; D121 O3 excluded a
composite executor without a named creditor). The maintainer named the gap
and chose to open the decision round on 2026-12-18. Measured baseline:
`c94aad0`, after the adoption-followups full gate (`ok=41 skip=1 fail=0`).

This round closes the gap without reopening frozen v1 surfaces: one kernel
gets a kind-dispatching composite executor, the host and read-only tools
accept mixed inputs, and dl can call exe services by id (one-way). The
two-rung C ABI embed face and the process-wire protocol stay unchanged.

## 1. Adjudication ledger (2026-12-18, user-adjudicated one by one)

| # | Decision | Ruling | Consequence |
|---|---|---|---|
| 1 | Runtime mechanism and boundary | **A** | One kernel with a `CompositeExecutor` wrapping `DlopenExecutor` + `ProcessExecutor`, wired through `Supervisor`; one registry/bus/clock/observability |
| 2 | Cross-placement service calls | **B** | One-way parent-side calls: dl can call exe services by id; exe to dl/host calls stay out of scope and documented |
| 3 | Surfaces accepting mixed input | **A** | Host single manifest / deploy dir / `--root` and `status` / `graph` accept dl+exe; C ABI embed two-rung face unchanged |
| 4 | Trust and supervision boundary | **A** | Keep the existing trust tiers and exe-only crash supervision; document the mixed blast radius; no new CLI flag or manifest field |
| 5 | dl-to-exe dispatch layer | **B** | Add a common core call-by-id entry that selects the top-ranked service across `NativeService` and `ProxyService`; keep typed access intact |

The five rulings were made in the order A, B, A, A, B on 2026-12-18; every
ruling matched the recommended option in `HEARING.md`. Execution starts only
after explicit maintainer authorization.

## 2. Scope and non-goals

### In scope

- `CompositeExecutor` in `modukit-core`: dispatch `Executor::load` by
  `manifest.entry.kind` to `DlopenExecutor` (dl) or `ProcessExecutor` (exe);
  refuse wasm and unknown kinds with the existing typed error.
- `Supervisor` wiring: boot the composite executor in the single kernel while
  keeping crash-watch, restart budget and `step` filtering exe-only.
- Unified core call-by-id entry: select the top-ranked registered service by
  canonical id across both service types and invoke it; use it for the dl
  context call path so dl-to-exe service calls work (one-way).
- Host surfaces: `modukit-host` single manifest, deploy directory and
  `--root` accept dl+exe mixed inputs; `root.rs` accepts dl manifests and
  still rejects unsupported placements.
- Read-only tools: `modukit status` and `modukit graph` (`observed`/`diff`)
  accept mixed dl+exe inputs on the composite runtime; `declared` remains
  file-only; wasm still refuses.
- Demo/test conversions: mixed host deploy proof, mixed install-root proof,
  mixed status/graph acceptance replacing the old refusal assertions; a unit
  regression proving Supervisor never revives a dl record and a dl-to-exe
  service call proof.
- Docs: modules 01/03/10, tutorials 11/15/16, features rows and generated
  constraints/agent layers as needed.

### Out of scope for this round

- Two-way calls (exe child calling dl/host services): requires new wire
  frames and host receive machinery; stays explicitly open under a future
  demand trigger.
- `wasm` executor implementation; wasm inputs still refuse.
- Unifying the C ABI two-rung embed face (`modukit_install` dl rung and
  `modukit_sup_install` exe rung) into one mixed kernel.
- New CLI opt-in flags for dl, manifest trust/capability fields, cgroups or
  rlimits, witness liveness, and all P2 trigger items.
- Online attach/live control, remote carriers, UI compositor and distribution
  packaging.

## 3. Work packages and order

Order: B1 -> B2 -> B3. Each batch is a separate revertible commit and leaves
the workspace green. No batch touches frozen wire/ABI/manifest grammar.

### B1 - core composite executor + unified call dispatch

- Add `CompositeExecutor` (`modukit-core::executor`) owning a `DlopenExecutor`
  and a `ProcessExecutor`; `Executor::load` routes by `entry.kind`, returns
  `UnsupportedPlacement` for wasm/unknown, and delegates otherwise.
- Provide a paired constructor for `Supervisor` so the existing crash-watch
  control table remains shared with the exe executor; `Supervisor` boots the
  composite kernel in every constructor (`with_clock`,
  `with_clock_at_root`). Keep `ProcessExecutor::new` available for existing
  standalone tests.
- Add the core call-by-id helper (or registry method) that picks the
  top-ranked service across `NativeService` and `ProxyService`, invokes it and
  keeps acquire/release/counter discipline; route `host_v4` context call
  through it, leaving existing typed access intact.
- Keep `Supervisor::step` exe-only (failed dl records are not revived).
- Tests: composite dispatch (dl, exe, wasm refusal), mixed kernel boot order
  + reverse shutdown, dl v4 bundle calling an exe-provided service by id
  (including top-rank selection when both types share an id if constructible),
  failed dl not revived, existing dl/exe tests unchanged.

### B2 - runtime and CLI surfaces

- `modukit-host`: single manifest and deploy-dir paths accept mixed kinds via
  the composite Supervisor; `--root` loader (`root.rs`) accepts `dl` and
  `exe`, rejects wasm with a clear message; markers/activation rules
  unchanged for both kinds.
- `modukit-cli` ops: `placement_scope` accepts dl+exe mixed (wasm refuses);
  `status` and `graph` boot the composite runtime for mixed and single inputs
  instead of choosing two kernels; `declared` stays declaration-only.
- Demos: extend `demo-host-deploy.sh` with a mixed dl+exe fixture (driver dl
  provider + exe consumer or equivalent) proving start order, reverse stop and
  `--ops`; extend `demo-install-root.sh` with a dl bundle / mixed root; turn
  `demo-ops-status.sh` and `demo-ops-graph.sh` mixed-refusal assertions into
  mixed acceptance assertions; keep wasm refusal assertions.
- Gates: all new/extended checks have standing legs already in
  `scripts/check.sh --list` or are added with CONSTRAINTS regeneration.

### B3 - docs and closeout

- Update `docs/modules/01-bundle-placement-model.md`,
  `docs/modules/03-lifecycle-state-machine.md`,
  `docs/modules/10-observability-and-debugging.md` (mixed host, dl-to-exe
  one-way call boundary, trust/crash radius, exe-only supervision).
- Update tutorials 11, 15, 16 and `docs/features.md` rows; sync
  `docs/reference/api/` only if the generator input changes (C ABI unchanged,
  so it should not).
- Record execution ledger, full gate `ok/skip/fail` counts and memory updates
  in section 8; run the full local gate on a normal machine.

## 4. Verification and acceptance

1. `CompositeExecutor` loads dl and exe manifests and refuses wasm/unknown;
   one kernel boots a mixed deployment in `start_level`/dependency order and
   stops in reverse order.
2. A dl v4 bundle can call an exe-provided service by canonical id through
   the unified core entry; top-ranked selection follows `registry.lookup`
   metadata; wasm and unknown placements still refuse.
3. `modukit-host <manifest>`, directory, and `--root` accept mixed dl+exe and
   reject wasm; `--ops=lb`/`dm` still works over mixed; install-root markers
   and activation remain intact for both placements.
4. `modukit status` and `modukit graph` accept mixed inputs for
   `observed`/`diff`; declared view remains file-only; old mixed-refusal
   assertions are replaced by mixed success assertions.
5. Trust boundary proof: `Supervisor::step` does not revive a failed dl
   record; docs state dl crash radius and exe-only supervision; no new CLI
   flag or manifest field.
6. Existing single-placement dl-only/exe-only paths and all C ABI embed
   tests stay green; no manifest grammar, C ABI, process-wire version or
   frozen v1 surface changes.
7. Full `bash scripts/check.sh` is green on a normal machine; counts are
   recorded in section 8; status/history memory updates land at close (C5).

## 5. Risks and rollback

- **Blast radius**: mixed host places trusted dl code in the same address
  space as the supervisor; a dl crash still takes the host down. Documented,
  not solved in this round.
- **Supervisor semantics**: broadening `Supervisor` to the composite executor
  must not change exe restart/budget behavior; regression tests pin the
  exe-only `step` filter.
- **Ranking and counters**: the unified call-by-id entry must agree with
  `registry.lookup` ranking and acquire/release counters; add focused tests.
- **Root activation**: widening `root.rs` from exe-only to dl+exe must keep
  pending/active promotion and refusal behavior byte-identical for exe and
  sane for dl.
- **Scope creep**: exe-to-dl/host calls, wasm, embed unification and trust
  flags stay out; any proposal goes back to a new adjudication rather than
  sneaking into a batch.
- **Rollback**: each batch is its own commit; reverting B2/B3 leaves B1's
  core capability intact; reverting B1 returns to the pre-round state with no
  frozen surface touched.

## 6. Open items and follow-ups (explicit)

- Exe-to-dl/host service calls (reverse direction) under a future named
  consumer trigger.
- `wasm` executor remains Stage-5 candidate, unbuilt.
- Unifying the C ABI two-rung embed face remains a separate future ruling
  (D115 ruling 4 / `embed_sup.rs:6-13`).
- Adoption-closeout loose ends, maintainer reviews, Windows naming/scaffold,
  K7 note, MediaServo hearing, benchmark fresh-box/mirror debts and P2
  trigger table remain outside this round.

## 7. Change log

- 2026-12-18 v1: hearing walked five adjudications one by one with the
  maintainer; rulings A, B, A, A, B written into section 1 and
  `HEARING.md`; plan drafted and registered in `docs/plans/README.md`;
  awaiting execution authorization.
- 2026-12-18 v2: appended section 9 exe-rung isolation correction (ruling A
  from the v1-readiness-program panel review); awaiting execution authorization.
- 2026-12-18 v3: appended section 10 root-loader sequencing and proxy-ranking
  clarifications (R4-2, R4-7); awaiting execution authorization.

## 8. Execution ledger (2026-12-18)

Pending execution. This section will record each batch commit, landing
evidence, final full-gate `ok/skip/fail` counts and memory updates.

## 9. Revision v2 (2026-12-18) - C ABI exe-rung isolation

From the v1-readiness-program expert-panel review adjudication 1 (maintainer
ruled A): `Supervisor::new()` stays exe-only so the frozen C ABI exe rung in
`contracts/modukit_embed.h:242-250` keeps its own kernel; add a separate
composite `Supervisor` constructor used only by the host/CLI mixed runtime; add
explicit placement-kind gates at `modukit_sup_install` (exe only) and
`modukit_install` (dl only), plus real-artifact refusal tests. Section 3 B1's
"every constructor" wording is superseded by this revision; no wire, manifest,
trust-tier or C ABI signature changes.

## 10. Revision v3 (2026-12-18) - root-loader sequencing and proxy ranking

From the v1-readiness-program second-review adjudications (maintainer ruled A):

- R4-2: the H7/H9 shared verification entry is first wired into the existing
  exe root loaders (`crates/modukit-runtime/src/root.rs` and
  `crates/modukit-cli/src/ops.rs`) in P1; B2 extends dl/mixed roots through the
  same entry, never through a new bare loader.
- R4-7: under frozen `proc_wire v1`, `ProxyService` ranking is fixed at the
  default 0; the common call-by-id entry orders candidates by ranking
  descending with a deterministic tie-break and documents that exe cannot
  declare custom ranking; a wire v2 ranking field waits for a future demand
  trigger.

Section 3 B1's "top-ranked across types" wording is qualified by the exe default
ranking rule; section 3 B2's root loading reuses the shared verification entry.
