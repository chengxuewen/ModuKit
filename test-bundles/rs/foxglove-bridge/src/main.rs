//! The B-lane Foxglove WebSocket bridge bundle (D61/D124).
//!
//! It is an ordinary `exe` bundle: the host spawns this binary with the
//! control socket on fd 0. It speaks the frozen `proc_wire` handshake
//! (HELLO with the bus capability), subscribes during the START window to
//! its mapped export topics, ACKs, and then runs the embedded foxglove-sdk
//! WebSocket server while receiving DELIVER frames on the control socket.
//!
//! The bridge boundary copies bytes as delivered; no zero-copy crosses it.
//! Writeback is intentionally absent (no import topics, no server
//! capabilities), which is the read-only-by-construction end of D61(c).

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::os::fd::FromRawFd;
use std::os::unix::net::UnixStream;
use std::sync::Arc;

use foxglove::{ChannelBuilder, RawChannel, Schema, WebSocketServer};
use modukit_core::abi::ABI_VERSION;
use modukit_core::proc_wire::{
    self, FWD_SUB, HELLO_CAP_BUS_V2, Hello, MSG_ACK, MSG_DELIVER, MSG_HELLO, MSG_START, MSG_STOP,
};

mod identity {
    include!(concat!(env!("OUT_DIR"), "/bundle_identity.rs"));
}
use identity::{BUNDLE_ID, BUNDLE_VERSION};

/// Per-bridge type-mapping and QoS-translation table (D11/D61(d)). Only
/// these source topics are subscribed; the host export gate enforces the
/// manifest allowlist independently.
struct Mapping {
    source: &'static str,
    topic: &'static str,
    schema_name: &'static str,
    schema: &'static str,
    qos: &'static str,
}

const MAPPINGS: &[Mapping] = &[Mapping {
    source: "com.example.bridge.signal",
    topic: "/modukit/bridge/signal",
    schema_name: "modukit.BridgeSignal",
    schema: r#"{"type":"object","properties":{"seq":{"type":"integer"},"capture_ts":{"type":"integer"},"value":{"type":"integer"}},"required":["seq","capture_ts","value"]}"#,
    qos: "latest-value",
}];

fn die(code: i32, message: &str) -> ! {
    eprintln!("foxglove-bridge: {message}");
    std::process::exit(code)
}

fn parse_fd() -> i32 {
    let mut fd = 0i32;
    for arg in std::env::args().skip(1) {
        if let Some(rest) = arg.strip_prefix("--fd=") {
            fd = rest.parse().unwrap_or_else(|_| die(2, "bad --fd value"));
        }
    }
    fd
}

fn cstr_to_string(ptr: *const std::ffi::c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: BUNDLE_ID/BUNDLE_VERSION are NUL-terminated C strings in rodata.
    unsafe { std::ffi::CStr::from_ptr(ptr) }
        .to_str()
        .unwrap_or_else(|_| die(3, "bundle identity is not UTF-8"))
        .to_string()
}

fn build_channel(mapping: &Mapping) -> Arc<RawChannel> {
    let mut metadata = BTreeMap::new();
    metadata.insert(
        "modukit.source_topic".to_string(),
        mapping.source.to_string(),
    );
    metadata.insert("modukit.qos".to_string(), mapping.qos.to_string());
    let schema = Schema::new(
        mapping.schema_name,
        "jsonschema",
        mapping.schema.as_bytes().to_vec(),
    );
    ChannelBuilder::new(mapping.topic)
        .message_encoding("json")
        .schema(Some(schema))
        .metadata(metadata)
        .build_raw()
        .unwrap_or_else(|err| die(9, &format!("channel build: {err}")))
}

fn main() {
    let fd = parse_fd();
    // SAFETY: the supervising host injected the control socket at this
    // inherited descriptor (the `--fd=N` convention, modules/01 §2).
    let mut control = unsafe { UnixStream::from_raw_fd(fd) };
    let hello = Hello {
        abi: ABI_VERSION,
        id: cstr_to_string(BUNDLE_ID.as_ptr()),
        version: cstr_to_string(BUNDLE_VERSION.as_ptr()),
        name: "foxglove-bridge".to_string(),
        caps: HELLO_CAP_BUS_V2,
    };
    if proc_wire::write_frame(
        &mut control,
        MSG_HELLO,
        &proc_wire::hello_payload_caps(&hello),
    )
    .is_err()
    {
        die(4, "control closed before HELLO");
    }

    // START: start the WebSocket server + create the mapped channels, then
    // subscribe to the source topics during the documented START window.
    let (ver, kind, payload) = match proc_wire::read_frame(&mut control) {
        Ok(frame) => frame,
        Err(err) => die(5, &format!("control read before START: {err}")),
    };
    if ver != proc_wire::WIRE_VERSION || kind != MSG_START || !payload.is_empty() {
        die(6, "expected START frame before start-window work");
    }
    let port = std::env::var("MODUKIT_BRIDGE_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(0);
    let _server = WebSocketServer::new()
        .name("modukit-bridge")
        .bind("127.0.0.1", port)
        .start_blocking()
        .unwrap_or_else(|err| die(7, &format!("foxglove server start: {err}")));
    let mut channels: HashMap<&'static str, Arc<RawChannel>> = HashMap::new();
    for mapping in MAPPINGS {
        channels.insert(mapping.source, build_channel(mapping));
        let fwd = proc_wire::Forward {
            op: FWD_SUB,
            topic: mapping.source.to_string(),
            qos: 0,
            value: Vec::new(),
        };
        if proc_wire::write_frame(
            &mut control,
            proc_wire::MSG_FORWARD,
            &proc_wire::forward_payload(&fwd),
        )
        .is_err()
        {
            die(10, "control closed while subscribing to export topic");
        }
    }
    if let Ok(path) = std::env::var("MODUKIT_BRIDGE_PORT_FILE") {
        let tmp = format!("{path}.tmp");
        let text = format!("{}\n", _server.port());
        if let Err(err) = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &path)) {
            die(8, &format!("write port file: {err}"));
        }
    }
    if proc_wire::write_frame(&mut control, MSG_ACK, &proc_wire::ack_payload(0)).is_err() {
        die(11, "control closed before START ACK");
    }

    // Steady loop: DELIVER frames feed the mapped Foxglove channels; STOP
    // is acknowledged and exits cooperatively.
    loop {
        let (ver, kind, payload) = match proc_wire::read_frame(&mut control) {
            Ok(frame) => frame,
            Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => return,
            Err(err) => die(13, &format!("control read: {err}")),
        };
        if ver != proc_wire::WIRE_VERSION {
            die(14, "foreign wire version on steady control frame");
        }
        match kind {
            MSG_DELIVER => {
                let Some(delivery) = proc_wire::parse_deliver(&payload) else {
                    die(15, "malformed DELIVER payload");
                };
                if let Some(channel) = channels.get(delivery.topic.as_str()) {
                    channel.log(&delivery.value);
                }
            }
            MSG_STOP => {
                if !payload.is_empty() {
                    die(16, "STOP carries payload");
                }
                let _ = proc_wire::write_frame(&mut control, MSG_ACK, &proc_wire::ack_payload(0));
                return;
            }
            _ => {} // forward-compatible silence
        }
    }
}
