//! D16 / O6 replay: a virtual publisher re-enters recorded bus values.
//!
//! Two separate axes: `Pacing` is a replay-layer knob (`realtime` wall
//! pacing | `burst` bus-max | `step` one message at a time), while the kernel
//! clock domain is the shipped three (`Real | Sim | Step`) read from the
//! file header. The virtual publisher re-publishes the stored envelope bytes
//! verbatim (D42: the bus never inspects a payload) and announces a fresh
//! replay-local `seq` per message; `capture_ts` inside the payload survives
//! untouched. Wall-clock timing is explicitly not preserved.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use modukit_core::clock::ClockDomain;
use modukit_core::identity::TopicId;
use modukit_core::kernel::Kernel;
use modukit_core::topic::QoS;

use crate::recorder::{self, GAP_TOPIC, RecordedMessage};

/// Replay-layer pacing knob, independent of the kernel clock domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pacing {
    /// Wall pacing at the recorded timestamp deltas.
    Realtime,
    /// Bus-max: publish every message without waiting.
    Burst,
    /// One message per delivery call, under the dial.
    Step,
}

impl Pacing {
    /// Parse the CLI spelling (`realtime` | `burst` | `step`).
    ///
    /// # Errors
    ///
    /// Unknown pacing name.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "realtime" => Ok(Self::Realtime),
            "burst" => Ok(Self::Burst),
            "step" => Ok(Self::Step),
            other => Err(format!(
                "bad pacing {other:?} (expected realtime | burst | step)"
            )),
        }
    }

    /// The CLI spelling.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Realtime => "realtime",
            Self::Burst => "burst",
            Self::Step => "step",
        }
    }
}

/// One replayed message as the virtual publisher announces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayMessage {
    /// Replay-local sequence, rewritten from the recording's own sequence.
    pub seq: u64,
    pub topic: String,
    pub qos: QoS,
    /// Envelope bytes re-entered verbatim.
    pub data: Vec<u8>,
}

/// What a replay run produced (test harness shape).
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayReport {
    pub messages: Vec<ReplayMessage>,
    pub clock_domain: ClockDomain,
}

/// A replay cursor over one recorded MCAP file.
pub struct Replay {
    messages: Vec<RecordedMessage>,
    pacing: Pacing,
    clock_domain: ClockDomain,
    index: usize,
    next_seq: u64,
    last_log_time: Option<u64>,
    last_wall: Option<Instant>,
}

impl Replay {
    /// Open a recorded file for replay. The kernel clock domain is read from
    /// the O5a header; the pacing knob is separate.
    ///
    /// # Errors
    ///
    /// Unreadable file, invalid MCAP structure, or a missing/invalid recorded
    /// clock domain.
    pub fn open(path: &Path, pacing: Pacing) -> Result<Self, String> {
        let log = recorder::read_log(path)?;
        let header = log
            .metadata
            .get("modukit.header")
            .ok_or_else(|| format!("{} carries no modukit.header metadata", path.display()))?;
        let clock_domain = match header.get("clock_domain").map(String::as_str) {
            Some("real") => ClockDomain::Real,
            Some("step") => ClockDomain::Step,
            Some("sim") => ClockDomain::Sim,
            other => {
                return Err(format!(
                    "{} carries invalid clock_domain {other:?}",
                    path.display()
                ));
            }
        };
        let messages = log
            .messages
            .into_iter()
            .filter(|message| message.topic != GAP_TOPIC)
            .collect();
        Ok(Self {
            messages,
            pacing,
            clock_domain,
            index: 0,
            next_seq: 1,
            last_log_time: None,
            last_wall: None,
        })
    }

    /// The recorded kernel clock domain in force at capture time.
    #[must_use]
    pub const fn clock_domain(&self) -> ClockDomain {
        self.clock_domain
    }

    /// The replay-layer pacing knob.
    #[must_use]
    pub const fn pacing(&self) -> Pacing {
        self.pacing
    }

    /// The recorded topics in file order.
    #[must_use]
    pub fn topics(&self) -> BTreeSet<String> {
        self.messages
            .iter()
            .map(|message| message.topic.clone())
            .collect()
    }

    /// Deliver the next recorded message onto the kernel's bus.
    ///
    /// # Errors
    ///
    /// Invalid topic id in the recording.
    pub fn next(&mut self, kernel: &Kernel) -> Result<Option<ReplayMessage>, String> {
        let Some(message) = self.messages.get(self.index).cloned() else {
            return Ok(None);
        };
        self.index += 1;

        let delta_ns = match self.last_log_time {
            Some(previous) => message.log_time.saturating_sub(previous),
            None => 0,
        };
        self.last_log_time = Some(message.log_time);

        match self.pacing {
            Pacing::Realtime => {
                if delta_ns > 0
                    && let Some(previous) = self.last_wall
                {
                    let target = Duration::from_nanos(delta_ns);
                    let elapsed = previous.elapsed();
                    if target > elapsed {
                        std::thread::sleep(target - elapsed);
                    }
                }
                self.last_wall = Some(Instant::now());
            }
            Pacing::Burst | Pacing::Step => {
                if delta_ns > 0
                    && matches!(
                        kernel.clock().domain(),
                        ClockDomain::Step | ClockDomain::Sim
                    )
                {
                    let _ = kernel.clock().advance(Duration::from_nanos(delta_ns));
                }
            }
        }

        let seq = self.next_seq;
        self.next_seq += 1;
        let topic_id = TopicId::try_new(message.topic.clone())
            .map_err(|e| format!("recorded topic {:?}: {e:?}", message.topic))?;
        kernel
            .bus()
            .publish(&topic_id, message.qos, message.data.clone());
        Ok(Some(ReplayMessage {
            seq,
            topic: message.topic,
            qos: message.qos,
            data: message.data,
        }))
    }

    /// Deliver every remaining recorded message (test harness shape).
    ///
    /// # Errors
    ///
    /// Invalid topic id in the recording.
    #[cfg(test)]
    pub fn run_all(&mut self, kernel: &Kernel) -> Result<ReplayReport, String> {
        let mut messages = Vec::new();
        while let Some(message) = self.next(kernel)? {
            messages.push(message);
        }
        Ok(ReplayReport {
            messages,
            clock_domain: self.clock_domain,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::Recorder;
    use modukit_core::clock::Clock;
    use modukit_core::introspect::{HostHeader, ManifestSnapshot};

    const TOPIC: &str = "com.test.replay.topic";

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("mk-replay-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn fixture_kernel(domain: ClockDomain) -> Kernel {
        let kernel = Kernel::with_clock(Clock::new(domain));
        kernel.set_contract_ledger(b"fdset".to_vec());
        kernel.set_host_header(HostHeader {
            manifests: vec![ManifestSnapshot {
                source: "replay.toml".to_string(),
                bytes: b"id = \"com.test.replay\"\n".to_vec(),
            }],
            host_id: "replay-host".to_string(),
            abi_version: 4,
            clock_domain: match domain {
                ClockDomain::Real => "real",
                ClockDomain::Step => "step",
                ClockDomain::Sim => "sim",
            }
            .to_string(),
        });
        kernel
    }

    fn envelope(capture_ts: i64, body: &str) -> Vec<u8> {
        let mut bytes = capture_ts.to_le_bytes().to_vec();
        bytes.extend_from_slice(body.as_bytes());
        bytes
    }

    fn record_step_session(path: &Path) -> Vec<Vec<u8>> {
        let kernel = fixture_kernel(ClockDomain::Step);
        let allow = vec![TOPIC.to_string()];
        let mut recorder = Recorder::open(&kernel, path, &allow).expect("open recorder");
        let topic = TopicId::new(TOPIC.to_string());
        let originals = (0..4)
            .map(|i| {
                envelope(
                    1_700_000_000_000_000_000 + i * 1_000_000,
                    &format!("frame-{i}"),
                )
            })
            .collect::<Vec<_>>();
        for payload in &originals {
            kernel
                .bus()
                .publish(&topic, QoS::Lossy(64), payload.clone());
            kernel.clock().advance(Duration::from_millis(25));
            recorder
                .pump(&kernel, kernel.clock().now().raw())
                .expect("pump");
        }
        recorder
            .finish(&kernel, kernel.clock().now().raw())
            .expect("finish");
        originals
    }

    #[test]
    fn burst_replay_preserves_envelopes_capture_ts_order_and_rewrites_seq() {
        let dir = scratch("burst");
        let path = dir.join("step-session.mcap");
        let originals = record_step_session(&path);
        let log = recorder::read_log(&path).expect("read log");
        let recorded_seqs: Vec<u32> = log.messages.iter().map(|m| m.sequence).collect();
        assert!(log.messages.iter().all(|m| m.qos == QoS::Lossy(64)));

        let replay_kernel = fixture_kernel(ClockDomain::Step);
        let topic = TopicId::new(TOPIC.to_string());
        let mut receiver = replay_kernel.bus().subscribe(&topic).expect("subscribe");
        let mut replay = Replay::open(&path, Pacing::Burst).expect("open replay");
        assert_eq!(replay.clock_domain(), ClockDomain::Step);
        assert_eq!(replay.pacing(), Pacing::Burst);
        let report = replay.run_all(&replay_kernel).expect("replay burst");
        assert_eq!(report.messages.len(), originals.len());

        // (1) envelope bytes identical, (2) capture_ts preserved, ordering
        // preserved on the consumer side; (3) seq rewritten to replay-local
        // values, never the recording's own sequence.
        let mut observed = Vec::new();
        while let Some(bytes) = receiver.try_recv() {
            observed.push(bytes);
        }
        assert_eq!(
            observed, originals,
            "consumer sees identical envelopes in order"
        );
        let seqs: Vec<u64> = report.messages.iter().map(|m| m.seq).collect();
        assert_eq!(seqs, vec![1, 2, 3, 4]);
        assert_eq!(recorded_seqs, vec![0, 1, 2, 3]);
        assert_ne!(
            seqs.iter().map(|s| *s as u32).collect::<Vec<_>>(),
            recorded_seqs
        );
        for (message, original) in report.messages.iter().zip(originals.iter()) {
            assert_eq!(&message.data, original);
            let capture_ts =
                i64::from_le_bytes(message.data[..8].try_into().expect("capture_ts prefix"));
            assert!(capture_ts >= 1_700_000_000_000_000_000);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn step_pacing_under_the_dial_delivers_one_message_per_turn() {
        let dir = scratch("step");
        let path = dir.join("step-session.mcap");
        let originals = record_step_session(&path);
        let replay_kernel = fixture_kernel(ClockDomain::Step);
        let mut replay = Replay::open(&path, Pacing::Step).expect("open replay");

        let mut seen_clock = Vec::new();
        let mut seen = Vec::new();
        while let Some(message) = replay.next(&replay_kernel).expect("step one") {
            seen_clock.push(replay_kernel.clock().now().raw());
            seen.push(message.data);
        }
        assert_eq!(seen, originals);
        assert_eq!(seen_clock, vec![0, 25_000_000, 50_000_000, 75_000_000]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn realtime_pacing_waits_out_the_recorded_wall_delta() {
        let dir = scratch("realtime");
        let path = dir.join("step-session.mcap");
        let _ = record_step_session(&path);
        let replay_kernel = fixture_kernel(ClockDomain::Real);
        let mut replay = Replay::open(&path, Pacing::Realtime).expect("open replay");
        let started = Instant::now();
        let report = replay.run_all(&replay_kernel).expect("replay realtime");
        assert_eq!(report.messages.len(), 4);
        assert!(
            started.elapsed() >= Duration::from_millis(60),
            "realtime pacing should wait the three 25ms recorded deltas"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
