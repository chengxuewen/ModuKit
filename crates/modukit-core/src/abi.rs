//! The `dl` ABI v1 handshake surface (modules/04 §3), shared by the kernel
//! and bundle fixtures as one source of layout truth.
//!
//! Contract honored here: one exported entry symbol (`modukit_bundle_init`)
//! returning `*const BundleAbiV1`; version integer + struct size are checked
//! before any call; unknown ABI -> `FAILED` at `RESOLVING`, never a partial
//! start. The service call shape is message-shaped (method name + owned
//! bytes, 04 §2 / 01 §3 rule 3) — full contract codegen replaces these raw
//! fn-pointer shapes at M4; nothing beyond the handshake and one service
//! registration is frozen here (D23 fixture standing, D67 export freeze is
//! its own later trigger).

use std::ffi::{c_char, c_void};
use std::mem::size_of;

use crate::error::KernelError;
use crate::identity::ServiceId;

/// Host-side ABI major (04 §3: one integer compare is the whole negotiation).
pub const ABI_VERSION: u32 = 1;

/// Host-side ABI major v2 (D96 ruling 2): a bundle declaring this major is
/// handed the `HostAbiV2` table (the v1 prefix plus the four mailbox slots).
/// `ABI_VERSION` and every v1 line above stay byte-identical (D87 STABLE).
pub const ABI_VERSION_V2: u32 = 2;

/// Host-side ABI major v3 (D99 R2): a bundle declaring this major is
/// handed the `HostAbiV3` table (the v2 prefix byte-identical in front plus
/// the two timer slots at the tail). `ABI_VERSION`, `ABI_VERSION_V2` and
/// every v1/v2 line above stay byte-identical (D87/D96 STABLE precedent).
pub const ABI_VERSION_V3: u32 = 3;

/// The single exported entry symbol (04 §3 symbol discipline).
pub const ENTRY_SYMBOL: &[u8] = b"modukit_bundle_init\0";

/// `extern "C" fn() -> *const BundleAbiV1` — reads the descriptor, runs no
/// service logic.
pub type BundleInitFn = extern "C" fn() -> *const BundleAbiV1;

/// Activation: called once with the host context; non-zero = start failure
/// (03 §2 STARTING -> FAILED).
pub type BundleStartFn = unsafe extern "C" fn(host: *const HostAbiV1) -> i32;

/// Cooperative stop; must be idempotent-friendly (01 §3 rule 6).
pub type BundleStopFn = unsafe extern "C" fn() -> i32;

/// Message-shaped service call: method name + owned bytes in, bytes out.
/// Returns the number of bytes written to `output`, or a negative
/// bundle-side error code (D27 author code space stays the int channel).
pub type ServiceCallFn = unsafe extern "C" fn(
    method: *const c_char,
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_cap: usize,
) -> i32;

/// Host callback: register one service; returns the `RegistrationId` as a
/// monotonic `i64`, or negative on failure.
pub type RegisterServiceFn =
    unsafe extern "C" fn(user: *mut c_void, service_id: *const c_char, call: ServiceCallFn) -> i64;

/// The self-report descriptor (04 §3, D7 self-report tier). `size` is the
/// bundle's compiled `size_of` of this struct; the host checks
/// `abi_version` and `size` before calling anything.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BundleAbiV1 {
    pub abi_version: u32,
    pub size: u32,
    /// Human name (04 §3 shape).
    pub name: *const c_char,
    /// Canonical reverse-DNS id for the future cross-check (D7); not
    /// policed until M7.
    pub id: *const c_char,
    /// Bundle semver string (05 §1: independent of the ABI version).
    pub version: *const c_char,
    pub start: Option<BundleStartFn>,
    pub stop: Option<BundleStopFn>,
}

// SAFETY: the descriptor is read-only publication data; its C-string
// pointers target static bytes inside the owner's image, and the struct is
// only stored in `static` descriptors (fixture template standing, D23).
unsafe impl Sync for BundleAbiV1 {}

impl BundleAbiV1 {
    /// The exact compiled size a conforming bundle must report.
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<BundleAbiV1>() as u32
    }
}

/// The host table handed to `start` (CLAP `host_t` precedent). Valid only
/// for the duration of the call — bundles keep no ambient authority
/// (01 §3 rule 2).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HostAbiV1 {
    pub size: u32,
    /// Opaque kernel-side context, returned to the callbacks verbatim.
    pub user: *mut c_void,
    pub register_service: RegisterServiceFn,
}

impl HostAbiV1 {
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<HostAbiV1>() as u32
    }
}

/// A service provided over the ABI v1 call table (the `dl` local dispatch of
/// M4's generated dispatch enum, hand-shaped at v0 scale). Stored behind
/// `Arc<NativeService>` in the registry; consumers acquire it by type.
#[derive(Debug)]
pub struct NativeService {
    service_id: ServiceId,
    call: ServiceCallFn,
}

impl NativeService {
    #[must_use]
    pub const fn new(service_id: ServiceId, call: ServiceCallFn) -> Self {
        Self { service_id, call }
    }

    #[must_use]
    pub fn service_id(&self) -> &ServiceId {
        &self.service_id
    }

    /// Synchronous message-shaped call (D6): bytes in, owned bytes out.
    /// The output buffer is host-allocated with the default room
    /// `max(input, 64) + 64`; a bundle needing more returns a negative code,
    /// which surfaces as an error.
    ///
    /// # Errors
    ///
    /// `KernelError::ServiceCallFailed` for negative bundle codes and for
    /// a reported write larger than the buffer (the `-2` code).
    pub fn invoke(&self, method: &str, input: &[u8]) -> Result<Vec<u8>, KernelError> {
        self.invoke_with_room(method, input, 0)
    }

    /// `invoke` with the room the CALLER offered: the output buffer is
    /// `max(response_cap, input, 64) + 64` bytes (D114). A host that hands
    /// the door a large response buffer gets an answer of that size; the
    /// floor keeps the default `invoke` room for callers that offer none.
    ///
    /// # Errors
    ///
    /// `KernelError::ServiceCallFailed` for negative bundle codes and for
    /// a reported write larger than the buffer (the `-2` code).
    pub fn invoke_with_room(
        &self,
        method: &str,
        input: &[u8],
        response_cap: usize,
    ) -> Result<Vec<u8>, KernelError> {
        let mut method_z = method.as_bytes().to_vec();
        method_z.push(0);
        let cap = response_cap.max(input.len()).max(64) + 64;
        let mut output = vec![0u8; cap];
        // SAFETY: method_z is NUL-terminated and outlives the call; input
        // pointer is only read for `input_len` bytes (valid even when the
        // slice is empty: the callee contract says do not read at len 0).
        let written = unsafe {
            (self.call)(
                method_z.as_ptr().cast::<c_char>(),
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                cap,
            )
        };
        if written < 0 {
            return Err(KernelError::ServiceCallFailed { code: written });
        }
        let n =
            usize::try_from(written).map_err(|_| KernelError::ServiceCallFailed { code: -2 })?;
        if n > cap {
            return Err(KernelError::ServiceCallFailed { code: -2 });
        }
        output.truncate(n);
        Ok(output)
    }
}

/// Copy a NUL-terminated C string into a Rust `String`; `None` on null or
/// non-UTF-8 bytes (lossy not needed for fixtures).
pub(crate) fn cstr_to_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: caller guarantees a readable NUL-terminated byte string.
    let bytes = unsafe { std::ffi::CStr::from_ptr(ptr) };
    bytes.to_str().ok().map(str::to_string)
}

// --- Stage-5 N1 v2 door (D96 ruling 2): append-only surface below. --------

/// Mailbox verb (D96 ruling 5, mirroring the embed face `modukit_bus_publish`
/// exactly): broadcast, never blocks; returns 0 or a negated D51 code.
pub type BusPublishFn = unsafe extern "C" fn(
    user: *mut c_void,
    topic: *const c_char,
    qos: i32,
    value: *const u8,
    value_len: usize,
) -> i32;

/// Mailbox verb (mirrors `modukit_bus_subscribe`): answers the kernel-owned
/// queue id (positive) or a negated D51 code.
pub type BusSubscribeFn =
    unsafe extern "C" fn(user: *mut c_void, topic: *const c_char, out_queue_id: *mut i32) -> i32;

/// Mailbox verb (mirrors `modukit_bus_recv`): oldest buffered value into
/// caller memory; a too-small cap reports the need through `out_len` and
/// answers negated QUOTA_EXCEEDED, never a truncation.
pub type BusRecvFn = unsafe extern "C" fn(
    user: *mut c_void,
    queue_id: i32,
    out_value: *mut u8,
    value_cap: usize,
    out_len: *mut usize,
) -> i32;

/// Mailbox verb (mirrors `modukit_bus_unsubscribe`): releases the queue id;
/// a later recv on it answers negated NOT_FOUND.
pub type BusUnsubscribeFn = unsafe extern "C" fn(user: *mut c_void, queue_id: i32) -> i32;

/// The host table handed to a bundle that declared `ABI_VERSION_V2`
/// (D96 ruling 2: a SECOND table, negotiated by declared major; `HostAbiV1`
/// stays frozen). The three v1 fields keep their exact order and types so
/// the table doubles as a valid `HostAbiV1` prefix (offsets pinned by the
/// `abi_v2_door` layout test); a v2 bundle reads the four bus slots after
/// checking `size >= HostAbiV2::expected_size()`. Same borrowed-for-the-
/// `start`-call authority law as v1 (01 §3 rule 2).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HostAbiV2 {
    pub size: u32,
    /// Opaque kernel-side context, returned to the callbacks verbatim.
    pub user: *mut c_void,
    pub register_service: RegisterServiceFn,
    pub bus_publish: BusPublishFn,
    pub bus_subscribe: BusSubscribeFn,
    pub bus_recv: BusRecvFn,
    pub bus_unsubscribe: BusUnsubscribeFn,
}

impl HostAbiV2 {
    /// The exact compiled size a conforming v2 host must publish in `size`.
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<HostAbiV2>() as u32
    }

    // Sugar for Rust bundles only (D63: sugar lives bundle-side, never a
    // contract direction) - thin safe views over the table slots.

    /// Publish bytes on a topic (`qos` = the embed `modukit_qos` int).
    pub fn bus_publish(&self, topic: &std::ffi::CStr, qos: i32, value: &[u8]) -> i32 {
        // SAFETY: slots are kernel-published non-null on a v2 table; topic is
        // NUL-terminated; a zero-len slice is never dereferenced (callee rule).
        unsafe { (self.bus_publish)(self.user, topic.as_ptr(), qos, value.as_ptr(), value.len()) }
    }

    /// Subscribe to a topic; answers the queue id or a negated D51 code.
    pub fn bus_subscribe(&self, topic: &std::ffi::CStr) -> Result<i32, i32> {
        let mut queue_id = 0i32;
        // SAFETY: as above; `queue_id` is a live local for the out-param.
        let status = unsafe { (self.bus_subscribe)(self.user, topic.as_ptr(), &raw mut queue_id) };
        if status >= 0 { Ok(status) } else { Err(status) }
    }

    /// Receive the oldest buffered value into `buf`; `Err((code, need))`
    /// when the cap is too small (negated QUOTA_EXCEEDED, value NOT
    /// consumed) - the embed-face need-report through `out_len`.
    pub fn bus_recv(&self, queue_id: i32, buf: &mut [u8]) -> Result<usize, (i32, usize)> {
        let mut len = 0usize;
        // SAFETY: as above; `buf`/`len` are live locals for the out-params.
        let status = unsafe {
            (self.bus_recv)(
                self.user,
                queue_id,
                buf.as_mut_ptr(),
                buf.len(),
                &raw mut len,
            )
        };
        if status < 0 {
            Err((status, len))
        } else {
            Ok(len)
        }
    }

    /// Release a queue id.
    pub fn bus_unsubscribe(&self, queue_id: i32) -> i32 {
        // SAFETY: slot is kernel-published non-null on a v2 table.
        unsafe { (self.bus_unsubscribe)(self.user, queue_id) }
    }
}

// --- Wave-2 T1 v3 clock door (D99 R2): append-only surface below. -------

/// Timer verb (D99 R3-A, mirroring `Clock::timer` exactly): schedule one
/// absolute-deadline job; answers 0 or a negated D51 code and writes the
/// correlation token (`JobToken` mirror, clock.rs) through `out_token`.
/// The token never re-fires once the bundle stops: the kernel's register
/// release (D99 R4-A) is authority-law grammar kernel-side, not a verb.
pub type TimerScheduleFn = unsafe extern "C" fn(
    user: *mut c_void,
    deadline_ns: u64,
    job_label: *const c_char,
    out_token: *mut u64,
) -> i32;

/// Clock-read verb (D99 R1-B): the bundle's view of the kernel's one clock
/// (D20); mirrors the embed face `modukit_clock_now` shape (out-param i64,
/// status int channel). `Step`/`Sim` domains: the dial so far; `Real`:
/// monotonic nanos since host start.
pub type ClockNowFn = unsafe extern "C" fn(user: *mut c_void, out_now_ns: *mut i64) -> i32;

/// The host table handed to a bundle that declared `ABI_VERSION_V3`
/// (D99 R2: a THIRD table, negotiated by declared major; `HostAbiV1` and
/// `HostAbiV2` stay frozen). The seven v2 fields keep their exact order and
/// types so the table doubles as a valid `HostAbiV2` (and through it
/// `HostAbiV1`) prefix (offsets pinned by the `abi_v3_door` layout test);
/// a v3 bundle reads the two timer slots after checking
/// `size >= HostAbiV3::expected_size()`. Same borrowed-for-the-`start`-call
/// authority law as v1/v2 (01 §3 rule 2).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HostAbiV3 {
    pub size: u32,
    /// Opaque kernel-side context, returned to the callbacks verbatim.
    pub user: *mut c_void,
    pub register_service: RegisterServiceFn,
    pub bus_publish: BusPublishFn,
    pub bus_subscribe: BusSubscribeFn,
    pub bus_recv: BusRecvFn,
    pub bus_unsubscribe: BusUnsubscribeFn,
    pub timer_schedule: TimerScheduleFn,
    pub clock_now: ClockNowFn,
}

impl HostAbiV3 {
    /// The exact compiled size a conforming v3 host must publish in `size`.
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<HostAbiV3>() as u32
    }

    // Sugar for Rust bundles only (D63: sugar lives bundle-side, never a
    // contract direction) - thin safe views over the two new table slots;
    // the v2-prefix views stay on `HostAbiV2` (the prefix read is legal on
    // a v3 table by the repr(C) layout pinned in the door layout test).

    /// Schedule one absolute-deadline job (`deadline_ns` rides the same
    /// monotonic nanos as `clock_now`); answers the correlation token or a
    /// negated D51 code.
    pub fn timer_schedule(&self, deadline_ns: u64, label: &std::ffi::CStr) -> Result<u64, i32> {
        let mut token = 0u64;
        // SAFETY: slots are kernel-published non-null on a v3 table; label
        // is NUL-terminated; `token` is a live local for the out-param.
        let status = unsafe {
            (self.timer_schedule)(self.user, deadline_ns, label.as_ptr(), &raw mut token)
        };
        if status >= 0 { Ok(token) } else { Err(status) }
    }

    /// The kernel clock's current stamp (nanos, same domain as the
    /// deadlines accepted by `timer_schedule`).
    pub fn clock_now(&self) -> Result<i64, i32> {
        let mut now = 0i64;
        // SAFETY: as above; `now` is a live local for the out-param.
        let status = unsafe { (self.clock_now)(self.user, &raw mut now) };
        if status >= 0 { Ok(now) } else { Err(status) }
    }
}

// ---------------------------------------------------------------------------
// D115 ruling 1+2: the v4 runtime-context door (append-only below v3).

/// Host-side ABI major v4 (D115 ruling 1): a bundle declaring this major is
/// handed the `HostAbiV4` table (the byte-identical v3 prefix plus the
/// `acquire_context` slot). Every v1-v3 line above stays byte-identical.
pub const ABI_VERSION_V4: u32 = 4;

/// The runtime-context layout version (its own handshake: the context grows
/// without a host-table bump).
pub const RUNTIME_CONTEXT_VERSION: u32 = 1;

/// `acquire_context` slot: answers the kernel-owned context or NULL.
pub type AcquireContextFn = unsafe extern "C" fn(user: *mut c_void) -> *const RuntimeContextV1;

/// Context `log` slot (level 0..4, component and message NUL strings).
pub type ContextLogFn = unsafe extern "C" fn(
    user: *mut c_void,
    level: i32,
    component: *const c_char,
    message: *const c_char,
) -> i32;

/// Context `register_service` slot: `properties` is one tab-separated
/// `key=value` text (NULL/empty = none); numeric values ride as integers.
pub type ContextRegisterFn = unsafe extern "C" fn(
    user: *mut c_void,
    service_id: *const c_char,
    properties: *const c_char,
    call: ServiceCallFn,
) -> i32;

/// Context `find_services` slot (same grammar and line codec as the embed
/// verb; NULL out_buf = size query).
pub type ContextFindFn = unsafe extern "C" fn(
    user: *mut c_void,
    filter: *const c_char,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32;

/// Context `call` slot (id-addressed; response room follows `response_cap`,
/// D113/D114 semantics).
pub type ContextCallFn = unsafe extern "C" fn(
    user: *mut c_void,
    service_id: *const c_char,
    method: *const c_char,
    input: *const u8,
    input_len: usize,
    response: *mut u8,
    response_cap: usize,
) -> i32;

/// Context `get_config` slot: bytes written or NOT_FOUND; NULL out_buf =
/// size query.
pub type ContextGetConfigFn = unsafe extern "C" fn(
    user: *mut c_void,
    key: *const c_char,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32;

/// The runtime-context v1 table a v4 bundle acquires at `start` (D115
/// ruling 1). Kernel-owned; valid from `start` until `stop` returns - the
/// one sanctioned exception to the no-ambient-authority law, because the
/// bundle asks for it by name.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RuntimeContextV1 {
    pub abi_version: u32,
    pub size: u32,
    /// Kernel-owned token, passed back to every slot verbatim.
    pub user: *mut c_void,
    pub log: ContextLogFn,
    pub register_service: ContextRegisterFn,
    pub find_services: ContextFindFn,
    pub call: ContextCallFn,
    pub get_config: ContextGetConfigFn,
}

impl RuntimeContextV1 {
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<RuntimeContextV1>() as u32
    }
}

/// HostAbiV4 - the v4 table (D115 ruling 1). The nine v3 fields keep their
/// exact order and types, so the table doubles as a valid v3 (and through
/// it v2/v1) prefix.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HostAbiV4 {
    pub size: u32,
    pub user: *mut c_void,
    pub register_service: RegisterServiceFn,
    pub bus_publish: BusPublishFn,
    pub bus_subscribe: BusSubscribeFn,
    pub bus_recv: BusRecvFn,
    pub bus_unsubscribe: BusUnsubscribeFn,
    pub timer_schedule: TimerScheduleFn,
    pub clock_now: ClockNowFn,
    pub acquire_context: AcquireContextFn,
}

impl HostAbiV4 {
    #[must_use]
    pub const fn expected_size() -> u32 {
        size_of::<HostAbiV4>() as u32
    }
}
