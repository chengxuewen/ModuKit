//! B5 host-owned log sink: drain Observable Log events to an explicit file
//! (append mode) and optionally mirror each line to stderr.
//!
//! The sink is an ordinary downstream consumer of the observatory ring
//! (`Observatory::tail`), so it needs no private kernel door. Records are one
//! JSON object per line carrying level, seq, time, component and message;
//! rotation is external (logrotate/systemd/journald), never in-host.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;

use modukit_core::events::ObsEvent;
use modukit_core::kernel::Kernel;

pub struct LogSink {
    file: File,
    cursor: u64,
    stderr: bool,
}

impl LogSink {
    /// Open the explicit log file at boot (append/create). An unwritable path
    /// is a clear startup refusal.
    ///
    /// # Errors
    ///
    /// Human-readable path/open failure.
    pub fn open(path: &Path, stderr: bool) -> Result<Self, String> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| format!("log sink {}: {e}", path.display()))?;
        Ok(Self {
            file,
            cursor: 0,
            stderr,
        })
    }

    /// Drain new `Log` records from the observatory ring in sequence order and
    /// append them to the file (and stderr when enabled).
    ///
    /// # Errors
    ///
    /// Write/flush refusal from the sink file.
    pub fn pump(&mut self, kernel: &Kernel) -> Result<(), String> {
        let tail = kernel.observatory().tail(self.cursor);
        if tail.events.is_empty() {
            return Ok(());
        }
        for record in tail.events {
            self.cursor = self.cursor.max(record.seq);
            if let ObsEvent::Log(event) = record.event {
                let line = format!(
                    "{{\"level\":\"{}\",\"seq\":{},\"time\":{},\"component\":\"{}\",\"message\":\"{}\"}}\n",
                    event.level,
                    record.seq,
                    record.ts.raw(),
                    json_escape(&event.component),
                    json_escape(&event.msg),
                );
                self.file
                    .write_all(line.as_bytes())
                    .map_err(|e| format!("log sink write: {e}"))?;
                if self.stderr {
                    eprint!("{line}");
                }
            }
        }
        self.file
            .flush()
            .map_err(|e| format!("log sink flush: {e}"))?;
        Ok(())
    }

    /// Final drain and flush on shutdown.
    ///
    /// # Errors
    ///
    /// Write/flush refusal from the sink file.
    pub fn finish(&mut self, kernel: &Kernel) -> Result<(), String> {
        self.pump(kernel)?;
        self.file
            .flush()
            .map_err(|e| format!("log sink finish: {e}"))
    }
}

fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
