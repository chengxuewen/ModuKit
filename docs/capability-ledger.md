# ModuKit Capability Ledger (Stage-4 M1 lane #7)

The matrix of what each language surface actually ships, verb by verb.
Adopted by `docs/plans/_archive/stage-4/PLAN.md` §4 ("capability ledger gate", trunk-first
doctrine, ruled 2026-10-19); shipped with the M1 surfaces per §5 lane #7.

Semantics (the adjudicated rule, copied; this file is the AUTHORITATIVE copy - the docs/plans/_archive/stage-4/PLAN.md duplicate is historical):
- **One row = one header verb.** Section A rows mirror `EMBED_VERBS`
  (`crates/modukit-core/src/embed_abi.rs`), itself pinned verb-for-verb to
  `contracts/modukit_embed.h` by `scripts/check-embed-parity.sh`.
- **RED iff a header verb lacks a row** — enforced by
  `scripts/check-capability-ledger.sh` (a `scripts/check.sh` leg).
- **Unshipped languages ride a `planned` column, never a red condition**
  (green from day one; tightens as skins ship).
- **The row updates in the SAME change that adds the verb** (D83 tail-add:
  new verbs append at the section tail; existing rows never move).

Machine-readable row format: every Section A row begins
`` | `verb_name` | `` — the backticked name is exactly the EMBED_VERBS
string. The gate greps that shape; keep it when editing rows.

Cell vocabulary — **contract existence vs implementation existence** is the
distinction the tokens encode (the embed face ships contract + wrapper +
mirror; the Rust `extern "C"` EXPORT landed with the M1 demo lane —
`crates/modukit-core/src/embed.rs`, consumed by `examples/cpp/host_demo.cc`):

| Token | Meaning |
|---|---|
| `header` | declared in the C contract original — the CONTRACT exists, no impl claim |
| `generated` | shipped generated wrapper (artifact cited in the row's note) |
| `native†` | RETIRED token (pre-M1): op existed in modukit-core without the `extern "C"` export; the M1 demo lane shipped the export, Section A rows now read `native` |
| `native` | Rust implementation shipped and consumed as-is (v1 frozen surface, D87) |
| `planned` | language skin not shipped; never a red condition |
| `n-a` | the row does not apply to that surface |

Citations (legend to keep rows short):
- `header` (A) = `contracts/modukit_embed.h`; `header` (B) = `contracts/modukit_bundle.h`.
- `generated` embed wrapper = `crates/modukit-codegen/testdata/golden/modukit_embed.hpp`
  (one `Kernel` forwarding method per verb, lane #3 face B).
- `generated` bundle dispatch = `crates/modukit-codegen/testdata/golden/com_modukit_demo.hpp`
  (C++ service skeleton + `Dispatch` byte door, lane #3 face A).

- `generated` Python embed floor = `crates/modukit-codegen/testdata/golden/modukit_embed.py`
  (enum mirrors + one ctypes prototype per verb across both rungs - 26 verbs
  today, 18 rung-0 + 8 `modukit_sup_*`; the rung-0 demo walks 16 of the 18;
  emitter
  `crates/modukit-codegen/src/py.rs`, D100 R2-A; proof chain:
  `examples/py/host_demo.py` + `scripts/demo-wave2-py.sh` (rung-0) and
  `examples/py/host_sup_demo.py` + `scripts/demo-wave2-py-sup.sh` (sup).
- `generated` JS embed bridge + facade = `crates/modukit-codegen/testdata/golden/
  `modukit_embed_bridge.rs` + `modukit_embed.js` (one napi forwarder per verb across
  both rungs over the dlopened C door + the CommonJS facade with enum/error mirrors -
  26 verbs today, 18 rung-0 + 8 `modukit_sup_*`; the rung-0 demo walks 16 of the 18,
  the python line's shape; emitter `crates/modukit-codegen/src/js.rs`, D102 R2-A; proof
  chain: `examples/js/pin_test.js` + `examples/js/host_demo.js` +
  `scripts/demo-wave2-js.sh` (rung-0) and `examples/js/host_sup_demo.js` +
  `scripts/demo-wave2-js-sup.sh` (sup)).
- `embed.rs` ops per verb-group: lifecycle `kernel.rs`; service call
  `kernel.rs`/`registry.rs`; bus `bus.rs` (`recv` = `Receiver::try_recv` + the
  embed queue table, `unsubscribe` = table removal + `Receiver` drop); clock
  `clock.rs`; introspection `introspect.rs`/`events.rs` (opaque codecs
  documented in `embed.rs`/`embed_codec.rs`); `modukit_embed_abi_version`
  returns the bookkeeping const `EMBED_ABI_VERSION` (`embed_abi.rs`); the C++
  proof chain: `examples/cpp/host_demo.cc` + `scripts/demo-stage4-m1.sh`.
Last verified: 2026-12-14 (Section A/F gate run; Section E last changed 2026-10-27)
by `scripts/check-capability-ledger.sh` (check.sh leg "capability-ledger").

## A. HostEmbedV1 embed verbs (26 rows = EMBED_VERBS)

| Capability | C | C++ | Rust | Python | JS |
|---|---|---|---|---|---|
| `modukit_embed_abi_version` | hand-written (c band) | generated | native | generated | generated |
| `modukit_install` | hand-written (c band) | generated | native | generated | generated |
| `modukit_uninstall` | hand-written (c band) | generated | native | generated | generated |
| `modukit_resolve` | hand-written (c band) | generated | native | generated | generated |
| `modukit_start` | hand-written (c band) | generated | native | generated | generated |
| `modukit_stop` | hand-written (c band) | generated | native | generated | generated |
| `modukit_state` | hand-written (c band) | generated | native | generated | generated |
| `modukit_service_call` | hand-written (c band) | generated | native | generated | generated |
| `modukit_bus_publish` | header | generated | native | generated | generated |
| `modukit_bus_subscribe` | header | generated | native | generated | generated |
| `modukit_bus_recv` | header | generated | native | generated | generated |
| `modukit_bus_unsubscribe` | header | generated | native | generated | generated |
| `modukit_clock_now` | header | generated | native | generated | generated |
| `modukit_clock_advance` | header | generated | native | generated | generated |
| `modukit_introspect_snapshot` | header | generated | native | generated | generated |
| `modukit_introspect_events` | header | generated | native | generated | generated |
| `modukit_sup_install` | header | generated | native | generated | generated |
| `modukit_sup_stop` | header | generated | native | generated | generated |
| `modukit_sup_state` | header | generated | native | generated | generated |
| `modukit_sup_step` | header | generated | native | generated | generated |
| `modukit_sup_dial` | header | generated | native | generated | generated |
| `modukit_sup_restart` | header | generated | native | generated | generated |
| `modukit_sup_uninstall` | header | generated | native | generated | generated |
| `modukit_sup_service_call` | header | generated | native | generated | generated |
| `modukit_embed_find_services` | hand-written (c band) | generated | native | generated | generated |
| `modukit_event_fd` | hand-written (c band) | generated | native | generated | generated |

## B. Bundle-side surface (contracts/modukit_bundle.h <-> abi::BundleAbiV1/HostAbiV1)

The generated C++ bundle face today is the service dispatch skeleton only
(golden cited above); entry-symbol and descriptor shims are hand-written by
the bundle author, so those rows are `planned` until an emitter ships them.
The Rust column here is the frozen v1 truth: `abi.rs` layout, consumed by
`executor.rs` handshake guards (`open_validated`/`validate`).

| Capability | C | C++ | Rust | Python | JS |
|---|---|---|---|---|---|
| `modukit_bundle_init` (entry symbol) | hand-written (c band) | planned | native | planned | planned |
| `abi_version` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `size` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `name` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `id` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `version` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `start` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `stop` (BundleAbiV1) | hand-written (c band) | planned | native | planned | planned |
| `size` (HostAbiV1 slot) | header | header | native | planned | planned |
| `user` (HostAbiV1 context) | header | header | native | planned | planned |
| `register_service` (HostAbiV1 slot) | hand-written (c band) | planned | native | planned | planned |
| `modukit_service_call_fn_t` (service-call slot) | header | generated | native | planned | planned |


## C. Bundle-side v2 door - HostAbiV2 slots (Stage-5 N1, D96 ruling 2/5)

The SECOND host table, negotiated by declared ABI major; the v1 tables in
section B stay frozen above (D87). Row keys mirror the `abi::HostAbiV2`
field names (`HOST2_ABI_FIELDS` in `embed_abi.rs`);
`scripts/check-capability-ledger.sh` requires one row per HOST2 field
(same existence-only rule as section A - the ordered layout truth lives in
the parity gate). Rust column: `abi.rs` table + `host_v2.rs` wiring over
the SAME in-process `Bus` (`bus.rs`). C++ `generated` =
`crates/modukit-codegen/testdata/golden/modukit_bundle.hpp` (one
forwarding method per mailbox slot, behind the declared major; `size`/`user`
are the guard's data, not verbs, so they read `header`). Proof chain:
`test-bundles/rs/busv2` + `crates/modukit-core/tests/abi_v2_door.rs` (rs band 2026-10-23); the C++ twin `test-bundles/cpp/cpp-busv2` rides the m1 leg (2026-11-24, onboarding deepening D2).

| Capability | C | C++ | Rust | Python | JS |
|---|---|---|---|---|---|
| `size` (HostAbiV2 slot) | header | header | native | planned | planned |
| `user` (HostAbiV2 context) | header | header | native | planned | planned |
| `register_service` (HostAbiV2 slot) | header | generated | native | planned | planned |
| `bus_publish` (HostAbiV2 verb) | header | generated | native | planned | planned |
| `bus_subscribe` (HostAbiV2 verb) | header | generated | native | planned | planned |
| `bus_recv` (HostAbiV2 verb) | header | generated | native | planned | planned |
| `bus_unsubscribe` (HostAbiV2 verb) | header | generated | native | planned | planned |
## D. Bundle-side v3 clock door - HostAbiV3 slots (Wave-2 T1, D99 R2/R3/R4)

The THIRD host table, negotiated by declared ABI major: the byte-identical
v2 prefix (section C) plus the two timer slots at the tail; the v1/v2 tables
stay frozen above (D87/D96). Row keys mirror the `abi::HostAbiV3` field
names (`HOST3_ABI_FIELDS` in `embed_abi.rs`);
`scripts/check-capability-ledger.sh` requires one row per HOST3 field
(same existence-only rule as sections A/C - the ordered layout truth lives
in the parity gate). Rust column: `abi.rs` table + `host_v3.rs` door
trampolines over the kernel's `Clock` (`clock.rs`), with the due bell
posted at the ONE due-funnel `wiring.rs::post_jobs` onto the per-bundle
topic `org.modukit.timer.<bundle-id>` (`gen` u64 LE ++ `token` u64 LE ++
`label` UTF-8, `LOSSY_RING` 64, late-join replay pinned) and the
authority-law token release at
stop/uninstall (`kernel.rs`). The seven prefix rows repeat here because
they are HostAbiV3's fields too - the C++ `generated` column rides the
same v2 trampolines. C++ `generated` =
`crates/modukit-codegen/testdata/golden/modukit_bundle.hpp` (one forwarding
method per parsed slot, the timer pair behind the v3 size guard; `size`/
`user` are the guard's data, not verbs, so they read `header`). Proof
chain: `test-bundles/rs/timerv3` +
`crates/modukit-core/tests/abi_v3_door.rs`.

| Capability | C | C++ | Rust | Python | JS |
|---|---|---|---|---|---|
| `size` (HostAbiV3 slot) | header | header | native | planned | planned |
| `user` (HostAbiV3 context) | header | header | native | planned | planned |
| `register_service` (HostAbiV3 slot) | header | generated | native | planned | planned |
| `bus_publish` (HostAbiV3 slot) | header | generated | native | planned | planned |
| `bus_subscribe` (HostAbiV3 slot) | header | generated | native | planned | planned |
| `bus_recv` (HostAbiV3 slot) | header | generated | native | planned | planned |
| `bus_unsubscribe` (HostAbiV3 slot) | header | generated | native | planned | planned |
| `timer_schedule` (HostAbiV3 verb) | header | generated | native | planned | planned |
| `clock_now` (HostAbiV3 verb) | header | generated | native | planned | planned |

## F. Bundle-side v4 runtime-context door (D115 rulings 1+2)

The FOURTH host table: the byte-identical v3 prefix plus one
`acquire_context` slot, and the kernel-owned context the bundle keeps from
`start` until `stop` returns (the one sanctioned exception to the
no-ambient-authority law, because the bundle asks for it by name). Row keys
mirror the `abi::HostAbiV4` field names (`HOST4_ABI_FIELDS` in
`embed_abi.rs`); `scripts/check-capability-ledger.sh` requires one row per
HOST4 field. Rust column: `host_v4.rs` trampolines over the kernel's
`Registry`/`Logger`/`ConfigAdmin`; the context's `register_service` takes
one tab-separated `key=value` properties text (numeric values ride as
integers, so `>=`/`<=` and the reserved `ranking` key work). The C++
`generated` column covers the table slots the v2 bundle face already emits;
the bundle-face generator now also emits the `acquire_context` forwarder and
the hand-written `Context` wrapper over `modukit_runtime_context_v1` (pinned
by the `cpp_emitter` unit test; D1/H1). Proof chain: `host_v4.rs` unit test
(fake executor: post-start log, properties registration, filter, config read,
id-addressed call, release at stop) plus the real door and exe cross column -
`test-bundles/rs/ctxv4` + `crates/modukit-core/tests/abi_v4_door.rs` +
`crates/modukit-core/tests/abi_v4_cross.rs` under the `abi-v4-door` leg.

| Capability | C | C++ | Rust | Python | JS |
|---|---|---|---|---|---|
| `size` (HostAbiV4 slot) | header | header | native | planned | planned |
| `user` (HostAbiV4 context) | header | header | native | planned | planned |
| `register_service` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `bus_publish` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `bus_subscribe` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `bus_recv` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `bus_unsubscribe` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `timer_schedule` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `clock_now` (HostAbiV4 slot) | header | generated | native | planned | planned |
| `acquire_context` (HostAbiV4 verb) | header | generated | native | planned | planned |

## E. Bundle wire v1 (D106)
The `exe` control-channel frame ledger (wave-2 bundle door, batch 1, plan
T1.4). Row names + decimal values mirror the "NAME = value" constant
table of `contracts/modukit_wire.h`; `scripts/check-capability-ledger.sh`
requires one row per E-scope wire.h constant both ways (name AND value);
`scripts/check-wire-parity.sh` pins every wire.h constant against the
`pub const` items of `crates/modukit-core/src/proc_wire.rs` and byte-diffs
the goldens shelf `contracts/golden/wire-v1/`. ROWS ARE NOT FRAMES:
16 rows (11 kinds + 3 FORWARD sub-ops + 2 HELLO cap bits) vs 14 emitted
frames - the caps pair rides the single HELLO_caps frame and START/STOP
are two frames of one EMPTY-payload grammar (plan T1.2 kills the count
ambiguity). `Rust(impl)` = the shipped framer + runner + executor pumps;
the `armed (batch 2/3)` cells named this volume's batches and flipped to
`generated` as the Python (batch 2) and Node (batch 3) skins landed -
never a red condition meanwhile (same duty as the `planned` token above).

> Section E token note (2026-10-30): Python/Node here are hand-written stdlib
> skins; `generated` in this section means the ledger-derived constants are
> mirrored from the wire source, not that the skin itself is code-generated.

| Name | Value | Grammar | Rust(impl) | Python | Node | Conformance |
|---|---|---|---|---|---|---|
| `MSG_HELLO` | 1 | u32 abi + pstr id + pstr version + pstr name + optional u32 caps tail | native | generated | generated | wire-parity leg |
| `MSG_START` | 2 | EMPTY payload (host -> child lifecycle start) | native | generated | generated | wire-parity leg |
| `MSG_STOP` | 3 | EMPTY payload (host -> child cooperative stop) | native | generated | generated | wire-parity leg |
| `MSG_ACK` | 4 | one i32 status (ack_payload, batch-0 twin) | native | generated | generated | wire-parity leg |
| `MSG_REGISTER` | 5 | pstr service_id + u8 count + pstr x count (pushed by child) | native | generated | generated | wire-parity leg |
| `MSG_CALL` | 6 | u32 seq + pstr method + u32 len + bytes | native | generated | generated | wire-parity leg |
| `MSG_RESULT` | 7 | u32 seq + i32 status (D27 codes) + u32 len + bytes | native | generated | generated | wire-parity leg |
| `MSG_DIAL` | 8 | one u64 delta_micros | native | generated | generated | wire-parity leg |
| `MSG_DUE` | 9 | i32 status + u64 fired_at_ns + u16 count + (u64 token + pstr job) x count | native | generated | generated | wire-parity leg |
| `MSG_FORWARD` | 10 | u8 op + pstr topic + i32 qos + u32 len + bytes (child -> host bus talker) | native | generated | generated | wire-parity leg |
| `MSG_DELIVER` | 11 | pstr topic + i32 qos + u32 len + bytes (host -> child fan-out) | native | generated | generated | wire-parity leg |
| `FWD_PUB` | 0 | FORWARD op: publish topic + qos + value | native | generated | generated | wire-parity leg |
| `FWD_SUB` | 1 | FORWARD op: subscribe (qos 0, empty value by convention) | native | generated | generated | wire-parity leg |
| `FWD_UNSUB` | 2 | FORWARD op: unsubscribe (child's last queue gone) | native | generated | generated | wire-parity leg |
| `HELLO_CAP_BUS_V2` | 1 | HELLO caps bit: bus talkers spoken to (D96 ruling 4) | native | generated | generated | wire-parity leg |
| `HELLO_CAP_TIMER_V2` | 2 | HELLO caps bit: timer bells cross the wall (D99 R5-A) | native | generated | generated | wire-parity leg |
