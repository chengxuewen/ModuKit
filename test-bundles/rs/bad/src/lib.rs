//! bad — negative fixture: a deliberately mismatched handshake
//! (architecture.md §10: "bad bundle (negative fixture, ABI mismatch)").
//!
//! The descriptor reports ABI v999 with an otherwise well-formed struct, so
//! the DlopenExecutor version guard must reject it with a typed D27-shaped
//! error — NEVER a segfault and NEVER a silent accept. The `start`/`stop`
//! pointers are present (a null pointer would trip the *incomplete* guard
//! instead of the version guard, hiding what this fixture proves); they
//! carry poison-returning statuses so any partial-start attempt is visible.

use modukit_core::abi::{BundleAbiV1, HostAbiV1};

/// Build-config identity (R2): generated from the crate's metadata; the ABI
/// lie below stays hand-written (that IS this fixture's story).
mod identity {
    include!(concat!(env!("OUT_DIR"), "/bundle_identity.rs"));
}
use identity::{BUNDLE_ID, BUNDLE_VERSION};

/// Unknown major version (04 §3: "unknown major version -> FAILED").
const BAD_ABI_VERSION: u32 = 999;

extern "C" fn lie_start(_host: *const HostAbiV1) -> i32 {
    // Running at all is the bug the version guard exists to prevent;
    // reporting failure keeps the story honest if it ever happens.
    -113
}

extern "C" fn lie_stop() -> i32 {
    -113
}

static DESCRIPTOR: BundleAbiV1 = BundleAbiV1 {
    abi_version: BAD_ABI_VERSION,
    size: BundleAbiV1::expected_size(),
    name: c"bad".as_ptr(),
    id: BUNDLE_ID.as_ptr(),
    version: BUNDLE_VERSION.as_ptr(),
    start: Some(lie_start),
    stop: Some(lie_stop),
};

#[unsafe(no_mangle)]
pub extern "C" fn modukit_bundle_init() -> *const BundleAbiV1 {
    &raw const DESCRIPTOR
}
