//! D16 recorder (O5b): an ordinary bus subscriber writing MCAP with the
//! O5a self-describing header. Records store delivered bytes verbatim
//! (never re-encoded); LOSSY losses reported by the recorder's own
//! receivers go to a separate gap-statistics stream. The topic allowlist is
//! explicit and defaults empty (D16 "default nothing"); export gating
//! mirrors the bridge gates when lane B lands.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::Path;

use mcap::records::{MessageHeader, Metadata};
use mcap::{Attachment, MessageStream, Writer};
use modukit_core::bus::Receiver;
use modukit_core::identity::TopicId;
use modukit_core::introspect::LedgerDump;
use modukit_core::kernel::Kernel;
use modukit_core::topic::QoS;

/// The separate gap-statistics stream channel (D16 honest absence).
pub const GAP_TOPIC: &str = "org.modukit.recorder.gaps";
const HEADER_METADATA: &str = "modukit.header";
const FDSET_ATTACHMENT: &str = "org.modukit.runtime.proto.fdset";

struct ChannelState {
    topic_id: TopicId,
    /// Created lazily at the first delivered message so the channel metadata
    /// can carry the QoS the bus actually declared at publish time.
    channel_id: Option<u16>,
    receiver: Receiver,
    last_reported_drops: u64,
    messages: u64,
}

/// Summary returned when the recorder file is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecorderSummary {
    pub messages: u64,
    pub gap_records: u64,
}

/// One open recorder over a live kernel bus.
pub struct Recorder {
    writer: Writer<File>,
    channels: BTreeMap<String, ChannelState>,
    gap_channel: Option<u16>,
    next_sequence: u32,
    messages_written: u64,
    gap_records: u64,
}

impl Recorder {
    /// Create the MCAP file, write the O5a header parts, subscribe to the
    /// explicit allowlist, and return the recorder. An empty allowlist still
    /// writes the self-describing header and records nothing else.
    ///
    /// # Errors
    ///
    /// File creation, MCAP writing, invalid allowlist topic or bus refusal.
    pub fn open(kernel: &Kernel, path: &Path, allowlist: &[String]) -> Result<Self, String> {
        let ledger = kernel
            .registry()
            .acquire::<LedgerDump>()
            .ok_or_else(|| "org.modukit.ledger_dump unavailable".to_string())?;
        let dump = ledger.clone_inner();
        let _ = kernel.registry().release(&ledger);
        let header = dump.header();
        let fdset = dump.contract_ledger();

        let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
        let options = mcap::WriteOptions::new()
            .profile("modukit")
            .library(format!("modukit-runtime/{}", env!("CARGO_PKG_VERSION")));
        let mut writer =
            Writer::with_options(file, options).map_err(|e| format!("mcap writer: {e}"))?;

        let mut metadata = BTreeMap::new();
        metadata.insert("host_id".to_string(), header.host_id.clone());
        metadata.insert("abi_version".to_string(), header.abi_version.to_string());
        metadata.insert("clock_domain".to_string(), header.clock_domain.clone());
        metadata.insert(
            "manifest_count".to_string(),
            header.manifests.len().to_string(),
        );
        for (index, snapshot) in header.manifests.iter().enumerate() {
            metadata.insert(format!("manifest.{index}.source"), snapshot.source.clone());
            metadata.insert(
                format!("manifest.{index}.bytes"),
                snapshot.bytes.len().to_string(),
            );
        }
        metadata.insert("fdset_bytes".to_string(), fdset.len().to_string());
        writer
            .write_metadata(&Metadata {
                name: HEADER_METADATA.to_string(),
                metadata,
            })
            .map_err(|e| format!("mcap header metadata: {e}"))?;

        let now = kernel.clock().now().raw();
        writer
            .attach(&Attachment {
                log_time: now,
                create_time: now,
                name: FDSET_ATTACHMENT.to_string(),
                media_type: "application/x-protobuf-file-descriptor-set".to_string(),
                data: Cow::Borrowed(&fdset),
            })
            .map_err(|e| format!("mcap fdset attachment: {e}"))?;
        for (index, snapshot) in header.manifests.iter().enumerate() {
            writer
                .attach(&Attachment {
                    log_time: now,
                    create_time: now,
                    name: format!("manifest.{index}"),
                    media_type: "application/toml".to_string(),
                    data: Cow::Borrowed(&snapshot.bytes),
                })
                .map_err(|e| format!("mcap manifest.{index} attachment: {e}"))?;
        }

        let mut channels = BTreeMap::new();
        let topics: BTreeSet<String> = allowlist.iter().cloned().collect();
        for topic in topics {
            let topic_id = TopicId::try_new(topic.clone())
                .map_err(|e| format!("bad allow-topic {topic:?}: {e:?}"))?;
            let receiver = kernel
                .bus()
                .subscribe(&topic_id)
                .map_err(|e| format!("subscribe {topic}: {e:?}"))?;
            channels.insert(
                topic,
                ChannelState {
                    topic_id,
                    channel_id: None,
                    receiver,
                    last_reported_drops: 0,
                    messages: 0,
                },
            );
        }

        Ok(Self {
            writer,
            channels,
            gap_channel: None,
            next_sequence: 0,
            messages_written: 0,
            gap_records: 0,
        })
    }

    /// Drain every subscribed receiver into the file and report new LOSSY
    /// gaps on the separate gap channel. Returns the number of messages
    /// written by this pump.
    ///
    /// # Errors
    ///
    /// Any MCAP write error.
    pub fn pump(&mut self, kernel: &Kernel, now_ns: u64) -> Result<usize, String> {
        let mut written = 0usize;
        for (topic, state) in self.channels.iter_mut() {
            while let Some(value) = state.receiver.try_recv() {
                let channel_id = match state.channel_id {
                    Some(id) => id,
                    None => {
                        let qos = kernel.bus().topic_qos(&state.topic_id).unwrap_or_default();
                        let mut metadata = BTreeMap::new();
                        metadata.insert("qos".to_string(), qos.to_string());
                        let id = self
                            .writer
                            .add_channel(0, topic, "application/octet-stream", &metadata)
                            .map_err(|e| format!("mcap channel {topic}: {e}"))?;
                        state.channel_id = Some(id);
                        id
                    }
                };
                let header = MessageHeader {
                    channel_id,
                    sequence: self.next_sequence,
                    log_time: now_ns,
                    publish_time: now_ns,
                };
                self.writer
                    .write_to_known_channel(&header, &value)
                    .map_err(|e| format!("mcap message {topic}: {e}"))?;
                self.next_sequence = self.next_sequence.wrapping_add(1);
                state.messages += 1;
                written += 1;
            }
            let total = state.receiver.drops();
            if total > state.last_reported_drops {
                let dropped = total - state.last_reported_drops;
                state.last_reported_drops = total;
                let channel_metadata: BTreeMap<String, String> = BTreeMap::new();
                if self.gap_channel.is_none() {
                    let id = self
                        .writer
                        .add_channel(0, GAP_TOPIC, "text/plain", &channel_metadata)
                        .map_err(|e| format!("mcap gap channel: {e}"))?;
                    self.gap_channel = Some(id);
                }
                let Some(gap_id) = self.gap_channel else {
                    return Err("gap channel missing after attach".to_string());
                };
                let line = format!("topic={topic} dropped={dropped} total={total}\n");
                let header = MessageHeader {
                    channel_id: gap_id,
                    sequence: self.next_sequence,
                    log_time: now_ns,
                    publish_time: now_ns,
                };
                self.writer
                    .write_to_known_channel(&header, line.as_bytes())
                    .map_err(|e| format!("mcap gap record: {e}"))?;
                self.next_sequence = self.next_sequence.wrapping_add(1);
                self.gap_records += 1;
            }
        }
        self.messages_written += written as u64;
        Ok(written)
    }

    /// Final drain + gap stats + MCAP summary/footer.
    ///
    /// # Errors
    ///
    /// Any MCAP write error.
    pub fn finish(mut self, kernel: &Kernel, now_ns: u64) -> Result<RecorderSummary, String> {
        let _ = self.pump(kernel, now_ns)?;
        self.writer
            .finish()
            .map_err(|e| format!("mcap finish: {e}"))?;
        Ok(RecorderSummary {
            messages: self.messages_written,
            gap_records: self.gap_records,
        })
    }
}

/// One attachment read back from an MCAP file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedAttachment {
    pub name: String,
    pub media_type: String,
    pub bytes: Vec<u8>,
}

/// One parsed gap-statistics record read back from the gap channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapRecord {
    pub topic: String,
    pub dropped: u64,
    pub total: u64,
}

/// Headless read-back report (mcap crate's own reader).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    pub metadata: BTreeMap<String, BTreeMap<String, String>>,
    pub attachments: Vec<VerifiedAttachment>,
    pub messages: BTreeMap<String, u64>,
    pub payloads: Vec<(String, Vec<u8>)>,
    pub gaps: Vec<GapRecord>,
}

/// One stored data message as the replay layer reads it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedMessage {
    pub topic: String,
    pub qos: QoS,
    pub sequence: u32,
    pub log_time: u64,
    pub publish_time: u64,
    pub data: Vec<u8>,
}

/// The replay-facing read-back of an MCAP file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedLog {
    pub metadata: BTreeMap<String, BTreeMap<String, String>>,
    pub messages: Vec<RecordedMessage>,
}

fn parse_qos(text: &str) -> QoS {
    if let Some(rest) = text.strip_prefix("lossy(")
        && let Some(n) = rest.strip_suffix(')').and_then(|n| n.parse::<u32>().ok())
    {
        return QoS::Lossy(n);
    }
    match text {
        "keep-all" => QoS::KeepAll,
        "bounded" => QoS::Bounded,
        _ => QoS::LatestValue,
    }
}

/// Read the header metadata and all stored messages in file order. The
/// channel metadata `qos` O5b records travels back with each message so
/// replay can re-enter the bus with the file's declared QoS.
///
/// # Errors
///
/// Unreadable file, invalid MCAP structure, or missing summary.
pub fn read_log(path: &Path) -> Result<RecordedLog, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let summary = mcap::read::Summary::read(&bytes)
        .map_err(|e| format!("mcap summary: {e}"))?
        .ok_or_else(|| format!("{} carries no mcap summary", path.display()))?;
    let mut metadata = BTreeMap::new();
    for index in &summary.metadata_indexes {
        let record = mcap::read::metadata(&bytes, index)
            .map_err(|e| format!("mcap metadata record: {e}"))?;
        metadata.insert(record.name, record.metadata);
    }
    let mut messages = Vec::new();
    for message in MessageStream::new(&bytes).map_err(|e| format!("mcap message stream: {e}"))? {
        let message = message.map_err(|e| format!("mcap message: {e}"))?;
        let qos = message
            .channel
            .metadata
            .get("qos")
            .map(|text| parse_qos(text))
            .unwrap_or_default();
        messages.push(RecordedMessage {
            topic: message.channel.topic.clone(),
            qos,
            sequence: message.sequence,
            log_time: message.log_time,
            publish_time: message.publish_time,
            data: message.data.into_owned(),
        });
    }
    Ok(RecordedLog { metadata, messages })
}

/// Parse an MCAP file with the mcap crate's reader and return its header
/// metadata, attachments, per-topic message counts and gap records.
///
/// # Errors
///
/// Unreadable file, invalid MCAP structure, or missing summary.
pub fn verify(path: &Path) -> Result<VerifyReport, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let summary = mcap::read::Summary::read(&bytes)
        .map_err(|e| format!("mcap summary: {e}"))?
        .ok_or_else(|| format!("{} carries no mcap summary", path.display()))?;

    let mut metadata = BTreeMap::new();
    for index in &summary.metadata_indexes {
        let record = mcap::read::metadata(&bytes, index)
            .map_err(|e| format!("mcap metadata record: {e}"))?;
        metadata.insert(record.name, record.metadata);
    }
    let mut attachments = Vec::new();
    for index in &summary.attachment_indexes {
        let attachment = mcap::read::attachment(&bytes, index)
            .map_err(|e| format!("mcap attachment record: {e}"))?;
        attachments.push(VerifiedAttachment {
            name: attachment.name,
            media_type: attachment.media_type,
            bytes: attachment.data.into_owned(),
        });
    }
    let mut messages = BTreeMap::new();
    let mut payloads = Vec::new();
    let mut gaps = Vec::new();
    for message in MessageStream::new(&bytes).map_err(|e| format!("mcap message stream: {e}"))? {
        let message = message.map_err(|e| format!("mcap message: {e}"))?;
        let topic = message.channel.topic.clone();
        *messages.entry(topic.clone()).or_insert(0) += 1;
        if topic != GAP_TOPIC {
            payloads.push((topic.clone(), message.data.to_vec()));
        }
        if topic == GAP_TOPIC {
            let text = String::from_utf8_lossy(&message.data);
            for line in text.lines() {
                let mut gap_topic = None;
                let mut dropped = None;
                let mut total = None;
                for pair in line.split_whitespace() {
                    if let Some(value) = pair.strip_prefix("topic=") {
                        gap_topic = Some(value.to_string());
                    } else if let Some(value) = pair.strip_prefix("dropped=") {
                        dropped = value.parse::<u64>().ok();
                    } else if let Some(value) = pair.strip_prefix("total=") {
                        total = value.parse::<u64>().ok();
                    }
                }
                if let (Some(topic), Some(dropped), Some(total)) = (gap_topic, dropped, total) {
                    gaps.push(GapRecord {
                        topic,
                        dropped,
                        total,
                    });
                }
            }
        }
    }
    Ok(VerifyReport {
        metadata,
        attachments,
        messages,
        payloads,
        gaps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use modukit_core::clock::{Clock, ClockDomain};
    use modukit_core::introspect::{HostHeader, ManifestSnapshot};
    use modukit_core::topic::QoS;

    #[test]
    fn recorder_roundtrips_header_messages_and_lossy_gaps() {
        let kernel = Kernel::with_clock(Clock::new(ClockDomain::Step));
        kernel.set_contract_ledger(b"fdset-bytes".to_vec());
        kernel.set_host_header(HostHeader {
            manifests: vec![ManifestSnapshot {
                source: "unit.toml".to_string(),
                bytes: b"id = \"com.test.x\"\n".to_vec(),
            }],
            host_id: "test-host".to_string(),
            abi_version: 4,
            clock_domain: "step".to_string(),
        });
        let dir = std::env::temp_dir().join(format!("mk-rec-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("session.mcap");
        let allow = vec!["com.test.rec.topic".to_string()];
        let mut recorder = Recorder::open(&kernel, &path, &allow).expect("open recorder");

        let topic = TopicId::new("com.test.rec.topic".to_string());
        for i in 0..5u8 {
            kernel.bus().publish(&topic, QoS::Lossy(2), vec![i]);
        }
        kernel.clock().advance(std::time::Duration::from_millis(7));
        recorder
            .pump(&kernel, kernel.clock().now().raw())
            .expect("pump messages");
        let summary = recorder
            .finish(&kernel, kernel.clock().now().raw())
            .expect("finish file");
        assert_eq!(summary.messages, 2);
        assert_eq!(summary.gap_records, 1);

        let report = verify(&path).expect("read back");
        let header = report
            .metadata
            .get(HEADER_METADATA)
            .expect("header metadata");
        assert_eq!(header.get("host_id").map(String::as_str), Some("test-host"));
        assert_eq!(header.get("abi_version").map(String::as_str), Some("4"));
        assert_eq!(header.get("clock_domain").map(String::as_str), Some("step"));
        assert_eq!(header.get("manifest_count").map(String::as_str), Some("1"));
        assert!(
            report
                .attachments
                .iter()
                .any(|a| { a.name == FDSET_ATTACHMENT && a.bytes == b"fdset-bytes" })
        );
        assert!(
            report
                .attachments
                .iter()
                .any(|a| { a.name == "manifest.0" && a.bytes == b"id = \"com.test.x\"\n" })
        );
        assert_eq!(report.messages.get("com.test.rec.topic"), Some(&2));
        assert_eq!(
            report.gaps,
            vec![GapRecord {
                topic: "com.test.rec.topic".to_string(),
                dropped: 3,
                total: 3,
            }]
        );
        let log = read_log(&path).expect("read messages back");
        let data: Vec<&RecordedMessage> = log
            .messages
            .iter()
            .filter(|m| m.topic == "com.test.rec.topic")
            .collect();
        assert_eq!(data.len(), 2);
        assert!(data.iter().all(|m| m.qos == QoS::Lossy(2)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
