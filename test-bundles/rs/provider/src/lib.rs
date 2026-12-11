//! provider — dlopen fixture for the K2 two-bundle harness (kernel-gaps-plan
//! K2): the FIRST bundle a kernel installs, whose `start` registers the
//! service a second bundle requires. The consumer's advancement is the point
//! of the harness, so this side stays the minimal ABI v1 handshake plus ONE
//! registration (modules/04 §3 symbol discipline, same template as
//! `test-bundles/rs/example`).

use std::ffi::c_char;

use modukit_core::abi::{ABI_VERSION, BundleAbiV1, HostAbiV1};

/// Build-config identity (R2): `build.rs` emits these from
/// `[package.metadata.modukit] id` + the package version, so the compiled
/// descriptor and the packed manifest share ONE value.
mod identity {
    include!(concat!(env!("OUT_DIR"), "/bundle_identity.rs"));
}
use identity::{BUNDLE_ID, BUNDLE_VERSION};

fn cstr_len(ptr: *const c_char) -> usize {
    let mut len = 0usize;
    // SAFETY: callers pass a readable NUL-terminated C string.
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    len
}

/// Message-shaped call (04 §2): `ping` answers with the request bytes
/// echoed back; anything else is -1.
extern "C" fn provider_call(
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
    if name != b"ping" {
        return -1;
    }
    if input_len > output_cap {
        return -2;
    }
    if input_len > 0 {
        // SAFETY: input has input_len readable bytes, output has capacity;
        // the buffers were created by the host, disjoint from input.
        unsafe { std::ptr::copy_nonoverlapping(input, output, input_len) };
    }
    input_len as i32
}

/// Activation: register exactly one service through the host table, keep
/// nothing (01 §3 rule 2: no ambient authority beyond this call).
extern "C" fn provider_start(host: *const HostAbiV1) -> i32 {
    if host.is_null() {
        return -1;
    }
    // SAFETY: the kernel passes a live HostAbiV1 table, valid for this call.
    let h = unsafe { &*host };
    if h.size < HostAbiV1::expected_size() {
        return -2;
    }
    // SAFETY: as above; `user` is the kernel's own context, handed back
    // unchanged.
    let rid = unsafe { (h.register_service)(h.user, BUNDLE_ID.as_ptr(), provider_call) };
    if rid < 0 {
        return -3;
    }
    0
}

extern "C" fn provider_stop() -> i32 {
    0
}

static DESCRIPTOR: BundleAbiV1 = BundleAbiV1 {
    abi_version: ABI_VERSION,
    size: BundleAbiV1::expected_size(),
    name: c"provider".as_ptr(),
    id: BUNDLE_ID.as_ptr(),
    version: BUNDLE_VERSION.as_ptr(),
    start: Some(provider_start),
    stop: Some(provider_stop),
};

/// The single exported entry symbol (04 §3).
#[unsafe(no_mangle)]
pub extern "C" fn modukit_bundle_init() -> *const BundleAbiV1 {
    &raw const DESCRIPTOR
}
