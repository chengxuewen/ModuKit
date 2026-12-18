//! The HostEmbedV1 embed face: the Rust implementation of every contract
//! verb declared in `contracts/modukit_embed.h` (the header IS the
//! contract, ruling C++-3). The verb list stays pinned to the mirror by
//! `scripts/check-embed-parity.sh`; the generated C++ wrapper
//! (`modukit_embed.hpp`) forwards its methods to the free symbols below.
//!
//! DESIGN DECISIONS (settled here — the contract absorbed the full header
//! verb face, 26 verbs today across both rungs; no header amendment was
//! needed):
//!
//! 1. ONE AMBIENT KERNEL FOR THIS (DL) RUNG. The contract carries no handle
//!    parameter and no create/destroy verbs (the wrapper's RAII note
//!    points a D83 tail-add as where ownership would grow), so the face
//!    binds ONE process-global kernel built by `Kernel::new()` — the
//!    standard in-process posture: real-clock domain + `DlopenExecutor`.
//!    Everything the verbs need is process-global by construction: the
//!    kernel, the bundle-id string table, the bus subscription table.
//! 2. THE BIG LOCK. `Kernel` is `!Send + !Sync` (measured by compile
//!    probe: the `Box<dyn Executor>` field, a trait without a `Send`
//!    bound). The ambient wraps it in a newtype carrying a minimal
//!    `unsafe impl Send` — justified because it is ONLY ever built here
//!    from `Kernel::new()`, whose executor is `DlopenExecutor`: a
//!    stateless unit, every other field `Arc`/`Mutex`-guarded. All verbs
//!    serialize through one outer Mutex (year-1 single-writer
//!    discipline, the posture the introspect trio documents). shortcut: a
//!    bundle calling back into these verbs from inside its `start`/`stop`
//!    would self-deadlock — the D6 sync boundary forbids host callbacks
//!    there; revisit with the M2 dial-verb tail-add.
//! 3. OWNERSHIP (the header's `modukit_install` comment): `out_plugin_id`
//!    rides a leaked process-lifetime string table — the bytes are
//!    kernel-owned and outlive "valid until uninstall" as a superset; the
//!    caller copies and never frees. Re-installing the same id returns
//!    the same stable pointer.
//! 4. ERROR CHANNEL: 0 (or the byte count) on success, a NEGATED D51 slot
//!    on failure. Names come from the existing `KernelError::code()`
//!    mapping, numbers from the header enum transcribed verbatim
//!    (`embed_codec::d51_number` — nothing re-derived). The header pins
//!    two overrides where kernel-side prose disagrees: deferred-QoS
//!    subscribe answers DEFERRAL_DECLINED(26) (not `BusError::code()`'s
//!    CONTRACT_VIOLATION) and the Real-domain dial answers
//!    CLOCK_DIAL_REFUSED(27), never a silent no-op. `codec::guard()` is
//!    the panic wall: a Rust panic NEVER unwinds into C (the repo's
//!    first C symbol with Rust behind it — no catch_unwind precedent
//!    existed to copy, so the discipline lands here; a caught panic
//!    answers CONTRACT_VIOLATION(10)).
//! 5. OPAQUE CODECS (the header fixes shapes only; the wrapper + demo are
//!    the pinning consumers — documented in `embed_codec.rs`): snapshot =
//!    UTF-8 TAB-separated lines, section-ordered (bundle/service/topic/
//!    edge, each sorted, then one counters line); events = little-endian
//!    self-delimiting records mirroring the `modukit_event` struct
//!    field-for-field. NULL buffer = size query through `*out_len` on
//!    every byte-out verb.
//! 6. NO VTABLE, NO ACCESSOR: the header declares only the free verbs.
//!    The old `modukit_host_embed_v1` bookkeeping struct was deleted by
//!    D115 - a declared surface with no access verb teaches a capability
//!    that does not exist. Embedding consumers call the free symbols; a
//!    host owns one ambient kernel per rung (D115 ruling 4 as clarified:
//!    the dl rung's kernel lives here, the exe rung's in `embed_sup.rs`).
//! 7. SERVICE LOOKUP (D113, 2026-12-14): `service_call` addresses the
//!    canonical id the caller named through the registry's by-id acquire
//!    (`acquire_by_service_id`), so several native providers may be live at
//!    once and each is reachable. Until D113 the door composed the
//!    type-keyed `acquire::<NativeService>()` (top-ranked of its type) with
//!    an id match, and answered NOT_FOUND for every non-top-ranked id.

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use crate::abi::NativeService;
use crate::bus::{BusError, Receiver as BusReceiver};
use crate::clock::ClockDomain;
use crate::embed_abi::EMBED_ABI_VERSION;
use crate::embed_codec::{self as codec, bytes_arg, copy_out, cstr_arg, queue_out_len};
use crate::error::KernelError;
use crate::identity::{BundleId, ServiceId, TopicId};
use crate::introspect::Snapshot;
use crate::kernel::Kernel;
use crate::manifest::Manifest;

/// The ambient kernel newtype — the wrapper exists only because
/// `Box<dyn Executor>` makes `Kernel` `!Send` (design decision 2).
struct Ambient(Kernel);

// SAFETY: `Ambient` is constructed exactly once, here, exclusively from
// `Kernel::new()` — whose executor is `DlopenExecutor`, a stateless unit
// type. Every other `Kernel` field is `Send` by construction (Arc/Mutex
// guarded), and the outer Mutex serializes all access, so no two threads
// ever hold the kernel at once.
unsafe impl Send for Ambient {}

static KERNEL: OnceLock<Mutex<Ambient>> = OnceLock::new();

fn ambient() -> MutexGuard<'static, Ambient> {
    KERNEL
        .get_or_init(|| Mutex::new(Ambient(Kernel::new())))
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// H8/R4-6: every verb that initializes or uses the ambient kernel refuses
/// with CONFIG_INVALID when its persisted config root failed to load.
fn ambient_ready() -> Result<MutexGuard<'static, Ambient>, i32> {
    let k = ambient();
    config_gate(&k.0)?;
    Ok(k)
}

pub(crate) fn config_gate(kernel: &Kernel) -> Result<(), i32> {
    if kernel.config_error().is_some() {
        return Err(codec::NEG_CONFIG_INVALID);
    }
    Ok(())
}

/// Kernel-owned static string storage behind `out_plugin_id` (decision 3).
static BUNDLE_IDS: LazyLock<Mutex<HashMap<String, &'static CStr>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn registered_id(id: &str) -> Option<&'static CStr> {
    let mut table = BUNDLE_IDS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(seen) = table.get(id) {
        return Some(seen);
    }
    let leaked: &'static CString = Box::leak(Box::new(CString::new(id.replace('\0', "")).ok()?));
    table.insert(id.to_string(), leaked.as_c_str());
    Some(leaked.as_c_str())
}

struct BusQueue {
    rx: BusReceiver,
    /// Oldest buffered value popped by a size query (NULL `out_value`)
    /// and restored here — a probe NEVER consumes; the next copy-out
    /// sees the same value first.
    pending: Option<Vec<u8>>,
}

static BUS_QUEUES: LazyLock<Mutex<HashMap<i32, BusQueue>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static NEXT_QUEUE: AtomicI32 = AtomicI32::new(1);

/// Shared plumbing of resolve/start/stop/uninstall: id borrow + big lock +
/// kernel door + negated-D51 channel.
pub(crate) fn lifecycle_move(
    id: *const c_char,
    door: impl FnOnce(&Kernel, &BundleId) -> Result<(), KernelError>,
) -> i32 {
    let Some(s) = cstr_arg(id) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let k = match ambient_ready() {
        Ok(k) => k,
        Err(code) => return code,
    };
    let result = door(&k.0, &BundleId::new(s.to_string()));
    // S3-1b: lifecycle mutations feed the dependency monitor - drain at the
    // verb tail (outside the kernel locks; the depth guard bounds the
    // nested drains a dep_lost -> stop -> drain chain produces).
    k.0.dm_drain();
    match result {
        Ok(()) => 0,
        Err(err) => codec::neg_kernel(&err),
    }
}

#[unsafe(no_mangle)]
/// Embed handshake probe: answers `MODUKIT_EMBED_ABI_VERSION`.
pub extern "C" fn modukit_embed_abi_version() -> i32 {
    i32::try_from(EMBED_ABI_VERSION).unwrap_or(1)
}

#[unsafe(no_mangle)]
/// install (UNINSTALLED -> INSTALLED): manifest-v0 TOML in, canonical id
/// out. Parse failure and missing artifact both leave MANIFEST_INVALID(1)
/// on the channel; the swap door answers its D80 deferral.
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_install(
    manifest_toml: *const c_char,
    out_plugin_id: *mut *const c_char,
) -> i32 {
    codec::guard(|| {
        let (Some(toml), false) = (cstr_arg(manifest_toml), out_plugin_id.is_null()) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        let manifest = match Manifest::from_toml_str(toml) {
            Ok(m) => m,
            Err(err) => return -codec::d51_number(err.code()),
        };
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let id = match k.0.install(manifest) {
            Ok(id) => id,
            Err(err) => return codec::neg_kernel(&err),
        };
        // S3-1b: the install declared this bundle's watched dependencies.
        k.0.dm_drain();
        match registered_id(id.as_str()) {
            Some(c) => {
                // SAFETY: `out_plugin_id` checked non-null above.
                unsafe { *out_plugin_id = c.as_ptr() };
                0
            }
            None => codec::NEG_SCHEMA_INVALID,
        }
    })
}

#[unsafe(no_mangle)]
/// uninstall (any -> UNINSTALLED; drops the bundle's registrations).
pub extern "C" fn modukit_uninstall(id: *const c_char) -> i32 {
    codec::guard(|| lifecycle_move(id, |k, pid| k.uninstall(pid)))
}

#[unsafe(no_mangle)]
/// resolve (INSTALLED -> RESOLVING -> STARTING|FAILED): contract/link/
/// placement guards, then the dl handshake; failures park FAILED.
pub extern "C" fn modukit_resolve(id: *const c_char) -> i32 {
    codec::guard(|| lifecycle_move(id, |k, pid| k.resolve(pid)))
}

#[unsafe(no_mangle)]
/// start (STARTING -> ACTIVE|FAILED): the bundle's own `start()`.
pub extern "C" fn modukit_start(id: *const c_char) -> i32 {
    codec::guard(|| lifecycle_move(id, |k, pid| k.start(pid)))
}

#[unsafe(no_mangle)]
/// stop (ACTIVE -> STOPPING -> RESOLVED|FAILED): cooperative drain.
pub extern "C" fn modukit_stop(id: *const c_char) -> i32 {
    codec::guard(|| lifecycle_move(id, |k, pid| k.stop(pid)))
}

#[unsafe(no_mangle)]
/// state: answers one `modukit_bundle_state` number through `out_state`.
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_state(id: *const c_char, out_state: *mut i32) -> i32 {
    codec::guard(|| {
        if out_state.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let Some(s) = cstr_arg(id) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        match k.0.state(&BundleId::new(s.to_string())) {
            Ok(state) => {
                // SAFETY: `out_state` checked non-null above.
                unsafe { *out_state = codec::state_number(state) };
                0
            }
            Err(err) => codec::neg_kernel(&err),
        }
    })
}

#[unsafe(no_mangle)]
/// The synchronous message-shaped call door: bytes in, bytes out; answers
/// the response byte count or a negative D51 code. The cap is
/// fail-rather-than-truncate; a bundle-side failure surfaces as
/// SERVICE_CALL_FAILED(25) — the D27 two-code-space rule keeps the
/// bundle's own int out of the kernel channel (it lives in the prose).
pub extern "C" fn modukit_service_call(
    service_id: *const c_char,
    method: *const c_char,
    input: *const u8,
    input_len: usize,
    response: *mut u8,
    response_cap: usize,
) -> i32 {
    codec::guard(|| {
        let (Some(sid), Some(method), Some(bytes)) = (
            cstr_arg(service_id),
            cstr_arg(method),
            bytes_arg(input, input_len),
        ) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        if response.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let registry = k.0.registry();
        // D113: address by the canonical id the caller named. Several native
        // services may be live at once; each id reaches its own service.
        let Some(svc) =
            registry.acquire_by_service_id::<NativeService>(&ServiceId::new(sid.to_string()))
        else {
            return codec::NEG_NOT_FOUND;
        };
        let answer = match svc.invoke_with_room(method, bytes, response_cap) {
            // This door has no out_len channel: copy_out with a NULL size
            // slot answers the byte count / QUOTA_EXCEEDED (decision 4).
            Ok(reply) => copy_out(&reply, response, response_cap, std::ptr::null_mut()),
            Err(err) => codec::neg_kernel(&err),
        };
        if registry.release(&svc).is_err() {
            return codec::NEG_KERNEL_BUG;
        }
        answer
    })
}

#[unsafe(no_mangle)]
/// bus publish: broadcast, never blocks the caller (a slow subscriber
/// sheds its own oldest value). `qos` is the header's `modukit_qos` int;
/// ungrammatical topic ids are refused at this parse door (M7 validator).
pub extern "C" fn modukit_bus_publish(
    topic: *const c_char,
    qos: i32,
    value: *const u8,
    value_len: usize,
) -> i32 {
    codec::guard(|| {
        let (Some(name), Some(q), Some(bytes)) = (
            cstr_arg(topic),
            codec::qos_from_i32(qos),
            bytes_arg(value, value_len),
        ) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        let Ok(tid) = TopicId::try_new(name.to_string()) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        // D108: once the exe rung is active, its supervisor kernel owns the
        // host bus and the parent-push hook. Otherwise the ambient in-process
        // kernel stays the host bus.
        if let Some(rc) = crate::embed_sup::publish_if_active(&tid, q, bytes) {
            return rc;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        k.0.bus().publish(&tid, q, bytes.to_vec());
        0
    })
}

#[unsafe(no_mangle)]
/// bus subscribe: topic-scoped subscription, answers the kernel-owned
/// queue id. A deferred QoS (KEEP_ALL/BOUNDED) refuses
/// DEFERRAL_DECLINED(26) — the header's pinned override of
/// `BusError::code()`.
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_bus_subscribe(topic: *const c_char, out_queue_id: *mut i32) -> i32 {
    codec::guard(|| {
        let (Some(name), false) = (cstr_arg(topic), out_queue_id.is_null()) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        let Ok(tid) = TopicId::try_new(name.to_string()) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        // D3/H5: subscribe follows the same active-rung selector as publish
        // (sticky latch); recv/unsubscribe stay queue-id lookups.
        let subscribed = match crate::embed_sup::subscribe_if_active(&tid) {
            Some(result) => result,
            None => match ambient_ready() {
                Ok(k) => k.0.bus().subscribe(&tid),
                Err(code) => return code,
            },
        };
        let rx = match subscribed {
            Ok(rx) => rx,
            Err(BusError::Deferred { .. }) => return codec::NEG_DEFERRAL_DECLINED,
        };
        let id = NEXT_QUEUE.fetch_add(1, Ordering::Relaxed);
        if id <= 0 {
            return codec::NEG_QUOTA_EXCEEDED;
        }
        BUS_QUEUES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, BusQueue { rx, pending: None });
        // SAFETY: `out_queue_id` checked non-null above.
        unsafe { *out_queue_id = id };
        id
    })
}

#[unsafe(no_mangle)]
/// bus receive: oldest buffered value into caller memory with the
/// header's cap discipline. NULL `out_value` is the size query and does
/// NOT consume; an empty queue answers 0 with `*out_len = 0`; a bad
/// queue id is negative.
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_bus_recv(
    queue_id: i32,
    out_value: *mut u8,
    value_cap: usize,
    out_len: *mut usize,
) -> i32 {
    codec::guard(|| {
        if out_len.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let mut table = BUS_QUEUES.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(queue) = table.get_mut(&queue_id) else {
            return codec::NEG_NOT_FOUND;
        };
        let value = match queue.pending.take() {
            Some(v) => v,
            None => match queue.rx.try_recv() {
                Some(v) => v,
                None => {
                    queue_out_len(out_len, 0);
                    return 0;
                }
            },
        };
        let len = value.len();
        let Some(n) = i32::try_from(len).ok() else {
            queue.pending = Some(value);
            return codec::NEG_QUOTA_EXCEEDED;
        };
        if out_value.is_null() || len > value_cap {
            // Probe or too-small cap: the value goes back untouched.
            queue.pending = Some(value);
            queue_out_len(out_len, len);
            return if out_value.is_null() {
                n
            } else {
                codec::NEG_QUOTA_EXCEEDED
            };
        }
        // SAFETY: non-null `out_value` with cap >= len (branch above).
        unsafe { std::slice::from_raw_parts_mut(out_value, len) }.copy_from_slice(&value);
        queue_out_len(out_len, len);
        n
    })
}

#[unsafe(no_mangle)]
/// bus unsubscribe: releases the queue id (recv answers NOT_FOUND after).
pub extern "C" fn modukit_bus_unsubscribe(queue_id: i32) -> i32 {
    codec::guard(|| {
        let removed = BUS_QUEUES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&queue_id);
        if removed.is_some() {
            0
        } else {
            codec::NEG_NOT_FOUND
        }
    })
}

#[unsafe(no_mangle)]
/// clock now: the unified-clock stamp in nanoseconds (D20 water source).
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_clock_now(out_now_ns: *mut i64) -> i32 {
    codec::guard(|| {
        if out_now_ns.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let raw = k.0.clock().now().raw();
        // SAFETY: `out_now_ns` checked non-null above.
        unsafe { *out_now_ns = i64::try_from(raw).unwrap_or(i64::MAX) };
        0
    })
}

#[unsafe(no_mangle)]
/// clock advance: the dial exists on Sim/Step domains ONLY. The ambient
/// kernel boots the Real posture (decision 1), so this face answers
/// CLOCK_DIAL_REFUSED(27) — the header's "never a silent no-op" pin. A
/// dial-carrying ambient domain is a D83 tail-add for a later lane.
pub extern "C" fn modukit_clock_advance(delta_ns: i64) -> i32 {
    codec::guard(|| {
        if delta_ns < 0 {
            return codec::NEG_SCHEMA_INVALID;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        if k.0.clock().domain() == ClockDomain::Real {
            return codec::NEG_CLOCK_DIAL_REFUSED;
        }
        k.0.advance_clock(Duration::from_nanos(delta_ns as u64));
        0
    })
}

#[unsafe(no_mangle)]
/// introspect snapshot: the `org.modukit.snapshot` object-table cut in
/// the documented line codec (decision 5). NULL buffer = size query.
pub extern "C" fn modukit_introspect_snapshot(
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32 {
    codec::guard(|| {
        if out_len.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let Some(snap) = k.0.registry().acquire::<Snapshot>() else {
            return codec::NEG_KERNEL_BUG;
        };
        let bytes = codec::render_snapshot(&snap.all());
        if k.0.registry().release(&snap).is_err() {
            return codec::NEG_KERNEL_BUG;
        }
        copy_out(&bytes, out_buf, buf_cap, out_len)
    })
}

#[unsafe(no_mangle)]
/// introspect events: resumable merged-ring read — records with
/// `seq > since_seq`, whole records only up to `buf_cap` (the cursor
/// advances past exactly what was copied); negative code on a cursor
/// pointing past the ring's end. NULL buffer = size query (cursor held).
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: the contract pins these signatures (C declarations, no Rust unsafe); every deref is null-checked.
pub extern "C" fn modukit_introspect_events(
    since_seq: u64,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
    out_seq: *mut u64,
) -> i32 {
    codec::guard(|| {
        if out_len.is_null() || out_seq.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let obs = k.0.observatory();
        if since_seq > obs.last_seq() {
            return codec::NEG_EPOCH_EXPIRED;
        }
        let tail = obs.tail(since_seq);
        let (bytes, last_seq) =
            codec::encode_events(&tail.events, buf_cap, since_seq, out_buf.is_null());
        // SAFETY: both out pointers checked non-null above.
        unsafe { *out_seq = last_seq };
        copy_out(&bytes, out_buf, buf_cap, out_len)
    })
}

#[unsafe(no_mangle)]
/// The event-notify descriptor (D115 ruling 3): a socket pair the kernel
/// writes one byte to per emit; the host polls the returned fd and drains
/// events through `modukit_introspect_events`. The host side is leaked on
/// purpose (kernel-owned for the process lifetime, the same posture as the
/// bundle-id string table); repeated calls answer the same descriptor.
pub extern "C" fn modukit_event_fd() -> i32 {
    codec::guard(|| {
        #[cfg(unix)]
        {
            static HOST_FD: Mutex<Option<i32>> = Mutex::new(None);
            let mut slot = HOST_FD.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(fd) = *slot {
                return fd;
            }
            let k = match ambient_ready() {
                Ok(k) => k,
                Err(code) => return code,
            };
            let (kernel_side, host_side) = match std::os::unix::net::UnixStream::pair() {
                Ok(pair) => pair,
                Err(_) => return -10, // CONTRACT_VIOLATION: no descriptor on this box
            };
            if kernel_side.set_nonblocking(true).is_err() {
                return -10;
            }
            let poke_side = std::sync::Arc::new(kernel_side);
            k.0.obs.attach_notify(std::sync::Arc::new(move || {
                use std::io::Write as _;
                // Non-blocking: a full socket means the host has not drained
                // yet, and one pending byte is as good as many.
                let _ = (&*poke_side).write(&[1u8]);
            }));
            use std::os::fd::IntoRawFd as _;
            let fd = host_side.into_raw_fd();
            *slot = Some(fd);
            fd
        }
        #[cfg(not(unix))]
        {
            -10 // CONTRACT_VIOLATION: the notify descriptor is Unix-only (D115)
        }
    })
}

#[unsafe(no_mangle)]
/// Property-filter query (bundle-management-plan S1, D83 tail-add): parse an
/// RFC1960-subset filter and serialize the matching registrations (best-first)
/// in the line codec. NULL buffer = size query. A malformed filter returns
/// `NEG_SCHEMA_INVALID`; an undeclared property simply yields an empty result.
#[allow(clippy::not_unsafe_ptr_arg_deref)] // FFI: contract-pinned signature; every deref is null-checked.
pub extern "C" fn modukit_embed_find_services(
    filter: *const c_char,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32 {
    codec::guard(|| {
        if out_len.is_null() {
            return codec::NEG_SCHEMA_INVALID;
        }
        let Some(filter_str) = cstr_arg(filter) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        let k = match ambient_ready() {
            Ok(k) => k,
            Err(code) => return code,
        };
        let hits = match k.0.registry().find(filter_str) {
            Ok(hits) => hits,
            Err(_) => return codec::NEG_SCHEMA_INVALID,
        };
        let bytes = codec::render_find(&hits);
        copy_out(&bytes, out_buf, buf_cap, out_len)
    })
}

#[cfg(test)]
#[path = "embed_tests.rs"]
mod tests;
