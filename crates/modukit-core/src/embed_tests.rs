//! Unit tests for the embed face — included from `embed.rs` as the
//! `#[cfg(test)] mod tests` so every extern fn is driven here through raw
//! pointers, exactly as a C caller reaches it. The ambient kernel is
//! process-global, so these tests run in parallel against it with unique
//! ids/topics per test and shape-only assertions on shared surfaces
//! (the ring and the table legitimately carry other tests' churn).
//!
//! No C++ fixture is needed: the dlopen success path is owned by the C++
//! demo lane (`examples/cpp/host_demo.cc` + `scripts/demo-stage4-m1.sh`);
//! here the lifecycle doors are covered on their error edges (a TOML file
//! is not an ELF image — resolve refuses NOT_FOUND and parks FAILED).

use super::*;
use crate::events::ObsEvent;
use crate::lifecycle::BundleState;
use std::sync::atomic::AtomicU32;

/// The ambient kernel is process-global by contract - tests that touch it
/// serialize on this lock (the verbs themselves take the kernel mutex per
/// call, so probe-then-copy across two calls is only stable when no other
/// test interleaves; poison must never poison the whole serial group).
static AMBIENT_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ambient_lock() -> std::sync::MutexGuard<'static, ()> {
    AMBIENT_SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

static NEXT_TEST_ID: AtomicU32 = AtomicU32::new(1);

fn test_id() -> String {
    format!(
        "com.embed.test.t{}",
        NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed)
    )
}

fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn manifest_toml(id: &str, artifact: &str) -> CString {
    c(&format!(
        "id = \"{id}\"\nversion = \"0.1.0\"\n[entry]\nkind = \"dl\"\nartifact = \"{artifact}\"\n"
    ))
}

#[test]
fn abi_probe_reports_one() {
    let _serial = ambient_lock();
    assert_eq!(modukit_embed_abi_version(), 1);
}

#[test]
fn doors_answer_schema_and_not_found_on_bad_shape() {
    let _serial = ambient_lock();
    let mut out: *const c_char = std::ptr::null();
    let mut state = 0i32;
    let mut len = 0usize;
    assert_eq!(
        modukit_install(std::ptr::null(), &raw mut out),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_install(c("id = 3\n").as_ptr(), &raw mut out),
        -1,
        "MANIFEST_INVALID"
    );
    // The artifact gate lives at install: MANIFEST_INVALID sibling.
    let ghost_id = test_id();
    let m = manifest_toml(&ghost_id, "/nonexistent/artifact.so");
    assert_eq!(
        modukit_install(m.as_ptr(), std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(modukit_install(m.as_ptr(), &raw mut out), -1);
    // Every door on an untracked id answers NOT_FOUND(14).
    let ghost = c(ghost_id.as_str());
    for (what, got) in [
        ("state", modukit_state(ghost.as_ptr(), &raw mut state)),
        ("resolve", modukit_resolve(ghost.as_ptr())),
        ("start", modukit_start(ghost.as_ptr())),
        ("stop", modukit_stop(ghost.as_ptr())),
        ("uninstall", modukit_uninstall(ghost.as_ptr())),
        (
            "recv",
            modukit_bus_recv(999_999, std::ptr::null_mut(), 0, &raw mut len),
        ),
    ] {
        assert_eq!(got, codec::NEG_NOT_FOUND, "{what}");
    }
    assert_eq!(
        modukit_state(std::ptr::null(), std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(modukit_bus_unsubscribe(999_998), codec::NEG_NOT_FOUND);
}

#[test]
fn install_out_id_is_kernel_owned_and_states_walk() {
    let _serial = ambient_lock();
    let id = test_id();
    let artifact = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let m = manifest_toml(&id, artifact);
    let mut out: *const c_char = std::ptr::null();
    assert_eq!(modukit_install(m.as_ptr(), &raw mut out), 0);
    assert!(!out.is_null());
    // SAFETY: the verb just wrote a NUL-terminated kernel-owned id.
    assert_eq!(unsafe { CStr::from_ptr(out) }.to_str().unwrap(), id);

    let pid = c(id.as_str());
    let mut state = 0;
    assert_eq!(modukit_state(pid.as_ptr(), &raw mut state), 0);
    assert_eq!(state, codec::state_number(BundleState::Installed));
    // A TOML file is not an ELF image: the dl door refuses NOT_FOUND
    // (LoadFailed) and the guard parks the bundle on FAILED.
    assert_eq!(modukit_resolve(pid.as_ptr()), codec::NEG_NOT_FOUND);
    assert_eq!(modukit_state(pid.as_ptr(), &raw mut state), 0);
    assert_eq!(state, codec::state_number(BundleState::Failed));
    // start/stop outside their table edges are contract refusals.
    assert_eq!(modukit_start(pid.as_ptr()), -10, "CONTRACT_VIOLATION");
    assert_eq!(modukit_stop(pid.as_ptr()), -10);
    assert_eq!(modukit_uninstall(pid.as_ptr()), 0);
    assert_eq!(modukit_state(pid.as_ptr(), &raw mut state), 0);
    assert_eq!(state, codec::state_number(BundleState::Uninstalled));
    // Re-install replaces the terminal record; the id pointer is the
    // one stable table entry (kernel owns the bytes for the process).
    let mut out2: *const c_char = std::ptr::null();
    assert_eq!(modukit_install(m.as_ptr(), &raw mut out2), 0);
    assert_eq!(out, out2, "the same id answers the same stable pointer");
    assert_eq!(modukit_uninstall(pid.as_ptr()), 0);
}

#[test]
fn service_call_answers_not_found_without_a_matching_provider() {
    let _serial = ambient_lock();
    let sid = c("com.embed.test.no-service");
    let method = c("echo");
    let input = *b"hi";
    let mut out = [0u8; 16];
    assert_eq!(
        modukit_service_call(
            std::ptr::null(),
            method.as_ptr(),
            input.as_ptr(),
            2,
            out.as_mut_ptr(),
            16
        ),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_service_call(
            sid.as_ptr(),
            method.as_ptr(),
            std::ptr::null(),
            4,
            out.as_mut_ptr(),
            16
        ),
        codec::NEG_SCHEMA_INVALID,
        "len > 0 with a null input is a shape lie"
    );
    assert_eq!(
        modukit_service_call(
            sid.as_ptr(),
            method.as_ptr(),
            input.as_ptr(),
            2,
            std::ptr::null_mut(),
            16
        ),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_service_call(
            sid.as_ptr(),
            method.as_ptr(),
            input.as_ptr(),
            2,
            out.as_mut_ptr(),
            16
        ),
        codec::NEG_NOT_FOUND
    );
}

/// D113: the call door addresses a service by its canonical id. Two native
/// services are live at once and EACH id must reach its own service - before
/// D113 the door acquired the top-ranked one and answered NOT_FOUND for
/// every other id.
#[test]
fn service_call_addresses_each_live_service_by_id() {
    unsafe extern "C" fn echo_method(
        method: *const c_char,
        _input: *const u8,
        _input_len: usize,
        output: *mut u8,
        output_cap: usize,
    ) -> i32 {
        // SAFETY: the kernel passes a NUL-terminated method name.
        let name = unsafe { CStr::from_ptr(method) }.to_bytes();
        if name.len() > output_cap {
            return -1;
        }
        // SAFETY: `output` is caller-owned with `output_cap` writable bytes.
        unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), output, name.len()) };
        name.len() as i32
    }

    let _serial = ambient_lock();
    let ids = [test_id(), test_id()];
    // The kernel guard is held only while registering / unregistering: the
    // verb itself takes the kernel mutex.
    let registered: Vec<_> = {
        let kernel = ambient();
        let registry = kernel.0.registry();
        ids.iter()
            .map(|sid| {
                let mut props = crate::registry::Properties::new();
                props.insert(
                    "service.id",
                    crate::registry::PropertyValue::Str(sid.clone()),
                );
                let service = std::sync::Arc::new(NativeService::new(
                    crate::identity::ServiceId::new(sid.clone()),
                    echo_method,
                ));
                registry.register(service, props).unwrap()
            })
            .collect()
    };

    let mut out = [0u8; 64];
    for (sid, what) in [
        (&ids[1], "the later-registered service"),
        (&ids[0], "the earlier-registered service"),
    ] {
        let got = modukit_service_call(
            c(sid).as_ptr(),
            c("whoami").as_ptr(),
            std::ptr::null(),
            0,
            out.as_mut_ptr(),
            out.len(),
        );
        assert_eq!(got as usize, "whoami".len(), "{what} must answer by id");
        assert_eq!(&out[..got as usize], b"whoami", "{what}");
    }
    let kernel = ambient();
    for rid in registered {
        kernel.0.registry().unregister(rid).unwrap();
    }
}

/// D114: the response room follows the CALLER's buffer, not a kernel-side
/// 128-byte ceiling. Before D114 the kernel sized the bundle's output buffer
/// as `max(input, 64) + 64`, so a provider answering more than 128 bytes to
/// a small request failed with SERVICE_CALL_FAILED even when the host had
/// offered a large enough buffer.
#[test]
fn service_call_answer_fits_the_callers_response_buffer() {
    unsafe extern "C" fn fill(
        _method: *const c_char,
        _input: *const u8,
        _input_len: usize,
        output: *mut u8,
        output_cap: usize,
    ) -> i32 {
        const WANTED: usize = 300;
        if output_cap < WANTED {
            return -101; /* needing more is a negative, never a truncation */
        }
        // SAFETY: `output` is kernel-owned with `output_cap` writable bytes.
        unsafe { std::ptr::write_bytes(output, b'x', WANTED) };
        WANTED as i32
    }

    let _serial = ambient_lock();
    let sid = test_id();
    let rid = {
        let kernel = ambient();
        let registry = kernel.0.registry();
        let mut props = crate::registry::Properties::new();
        props.insert(
            "service.id",
            crate::registry::PropertyValue::Str(sid.clone()),
        );
        registry
            .register(
                std::sync::Arc::new(NativeService::new(
                    crate::identity::ServiceId::new(sid.clone()),
                    fill,
                )),
                props,
            )
            .unwrap()
    };

    let mut out = [0u8; 512];
    let got = modukit_service_call(
        c(&sid).as_ptr(),
        c("fill").as_ptr(),
        std::ptr::null(),
        0,
        out.as_mut_ptr(),
        out.len(),
    );
    assert_eq!(got, 300, "a 300-byte answer fits a 512-byte buffer");
    assert!(out[..300].iter().all(|&b| b == b'x'));

    // The cap discipline is unchanged: too small a buffer fails, never truncates.
    let mut small = [0u8; 64];
    assert_eq!(
        modukit_service_call(
            c(&sid).as_ptr(),
            c("fill").as_ptr(),
            std::ptr::null(),
            0,
            small.as_mut_ptr(),
            small.len(),
        ),
        -25,
        "a provider needing more than the cap fails the call"
    );

    ambient().0.registry().unregister(rid).unwrap();
}

#[test]
fn event_fd_turns_readable_when_the_ring_gains_an_event() {
    #[cfg(unix)]
    {
        use std::io::Read as _;
        let _serial = ambient_lock();
        let fd = modukit_event_fd();
        assert!(fd >= 0, "the notify descriptor is available");
        assert_eq!(modukit_event_fd(), fd, "repeated calls answer the same fd");
        // The descriptor is kernel-owned: wrap it without taking ownership so
        // the test never closes it.
        let mut stream = std::mem::ManuallyDrop::new(unsafe {
            <std::os::unix::net::UnixStream as std::os::fd::FromRawFd>::from_raw_fd(fd)
        });
        stream
            .set_nonblocking(true)
            .expect("set the test-side non-blocking flag");
        let mut buf = [0u8; 64];
        while stream.read(&mut buf).is_ok() {}
        let before = stream.read(&mut buf);
        assert!(before.is_err(), "idle ring must not signal readiness");
        ambient()
            .0
            .obs
            .emit(ObsEvent::Marker("event-fd test".to_string()));
        let n = stream.read(&mut buf).expect("emit poked the descriptor");
        assert_eq!(n, 1, "one byte per emit");
    }
}

#[test]
fn bus_round_trip_probe_cap_discipline_and_release() {
    let _serial = ambient_lock();
    let topic = c(&format!("com.embed.test.{}", test_id().replace('.', "-")));
    let value = *b"0123456789";
    let mut qid = 0i32;
    let mut buf = [0u8; 32];
    let mut len = 0usize;
    // Shape refusals first (nothing published, nothing subscribed).
    assert_eq!(
        modukit_bus_subscribe(topic.as_ptr(), std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_bus_publish(c("Bad_Topic").as_ptr(), 0, std::ptr::null(), 0),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 99, std::ptr::null(), 0),
        codec::NEG_SCHEMA_INVALID,
        "unknown qos"
    );
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 0, std::ptr::null(), 1),
        codec::NEG_SCHEMA_INVALID,
        "len lie"
    );
    // Empty queue, then a live delivery into the subscription.
    assert!(modukit_bus_subscribe(topic.as_ptr(), &raw mut qid) >= 1);
    assert_eq!(modukit_bus_recv(qid, buf.as_mut_ptr(), 32, &raw mut len), 0);
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 0, value.as_ptr(), value.len()),
        0
    );
    assert_eq!(
        modukit_bus_recv(qid, buf.as_mut_ptr(), 32, &raw mut len),
        10
    );
    assert_eq!(&buf[..10], &value[..]);
    // The cap is fail-rather-than-truncate and the value survives.
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 0, value.as_ptr(), value.len()),
        0
    );
    let mut small = [0u8; 4];
    assert_eq!(
        modukit_bus_recv(qid, small.as_mut_ptr(), 4, &raw mut len),
        codec::NEG_QUOTA_EXCEEDED
    );
    assert_eq!(len, 10, "too-small caps report the need");
    assert_eq!(
        modukit_bus_recv(qid, buf.as_mut_ptr(), 32, &raw mut len),
        10,
        "not consumed"
    );
    // Fresh publish: the probe below must not consume what it measures.
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 0, value.as_ptr(), value.len()),
        0
    );
    // NULL out_value is a pure size probe: same value stays queued.
    assert_eq!(
        modukit_bus_recv(qid, std::ptr::null_mut(), 0, &raw mut len),
        10
    );
    assert_eq!(len, 10);
    assert_eq!(
        modukit_bus_recv(qid, buf.as_mut_ptr(), 32, &raw mut len),
        10
    );
    assert_eq!(
        modukit_bus_recv(qid, std::ptr::null_mut(), 0, std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    // Unsubscribe retires the id for good.
    assert_eq!(modukit_bus_unsubscribe(qid), 0);
    assert_eq!(modukit_bus_unsubscribe(qid), codec::NEG_NOT_FOUND);
    assert_eq!(
        modukit_bus_recv(qid, buf.as_mut_ptr(), 32, &raw mut len),
        codec::NEG_NOT_FOUND
    );
}

#[test]
fn bus_subscribe_deferred_qos_refuses_with_deferral_declined() {
    let _serial = ambient_lock();
    let topic = c(&format!("com.embed.test.d{}", test_id().replace('.', "-")));
    assert_eq!(
        modukit_bus_publish(topic.as_ptr(), 1 /* KEEP_ALL */, std::ptr::null(), 0),
        0
    );
    let mut qid = 0i32;
    assert_eq!(
        modukit_bus_subscribe(topic.as_ptr(), &raw mut qid),
        codec::NEG_DEFERRAL_DECLINED
    );
}

#[test]
fn clock_now_works_and_the_real_domain_refuses_the_dial() {
    let _serial = ambient_lock();
    let mut now: i64 = -1;
    assert_eq!(modukit_clock_now(&raw mut now), 0);
    assert!(now >= 0, "monotonic-since-boot stamp");
    assert_eq!(
        modukit_clock_now(std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(modukit_clock_advance(-1), codec::NEG_SCHEMA_INVALID);
    assert_eq!(
        modukit_clock_advance(1_000_000),
        codec::NEG_CLOCK_DIAL_REFUSED
    );
}

#[test]
fn snapshot_probe_then_exact_copy() {
    let _serial = ambient_lock();
    let mut len = 0usize;
    assert_eq!(
        modukit_introspect_snapshot(std::ptr::null_mut(), 0, std::ptr::null_mut()),
        codec::NEG_SCHEMA_INVALID
    );
    let need = modukit_introspect_snapshot(std::ptr::null_mut(), 0, &raw mut len);
    assert!(need > 0, "the cut is never empty (platform services ride)");
    assert_eq!(len, need as usize);
    let mut one = [0u8; 1];
    assert_eq!(
        modukit_introspect_snapshot(one.as_mut_ptr(), 1, &raw mut len),
        codec::NEG_QUOTA_EXCEEDED
    );
    assert_eq!(len, need as usize, "cap-too-small still reports the need");
    let mut buf = vec![0u8; need as usize];
    assert_eq!(
        modukit_introspect_snapshot(buf.as_mut_ptr(), buf.len(), &raw mut len),
        need
    );
    let text = String::from_utf8(buf).expect("the documented codec is UTF-8");
    assert!(
        text.contains("service\torg.modukit.snapshot\t"),
        "trio rides the table"
    );
    assert!(
        text.lines().last().unwrap().starts_with("counters\t"),
        "counters line closes the cut"
    );
}

#[test]
fn find_services_probe_copy_and_redden_malformed() {
    let _serial = ambient_lock();
    let filter = std::ffi::CString::new("(service.id=org.modukit.snapshot)").unwrap();
    let mut len = 0usize;
    // null out_len and null filter both refuse schema-invalid.
    assert_eq!(
        modukit_embed_find_services(
            filter.as_ptr(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut()
        ),
        codec::NEG_SCHEMA_INVALID
    );
    assert_eq!(
        modukit_embed_find_services(std::ptr::null(), std::ptr::null_mut(), 0, &raw mut len),
        codec::NEG_SCHEMA_INVALID
    );
    // size query: the platform snapshot service matches.
    let need = modukit_embed_find_services(filter.as_ptr(), std::ptr::null_mut(), 0, &raw mut len);
    assert!(need > 0, "the platform snapshot service rides the table");
    assert_eq!(len, need as usize);
    // exact copy.
    let mut buf = vec![0u8; need as usize];
    assert_eq!(
        modukit_embed_find_services(filter.as_ptr(), buf.as_mut_ptr(), buf.len(), &raw mut len),
        need
    );
    let text = String::from_utf8(buf).expect("line codec is UTF-8");
    assert!(text.contains("service\t"));
    assert!(text.contains("org.modukit.snapshot"));
    // malformed filter reddens schema-invalid.
    let bad = std::ffi::CString::new("(service.id=").unwrap();
    assert_eq!(
        modukit_embed_find_services(bad.as_ptr(), std::ptr::null_mut(), 0, &raw mut len),
        codec::NEG_SCHEMA_INVALID
    );
    // undeclared property: empty result (0 bytes), never an error (liar family).
    let none = std::ffi::CString::new("(ghost=x)").unwrap();
    assert_eq!(
        modukit_embed_find_services(none.as_ptr(), std::ptr::null_mut(), 0, &raw mut len),
        0
    );
    assert_eq!(len, 0);
}

#[test]
fn events_encode_walk_resume_and_refuse_a_future_cursor() {
    let _serial = ambient_lock();
    let marker = format!(
        "embed-unit-marker-{}",
        NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed)
    );
    let seq = ambient()
        .0
        .observatory()
        .emit(ObsEvent::Marker(marker.clone()));
    let mut len = 0usize;
    let mut cursor = 0u64;
    assert_eq!(
        modukit_introspect_events(
            0,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &raw mut cursor
        ),
        codec::NEG_SCHEMA_INVALID
    );
    let need = modukit_introspect_events(0, std::ptr::null_mut(), 0, &raw mut len, &raw mut cursor);
    assert!(need > 0 && len >= 28, "at least one whole record");
    assert_eq!(cursor, 0, "the size query consumes nothing");
    let mut buf = vec![0u8; len];
    let written = modukit_introspect_events(
        0,
        buf.as_mut_ptr(),
        buf.len(),
        &raw mut len,
        &raw mut cursor,
    ) as usize;
    assert!(written > 0);
    assert!(cursor >= seq, "the cursor rode past the copied records");
    let mut off = 0usize;
    let mut found = false;
    while off + 28 <= written {
        let kind = i32::from_le_bytes(buf[off..off + 4].try_into().unwrap());
        let rseq = u64::from_le_bytes(buf[off + 4..off + 12].try_into().unwrap());
        let plen = u64::from_le_bytes(buf[off + 20..off + 28].try_into().unwrap()) as usize;
        if kind == 5 && buf[off + 28..off + 28 + plen] == *marker.as_bytes() {
            found = true;
            assert_eq!(rseq, seq);
        }
        off += 28 + plen;
    }
    assert!(found, "the marker rode the documented LE record codec");
    assert_eq!(off, written, "records tile the buffer exactly");
    assert_eq!(
        modukit_introspect_events(
            u64::MAX,
            std::ptr::null_mut(),
            0,
            &raw mut len,
            &raw mut cursor
        ),
        codec::NEG_EPOCH_EXPIRED
    );
}

#[test]
fn guard_catches_panics_so_nothing_unwinds_into_c() {
    let _serial = ambient_lock();
    let answer = std::panic::catch_unwind(|| codec::guard(|| panic!("boundary probe panic")));
    assert!(answer.is_ok(), "guard itself must not unwind");
    assert_eq!(answer.unwrap(), codec::NEG_KERNEL_BUG);
}

#[test]
fn config_gate_returns_config_invalid_for_corrupt_root() {
    let root = std::env::temp_dir().join(format!("modukit-embed-h8-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let slot = root.join("com.acme.b");
    std::fs::create_dir_all(&slot).unwrap();
    std::fs::write(slot.join("config.toml"), "k = [bad").unwrap();
    let k = Kernel::with_clock_and_executor_at_root(
        crate::clock::Clock::new(crate::clock::ClockDomain::Real),
        Box::new(crate::executor::DlopenExecutor::new()),
        root.clone(),
    );
    assert_eq!(
        crate::embed::config_gate(&k),
        Err(codec::NEG_CONFIG_INVALID)
    );
    let _ = std::fs::remove_dir_all(&root);
}
