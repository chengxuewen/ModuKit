//! ctxv4 — D115 v4 runtime-context door fixture. The descriptor declares
//! `ABI_VERSION_V4`; the kernel hands the bundle a `HostAbiV4` table at
//! `start` (the byte-identical v3 prefix plus `acquire_context`).
//!
//! The whole walk runs INSIDE `start`: acquire the kernel-owned context,
//! check its handshake, log at INFO and refuse a bad level, register one
//! service with properties, find it through the property filter, refuse a
//! duplicate key, call it by id, and read an undeclared config key as
//! NOT_FOUND. The fixture keeps the context pointer for the echo body so
//! the post-start call also proves the context is live after `start`
//! returns. Any failed step returns a distinct negative code.

use std::ffi::{CStr, c_char};
use std::sync::atomic::{AtomicPtr, Ordering};

use modukit_core::abi::{
    ABI_VERSION_V4, BundleAbiV1, HostAbiV1, HostAbiV4, RUNTIME_CONTEXT_VERSION, RuntimeContextV1,
};

/// Build-config identity (R2): `build.rs` emits these from
/// `[package.metadata.modukit] id` + the package version, so the compiled
/// descriptor and the packed manifest share ONE value.
mod identity {
    include!(concat!(env!("OUT_DIR"), "/bundle_identity.rs"));
}
use identity::{BUNDLE_ID, BUNDLE_VERSION};

const SERVICE_ID: &CStr = c"com.example.modukit.ctxv4.svc";
const SERVICE_ID_STR: &str = "com.example.modukit.ctxv4.svc";
const FILTER: &CStr = c"(tier=gold)";
const PROPERTIES: &CStr = c"tier=gold\tranking=5";
const DUP_PROPERTIES: &CStr = c"a=1\ta=2";

/// The pinned D51 numbers this door answers (modukit_embed.h dictionary).
const NEG_SCHEMA_INVALID: i32 = -11;
const NEG_NOT_FOUND: i32 = -14;

/// The context pointer acquired at start; cleared at stop. The kernel keeps
/// the context alive from start until stop returns (D115 ruling 1).
static ACTIVE_CONTEXT: AtomicPtr<RuntimeContextV1> = AtomicPtr::new(std::ptr::null_mut());

fn cstr_len(ptr: *const c_char) -> usize {
    let mut len = 0usize;
    // SAFETY: callers pass a readable NUL-terminated C string.
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    len
}

/// The one service's echo: echoes the request bytes and logs through the
/// stored context (proving the context outlives `start`).
extern "C" fn echo_call(
    method: *const c_char,
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_cap: usize,
) -> i32 {
    if method.is_null() || output.is_null() || (input_len > 0 && input.is_null()) {
        return -1;
    }
    let len = cstr_len(method);
    // SAFETY: cstr_len walked the NUL-terminated string; the slice covers
    // only the bytes before the terminator.
    let name = unsafe { std::slice::from_raw_parts(method.cast::<u8>(), len) };
    if name != b"echo" {
        return -1;
    }
    if input_len > output_cap {
        return -2;
    }
    let ctx = ACTIVE_CONTEXT.load(Ordering::Relaxed);
    if !ctx.is_null() {
        // SAFETY: the pointer is the kernel-owned context stored by
        // demo_start and cleared by demo_stop; live while the bundle is up.
        let status = unsafe { ((*ctx).log)((*ctx).user, 2, c"ctxv4".as_ptr(), c"echo".as_ptr()) };
        if status != 0 {
            return -3;
        }
    }
    if input_len > 0 {
        // SAFETY: input has input_len readable bytes, output has capacity;
        // the buffers were created by the host, disjoint from input.
        unsafe { std::ptr::copy_nonoverlapping(input, output, input_len) };
    }
    input_len as i32
}

/// The v4 context-door walk; `Err(code)` names the step that disagreed.
fn context_walk(host: *const HostAbiV1) -> Result<*const RuntimeContextV1, i32> {
    if host.is_null() {
        return Err(-1);
    }
    // SAFETY: a descriptor declaring major 4 is handed a HostAbiV4 whose v3
    // prefix is byte-identical (offsets pinned by tests/abi_v4_door.rs),
    // valid for this call only (01 §3 rule 2).
    let h1 = unsafe { &*host };
    if h1.size < HostAbiV4::expected_size() {
        return Err(-2);
    }
    // SAFETY: as above - the widened table is the kernel's own for this
    // call; the v1/v4 views share its prefix and never alias-write.
    let h4 = unsafe { &*(host as *const HostAbiV4) };
    // SAFETY: the slot is kernel-published on a v4 table.
    let ctx_ptr = unsafe { (h4.acquire_context)(h4.user) };
    if ctx_ptr.is_null() {
        return Err(-3);
    }
    // SAFETY: a v4 host always builds a context and keeps it live from
    // start until stop returns.
    let ctx = unsafe { &*ctx_ptr };
    if ctx.abi_version != RUNTIME_CONTEXT_VERSION || ctx.size < RuntimeContextV1::expected_size() {
        return Err(-4);
    }
    // 1. log at INFO succeeds; a bad level is a schema refusal.
    // SAFETY: ctx is the live v4 runtime context for this start call.
    if unsafe { (ctx.log)(ctx.user, 2, c"ctxv4".as_ptr(), c"start".as_ptr()) } != 0 {
        return Err(-10);
    }
    // SAFETY: same live context; a bad level is a safe refusal probe.
    if unsafe { (ctx.log)(ctx.user, 9, c"ctxv4".as_ptr(), c"bad".as_ptr()) } != NEG_SCHEMA_INVALID {
        return Err(-11);
    }
    // 2. Register with properties (string + integer).
    // SAFETY: ctx is live for this call and strings are NUL-terminated.
    let rid = unsafe {
        (ctx.register_service)(
            ctx.user,
            SERVICE_ID.as_ptr(),
            PROPERTIES.as_ptr(),
            echo_call,
        )
    };
    if rid < 0 {
        return Err(-12);
    }
    // 3. The property filter finds the registration: size query then read.
    let mut len = 0usize;
    // SAFETY: ctx is live; NULL out-buffer is the documented size query.
    let need = unsafe {
        (ctx.find_services)(
            ctx.user,
            FILTER.as_ptr(),
            std::ptr::null_mut(),
            0,
            &raw mut len,
        )
    };
    if need <= 0 || len == 0 {
        return Err(-13);
    }
    let mut buf = vec![0u8; len];
    let mut copied = len;
    // SAFETY: ctx is live; buf has the reported capacity.
    let got = unsafe {
        (ctx.find_services)(
            ctx.user,
            FILTER.as_ptr(),
            buf.as_mut_ptr(),
            buf.len(),
            &raw mut copied,
        )
    };
    if got < 0 {
        return Err(-14);
    }
    let rows = String::from_utf8_lossy(&buf[..copied]);
    if !rows.contains(SERVICE_ID_STR) {
        return Err(-15);
    }
    // 4. A duplicate property key is refused.
    // SAFETY: ctx is live; deliberate duplicate-key refusal probe.
    let dup = unsafe {
        (ctx.register_service)(
            ctx.user,
            c"com.example.modukit.ctxv4.dup".as_ptr(),
            DUP_PROPERTIES.as_ptr(),
            echo_call,
        )
    };
    if dup != NEG_SCHEMA_INVALID {
        return Err(-16);
    }
    // 5. Id-addressed call to the just-registered service round-trips.
    let mut rbuf = [0u8; 32];
    // SAFETY: ctx is live; input/output buffers are valid for this call.
    let n = unsafe {
        (ctx.call)(
            ctx.user,
            SERVICE_ID.as_ptr(),
            c"echo".as_ptr(),
            b"ping".as_ptr(),
            4,
            rbuf.as_mut_ptr(),
            rbuf.len(),
        )
    };
    if n != 4 || &rbuf[..4] != b"ping" {
        return Err(-17);
    }
    // 6. An undeclared config key answers NOT_FOUND (the refusal channel).
    let mut clen = 0usize;
    // SAFETY: ctx is live; NULL output is the size/refusal probe.
    let cfg = unsafe {
        (ctx.get_config)(
            ctx.user,
            c"greeting".as_ptr(),
            std::ptr::null_mut(),
            0,
            &raw mut clen,
        )
    };
    if cfg != NEG_NOT_FOUND {
        return Err(-18);
    }
    // 7. Impersonation fixture (D4/H3): the reserved platform namespace is
    // refused at the shared registry door, including through the v4 context.
    // SAFETY: ctx is live; deliberate reserved-namespace refusal probe.
    let reserved = unsafe {
        (ctx.register_service)(
            ctx.user,
            c"org.modukit.snapshot".as_ptr(),
            std::ptr::null(),
            echo_call,
        )
    };
    if reserved != NEG_SCHEMA_INVALID {
        return Err(-19);
    }
    Ok(ctx_ptr)
}

extern "C" fn demo_start(host: *const HostAbiV1) -> i32 {
    match context_walk(host) {
        Ok(ctx_ptr) => {
            ACTIVE_CONTEXT.store(ctx_ptr.cast_mut(), Ordering::Relaxed);
            0
        }
        Err(code) => code,
    }
}

extern "C" fn demo_stop() -> i32 {
    ACTIVE_CONTEXT.store(std::ptr::null_mut(), Ordering::Relaxed);
    0
}

static DESCRIPTOR: BundleAbiV1 = BundleAbiV1 {
    abi_version: ABI_VERSION_V4,
    size: BundleAbiV1::expected_size(),
    name: c"ctxv4".as_ptr(),
    id: BUNDLE_ID.as_ptr(),
    version: BUNDLE_VERSION.as_ptr(),
    start: Some(demo_start),
    stop: Some(demo_stop),
};

/// The single exported entry symbol (04 §3).
#[unsafe(no_mangle)]
pub extern "C" fn modukit_bundle_init() -> *const BundleAbiV1 {
    &raw const DESCRIPTOR
}
