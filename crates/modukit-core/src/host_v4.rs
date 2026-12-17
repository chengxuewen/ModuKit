//! The D115 ruling 1+2 v4 runtime-context door: the byte-identical v3
//! prefix plus one `acquire_context` slot, and the kernel-owned context the
//! bundle may keep from `start` until `stop` returns.
//!
//! The context is the ONE sanctioned exception to the no-ambient-authority
//! law (01 §3 rule 2): the bundle explicitly asks for it by name, and the
//! kernel owns the box, releasing it at stop/uninstall. Every slot answers
//! the negated-D51 int channel; the context has its own layout version so
//! it can grow without a host-table bump.
//!
//! Deadlock posture: the context holds `Registry`, `Logger` and
//! `ConfigAdmin` handles (their own internal locks), never the ambient
//! kernel mutex. A bundle calling `call` from inside its own service body
//! therefore cannot deadlock on the big lock; self-recursion is bounded by
//! a thread-local depth guard instead.

use std::ffi::{c_char, c_void};
use std::sync::{Arc, Mutex, PoisonError};

use crate::abi::{
    AcquireContextFn, BusPublishFn, BusRecvFn, BusSubscribeFn, BusUnsubscribeFn, ClockNowFn,
    HostAbiV1, HostAbiV4, RUNTIME_CONTEXT_VERSION, RegisterServiceFn, RuntimeContextV1,
    TimerScheduleFn,
};
use crate::bus::Bus;
use crate::clock::Clock;
use crate::embed_codec as codec;
use crate::error::KernelError;
use crate::executor::LoadedPlugin;
use crate::host_v2::{
    V2Context, trampoline_bus_publish, trampoline_bus_recv, trampoline_bus_subscribe,
    trampoline_bus_unsubscribe, trampoline_register_service, v3_context,
};
use crate::host_v3::{trampoline_clock_now, trampoline_timer_schedule};
use crate::identity::{BundleId, ServiceId};
use crate::logger::LogLevel;
use crate::registry::{Properties, PropertyValue, RegistrationId, Registry};

/// D51 CONTRACT_VIOLATION as the verb channel (no dedicated codec const).
const NEG_CONTRACT_VIOLATION: i32 = -10;

/// Recursion bound for `context.call` (a service body calling a service is
/// legal; an unbounded self-call cycle is a stack overflow, so the door
/// refuses past this depth with CONTRACT_VIOLATION).
const CALL_DEPTH_MAX: u32 = 16;

thread_local! {
    static CALL_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The kernel-owned runtime context behind `acquire_context`.
pub(crate) struct RuntimeContext {
    table: RuntimeContextV1,
    registry: Registry,
    logger: Arc<crate::logger::Logger>,
    config: crate::config::ConfigAdmin,
    bundle: BundleId,
    registrations: Mutex<Vec<RegistrationId>>,
}

// SAFETY: the context holds `Arc`/`Mutex`-guarded handles plus a plain
// `BundleId`; the embedded `table` carries raw pointers that are only ever
// used as the bundle-side view of this very allocation.
unsafe impl Send for RuntimeContext {}

impl RuntimeContext {
    pub(crate) fn new(
        registry: Registry,
        logger: Arc<crate::logger::Logger>,
        config: crate::config::ConfigAdmin,
        bundle: BundleId,
    ) -> Box<Self> {
        let mut boxed = Box::new(Self {
            table: RuntimeContextV1 {
                abi_version: RUNTIME_CONTEXT_VERSION,
                size: RuntimeContextV1::expected_size(),
                user: std::ptr::null_mut(),
                log: trampoline_ctx_log,
                register_service: trampoline_ctx_register,
                find_services: trampoline_ctx_find,
                call: trampoline_ctx_call,
                get_config: trampoline_ctx_get_config,
            },
            registry,
            logger,
            config,
            bundle,
            registrations: Mutex::new(Vec::new()),
        });
        // The token is this allocation; it stays valid while the kernel
        // keeps the box (Box address is stable across HashMap moves).
        boxed.table.user = (&raw mut *boxed).cast::<c_void>();
        boxed
    }

    /// Drain this context's registrations (stop/uninstall cleanup).
    pub(crate) fn take_registrations(&self) -> Vec<RegistrationId> {
        std::mem::take(
            &mut *self
                .registrations
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }
}

fn context<'a>(user: *mut c_void) -> Option<&'a RuntimeContext> {
    // SAFETY: the kernel only ever passes its own context token here.
    unsafe { user.cast::<RuntimeContext>().as_ref() }
}

/// `acquire_context`: answer the kernel-owned context (never NULL on a real
/// v4 host - the table only exists when a context does).
pub(crate) unsafe extern "C" fn trampoline_acquire_context(
    user: *mut c_void,
) -> *const RuntimeContextV1 {
    // SAFETY: the kernel only ever passes its own V2Context token here for
    // the v4 table; the stored context table pointer lives in the kernel's
    // boxed RuntimeContext from start until stop.
    let Some(ctx) = (unsafe { user.cast::<V2Context>().as_ref() }) else {
        return std::ptr::null();
    };
    ctx.v4_context.unwrap_or(std::ptr::null())
}

/// `log` slot: one record into the kernel ring.
pub(crate) unsafe extern "C" fn trampoline_ctx_log(
    user: *mut c_void,
    level: i32,
    component: *const c_char,
    message: *const c_char,
) -> i32 {
    let Some(ctx) = context(user) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let level = match level {
        0 => Some(LogLevel::Trace),
        1 => Some(LogLevel::Debug),
        2 => Some(LogLevel::Info),
        3 => Some(LogLevel::Warn),
        4 => Some(LogLevel::Error),
        _ => None,
    };
    let Some(level) = level else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let (Some(component), Some(message)) = (codec::cstr_arg(component), codec::cstr_arg(message))
    else {
        return codec::NEG_SCHEMA_INVALID;
    };
    ctx.logger.log(level, component, message, Vec::new());
    0
}

/// `register_service` slot: properties ride one tab-separated `key=value`
/// text; numeric values become integers so comparison filters and the
/// reserved `ranking` key work. The kernel owns the registration and
/// releases it at stop/uninstall.
pub(crate) unsafe extern "C" fn trampoline_ctx_register(
    user: *mut c_void,
    service_id: *const c_char,
    properties: *const c_char,
    call: crate::abi::ServiceCallFn,
) -> i32 {
    let Some(ctx) = context(user) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let Some(sid) = codec::cstr_arg(service_id) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    if sid.is_empty() {
        return codec::NEG_SCHEMA_INVALID;
    }
    let mut props = Properties::new();
    props.insert("service.id", PropertyValue::Str(sid.to_string()));
    if !properties.is_null() {
        let Some(text) = codec::cstr_arg(properties) else {
            return codec::NEG_SCHEMA_INVALID;
        };
        for pair in text.split('\t') {
            if pair.is_empty() {
                continue;
            }
            let Some((key, value)) = pair.split_once('=') else {
                return codec::NEG_SCHEMA_INVALID;
            };
            if key.is_empty() || key == "service.id" {
                return codec::NEG_SCHEMA_INVALID;
            }
            let inserted = match value.parse::<i64>() {
                Ok(n) => props.insert(key, PropertyValue::Int(n)),
                Err(_) => props.insert(key, PropertyValue::Str(value.to_string())),
            };
            if inserted.is_some() {
                return codec::NEG_SCHEMA_INVALID; // duplicate key
            }
        }
    }
    let instance = Arc::new(crate::abi::NativeService::new(
        ServiceId::new(sid.to_string()),
        call,
    ));
    match ctx.registry.register(instance, props) {
        Ok(rid) => {
            ctx.registrations
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(rid);
            rid.value() as i32
        }
        Err(_) => codec::NEG_SCHEMA_INVALID,
    }
}

/// `find_services` slot: the embed grammar and line codec, verbatim.
pub(crate) unsafe extern "C" fn trampoline_ctx_find(
    user: *mut c_void,
    filter: *const c_char,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32 {
    let Some(ctx) = context(user) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    if out_len.is_null() {
        return codec::NEG_SCHEMA_INVALID;
    }
    let Some(filter) = codec::cstr_arg(filter) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let hits = match ctx.registry.find(filter) {
        Ok(hits) => hits,
        Err(_) => return codec::NEG_SCHEMA_INVALID,
    };
    let bytes = codec::render_find(&hits);
    codec::copy_out(&bytes, out_buf, buf_cap, out_len)
}

/// `call` slot: id-addressed, response room follows the caller's buffer
/// (D113/D114), bounded self-recursion.
pub(crate) unsafe extern "C" fn trampoline_ctx_call(
    user: *mut c_void,
    service_id: *const c_char,
    method: *const c_char,
    input: *const u8,
    input_len: usize,
    response: *mut u8,
    response_cap: usize,
) -> i32 {
    let Some(ctx) = context(user) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    let (Some(sid), Some(method), Some(bytes)) = (
        codec::cstr_arg(service_id),
        codec::cstr_arg(method),
        codec::bytes_arg(input, input_len),
    ) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    if response.is_null() {
        return codec::NEG_SCHEMA_INVALID;
    }
    let depth = CALL_DEPTH.with(|d| d.get());
    if depth >= CALL_DEPTH_MAX {
        return NEG_CONTRACT_VIOLATION;
    }
    let Some(svc) = ctx
        .registry
        .acquire_by_service_id::<crate::abi::NativeService>(&ServiceId::new(sid.to_string()))
    else {
        return codec::NEG_NOT_FOUND;
    };
    CALL_DEPTH.with(|d| d.set(depth + 1));
    let answer = match svc.invoke_with_room(method, bytes, response_cap) {
        Ok(reply) => codec::copy_out(&reply, response, response_cap, std::ptr::null_mut()),
        Err(err) => codec::neg_kernel(&err),
    };
    CALL_DEPTH.with(|d| d.set(depth));
    if ctx.registry.release(&svc).is_err() {
        return codec::NEG_KERNEL_BUG;
    }
    answer
}

/// `get_config` slot: one hot-lane value this bundle declared.
pub(crate) unsafe extern "C" fn trampoline_ctx_get_config(
    user: *mut c_void,
    key: *const c_char,
    out_buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
) -> i32 {
    let Some(ctx) = context(user) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    if out_len.is_null() {
        return codec::NEG_SCHEMA_INVALID;
    }
    let Some(key) = codec::cstr_arg(key) else {
        return codec::NEG_SCHEMA_INVALID;
    };
    match ctx.config.get(&ctx.bundle, key) {
        Some(value) => codec::copy_out(value.as_bytes(), out_buf, buf_cap, out_len),
        None => codec::NEG_NOT_FOUND,
    }
}

/// The v4 half of `Kernel::start`: build the `HostAbiV4` table over the
/// kernel's real registry/bus/clock/context, run the bundle's `start`, and
/// hand back its status plus whatever services registered.
pub(crate) fn start_v4(
    handle: &mut dyn LoadedPlugin,
    context: &RuntimeContext,
    registry: &Registry,
    bus: &Bus,
    clock: Clock,
    bundle_id: BundleId,
    bundle_timers: &Mutex<std::collections::HashMap<u64, BundleId>>,
) -> (Result<(), KernelError>, Vec<RegistrationId>) {
    let mut ctx = v3_context(registry, bus, clock, bundle_id, bundle_timers);
    ctx.v4_context = Some(std::ptr::from_ref(&context.table));
    let table = HostAbiV4 {
        size: HostAbiV4::expected_size(),
        user: (&raw mut ctx).cast::<c_void>(),
        register_service: trampoline_register_service as RegisterServiceFn,
        bus_publish: trampoline_bus_publish as BusPublishFn,
        bus_subscribe: trampoline_bus_subscribe as BusSubscribeFn,
        bus_recv: trampoline_bus_recv as BusRecvFn,
        bus_unsubscribe: trampoline_bus_unsubscribe as BusUnsubscribeFn,
        timer_schedule: trampoline_timer_schedule as TimerScheduleFn,
        clock_now: trampoline_clock_now as ClockNowFn,
        acquire_context: trampoline_acquire_context as AcquireContextFn,
    };
    // The v4 table's first nine fields are the byte-identical v3 prefix
    // (repr(C) order), so passing it through the frozen `*const HostAbiV1`
    // start type is the honest widening.
    let started = handle.start(std::ptr::from_ref(&table).cast::<HostAbiV1>());
    (started, ctx.registered)
}

#[cfg(test)]
mod tests {
    //! D115: the v4 context door, walked over a fake executor so the test
    //! controls the bundle-side calls exactly (no fixture crate needed).

    use super::*;
    use crate::executor::Executor;
    use crate::kernel::Kernel;
    use crate::manifest::Manifest;
    use std::ffi::CString;
    use std::sync::OnceLock;

    const ID: &str = "com.example.modukit.v4test";

    /// The context pointer the fake bundle grabbed at start; used after
    /// `Kernel::start` returns to prove the post-start validity the ruling
    /// promises, then dropped by the test.
    static KEPT: OnceLock<Mutex<Option<usize>>> = OnceLock::new();

    fn kept() -> &'static Mutex<Option<usize>> {
        KEPT.get_or_init(|| Mutex::new(None))
    }

    fn c(s: &str) -> CString {
        CString::new(s).unwrap()
    }

    /// Echo service body: answers the request bytes verbatim.
    unsafe extern "C" fn echo_call(
        _method: *const c_char,
        input: *const u8,
        input_len: usize,
        output: *mut u8,
        output_cap: usize,
    ) -> i32 {
        if input_len > output_cap {
            return -1;
        }
        if input_len > 0 {
            // SAFETY: the kernel passes buffers of the declared capacities.
            unsafe { std::ptr::copy_nonoverlapping(input, output, input_len) };
        }
        input_len as i32
    }

    struct FakeV4;

    impl LoadedPlugin for FakeV4 {
        fn bundle_name(&self) -> &str {
            "v4-test"
        }

        fn start(&mut self, host: *const HostAbiV1) -> Result<(), KernelError> {
            // SAFETY: the kernel passes its own HostAbiV4 table through the
            // frozen v1-typed start door (the documented widening).
            let table = unsafe { &*host.cast::<HostAbiV4>() };
            assert!(table.size >= HostAbiV4::expected_size());
            assert!(!table.user.is_null());
            // SAFETY: the slot is kernel-published on a v4 table.
            let ctx = unsafe { (table.acquire_context)(table.user) };
            assert!(!ctx.is_null(), "a v4 host always builds a context");
            // SAFETY: the pointer is the kernel-owned box, live for this call.
            let ctx = unsafe { &*ctx };
            assert!(ctx.size >= RuntimeContextV1::expected_size());
            assert_eq!(ctx.abi_version, RUNTIME_CONTEXT_VERSION);
            // Log at INFO: the ring gains a record.
            assert_eq!(
                unsafe { (ctx.log)(ctx.user, 2, c("v4test").as_ptr(), c("hello").as_ptr()) },
                0
            );
            // A bad level is a schema refusal, not a crash.
            assert_eq!(
                unsafe { (ctx.log)(ctx.user, 9, c("v4test").as_ptr(), c("x").as_ptr()) },
                codec::NEG_SCHEMA_INVALID
            );
            // Register with properties: the text grammar carries a string
            // and an integer (ranking rides the reserved key).
            let rid = unsafe {
                (ctx.register_service)(
                    ctx.user,
                    c("com.example.modukit.v4test.svc").as_ptr(),
                    c("tier=gold\tranking=5").as_ptr(),
                    echo_call,
                )
            };
            assert!(rid >= 0, "register_service answered {rid}");
            // The filter grammar sees the properties.
            let mut len = 0usize;
            let need = unsafe {
                (ctx.find_services)(
                    ctx.user,
                    c("(tier=gold)").as_ptr(),
                    std::ptr::null_mut(),
                    0,
                    &raw mut len,
                )
            };
            assert!(need > 0 && len > 0, "find_services size query");
            let mut buf = vec![0u8; len];
            let mut copied = len;
            assert!(
                unsafe {
                    (ctx.find_services)(
                        ctx.user,
                        c("(tier=gold)").as_ptr(),
                        buf.as_mut_ptr(),
                        buf.len(),
                        &raw mut copied,
                    )
                } >= 0
            );
            let found = String::from_utf8_lossy(&buf[..copied]).to_string();
            assert!(
                found.contains("com.example.modukit.v4test.svc"),
                "row: {found}"
            );
            // A duplicate property key is refused.
            assert_eq!(
                unsafe {
                    (ctx.register_service)(
                        ctx.user,
                        c("com.example.modukit.v4test.dup").as_ptr(),
                        c("a=1\ta=2").as_ptr(),
                        echo_call,
                    )
                },
                codec::NEG_SCHEMA_INVALID
            );
            // Config: the bundle reads only what it declared.
            let mut clen = 0usize;
            let got = unsafe {
                (ctx.get_config)(
                    ctx.user,
                    c("greeting").as_ptr(),
                    std::ptr::null_mut(),
                    0,
                    &raw mut clen,
                )
            };
            assert!(
                got >= 0 && clen == 2,
                "config size query answered {got}/{clen}"
            );
            let mut cbuf = vec![0u8; clen];
            let mut ccopied = clen;
            assert!(
                unsafe {
                    (ctx.get_config)(
                        ctx.user,
                        c("greeting").as_ptr(),
                        cbuf.as_mut_ptr(),
                        cbuf.len(),
                        &raw mut ccopied,
                    )
                } >= 0
            );
            assert_eq!(&cbuf[..ccopied], b"hi");
            // An undeclared key answers NOT_FOUND.
            assert_eq!(
                unsafe {
                    (ctx.get_config)(
                        ctx.user,
                        c("absent").as_ptr(),
                        std::ptr::null_mut(),
                        0,
                        &raw mut clen,
                    )
                },
                codec::NEG_NOT_FOUND
            );
            // Call: id-addressed round trip through the same registry.
            let mut rbuf = [0u8; 32];
            let n = unsafe {
                (ctx.call)(
                    ctx.user,
                    c("com.example.modukit.v4test.svc").as_ptr(),
                    c("echo").as_ptr(),
                    b"ping".as_ptr(),
                    4,
                    rbuf.as_mut_ptr(),
                    rbuf.len(),
                )
            };
            assert_eq!(n, 4);
            assert_eq!(&rbuf[..4], b"ping");
            *kept().lock().unwrap_or_else(PoisonError::into_inner) =
                Some(ctx as *const RuntimeContextV1 as usize);
            Ok(())
        }

        fn stop(&mut self) -> Result<(), KernelError> {
            Ok(())
        }

        fn abi_major(&self) -> u32 {
            crate::abi::ABI_VERSION_V4
        }
    }

    struct FakeExecutor;

    impl Executor for FakeExecutor {
        fn load(&self, _manifest: &Manifest) -> Result<Box<dyn LoadedPlugin + Send>, KernelError> {
            Ok(Box::new(FakeV4))
        }
    }

    #[test]
    fn v4_context_survives_start_and_releases_at_stop() {
        // A private config root: the default `build/config-live` would land
        // test artifacts inside the crate directory.
        let root = std::env::temp_dir().join(format!("modukit-v4test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let kernel = Kernel::with_clock_and_executor_at_root(
            crate::clock::Clock::new(crate::clock::ClockDomain::Real),
            Box::new(FakeExecutor),
            root.clone(),
        );
        let artifact = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        let toml = format!(
            "id = \"{ID}\"\nversion = \"0.1.0\"\n[entry]\nkind = \"dl\"\nartifact = \"{artifact}\"\n"
        );
        let manifest = Manifest::from_toml_str(&toml).expect("manifest parses");
        let id = kernel.install(manifest).expect("install");

        // Declare and seed the hot-lane key the bundle reads.
        kernel
            .config
            .declare(id.clone(), vec!["greeting".to_string()]);
        kernel
            .config
            .set(&id, "greeting", "hi")
            .expect("config set");

        kernel.resolve(&id).expect("resolve");
        kernel.start(&id).expect("start");

        // The ruling's point: the context outlives the start call.
        let ptr = kept()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .expect("the fake bundle kept its context");
        // SAFETY: the box lives in the kernel record until stop.
        let ctx = unsafe { &*(ptr as *const RuntimeContextV1) };
        assert_eq!(
            unsafe { (ctx.log)(ctx.user, 1, c("v4test").as_ptr(), c("after start").as_ptr()) },
            0,
            "the context answers after start() returned"
        );
        // The registered service is live and filterable.
        let hits = kernel.registry().find("(tier=gold)").expect("filter");
        assert_eq!(hits.len(), 1, "context registration is in the table");

        kernel.stop(&id).expect("stop");
        let hits = kernel.registry().find("(tier=gold)").expect("filter");
        assert!(hits.is_empty(), "stop releases the context registrations");
        let _ = std::fs::remove_dir_all(&root);
    }
}
