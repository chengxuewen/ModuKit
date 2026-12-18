#![allow(clippy::undocumented_unsafe_blocks)] // H11: test code exempt by rule.
//! D5 / M11: a hung exe runner must not outlive a SIGKILLed host. The
//! standin speaks HELLO + START ack, then blocks in a long sleep without
//! reading the control socket, so socket EOF can never clean it up. A
//! helper copy of this test binary plays the host: it boots a Supervisor,
//! starts the stuck standin, and loops; the parent test SIGKILLs that host
//! and asserts the grandchild is gone (Linux PR_SET_PDEATHSIG = SIGKILL).

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::executor::Supervisor;
use modukit_core::manifest::Manifest;

const ID: &str = "com.example.modukit.stuck";

const STUCK_SRC: &str = r#"
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;

const VER: u8 = 1;

fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = (payload.len() as u32).to_le_bytes().to_vec();
    out.push(VER);
    out.push(kind);
    out.extend_from_slice(payload);
    out
}

fn main() {
    let pidfile = std::env::var("MODUKIT_STUCK_PIDFILE").expect("pidfile env");
    std::fs::write(pidfile, std::process::id().to_string()).expect("write pid");
    let mut fd_num: i32 = 0;
    for a in std::env::args().skip(1) {
        if let Some(rest) = a.strip_prefix("--fd=") {
            fd_num = rest.parse().unwrap_or(0);
        }
    }
    // SAFETY: the supervising host injected the control socket here.
    let mut sock = unsafe { UnixStream::from_raw_fd(fd_num) };
    let mut p = 1u32.to_le_bytes().to_vec();
    for s in ["com.example.modukit.stuck", "0.1.0", "stuck"] {
        p.push(s.len() as u8);
        p.extend_from_slice(s.as_bytes());
    }
    let _ = sock.write_all(&frame(1, &p));
    let _ = sock.flush();
    let mut buf = [0u8; 6];
    loop {
        let mut done = 0;
        while done < buf.len() {
            match sock.read(&mut buf[done..]) {
                Ok(0) | Err(_) => std::process::exit(0),
                Ok(n) => done += n,
            }
        }
        let len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        let mut payload = vec![0u8; len];
        if len > 0 {
            let _ = sock.read_exact(&mut payload);
        }
        if buf[5] == 2 {
            let _ = sock.write_all(&frame(4, &0i32.to_le_bytes()));
            let _ = sock.flush();
            // Hung in a long call: never reads the control socket again, so
            // parent death cannot wake this process through EOF.
            std::thread::sleep(Duration::from_secs(3600));
        }
    }
}
"#;

/// Host-side helper: only runs when the parent test re-executes this binary
/// with MODUKIT_PDEATHSIG_HOST set. Boots one stuck runner and idles until
/// the parent test SIGKILLs this process.
#[test]
fn stuck_runner_host_helper() {
    if std::env::var_os("MODUKIT_PDEATHSIG_HOST").is_none() {
        return;
    }
    let dir = PathBuf::from(std::env::var("MODUKIT_STUCK_DIR").expect("stuck dir env"));
    let manifest = Manifest::from_toml_str(&format!(
        "id = \"{ID}\"\nversion = \"0.1.0\"\n[entry]\nkind = \"exe\"\nartifact = \"{}\"\n",
        dir.join("stuck-runner").display()
    ))
    .expect("stuck manifest parses");
    let id = manifest.id.clone();
    let sup = Supervisor::with_clock(Clock::new(ClockDomain::Step));
    sup.kernel().install(manifest).expect("install stuck");
    sup.kernel().resolve(&id).expect("resolve stuck (HELLO)");
    sup.kernel()
        .start(&id)
        .expect("start stuck (ACK then sleep)");
    std::fs::write(
        std::env::var("MODUKIT_STUCK_READY").expect("ready env"),
        b"ready",
    )
    .expect("write ready marker");
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn build_stuck(dir: &Path) -> Option<PathBuf> {
    std::fs::create_dir_all(dir).ok()?;
    let src = dir.join("stuck.rs");
    std::fs::write(&src, STUCK_SRC).ok()?;
    let bin = dir.join("stuck-runner");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let out = Command::new(&rustc)
        .args(["--edition", "2024", "-o"])
        .arg(&bin)
        .arg(&src)
        .output()
        .ok()?;
    if !out.status.success() {
        eprintln!(
            "SKIPPING: stuck standin build failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        return None;
    }
    Some(bin)
}

fn process_is_live(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => match stat.rsplit_once(") ") {
            Some((_, tail)) => !matches!(
                tail.split_whitespace().next().unwrap_or(""),
                "Z" | "X" | "x"
            ),
            None => true,
        },
        Err(_) => false,
    }
}

#[cfg(unix)]
unsafe extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

#[test]
fn hung_runner_dies_when_the_host_is_sigkilled() {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("mk-pdeathsig-{}-{ts}", std::process::id()));
    let Some(_bin) = build_stuck(&dir) else {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let ready = dir.join("ready");
    let pidfile = dir.join("pid");
    let exe = std::env::current_exe().expect("current test binary");
    let mut host = Command::new(&exe)
        .args([
            "--exact",
            "stuck_runner_host_helper",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("MODUKIT_PDEATHSIG_HOST", "1")
        .env("MODUKIT_STUCK_DIR", &dir)
        .env("MODUKIT_STUCK_PIDFILE", &pidfile)
        .env("MODUKIT_STUCK_READY", &ready)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn host helper");

    let deadline = Instant::now() + Duration::from_secs(10);
    while !(ready.is_file() && pidfile.is_file()) {
        if let Ok(Some(status)) = host.try_wait() {
            let _ = std::fs::remove_dir_all(&dir);
            panic!("host helper exited before the stuck runner was ready: {status}");
        }
        assert!(
            Instant::now() < deadline,
            "host helper never became ready within the deadline"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let child_pid: u32 = std::fs::read_to_string(&pidfile)
        .expect("pidfile readable")
        .trim()
        .parse()
        .expect("pid parses");
    assert!(
        process_is_live(child_pid),
        "the stuck runner must be alive before the host dies"
    );

    // Kill the host process outright; the grandchild's only cleanup would be
    // PR_SET_PDEATHSIG (it is blocked in a sleep, not reading the socket).
    host.kill().expect("SIGKILL host helper");
    let _ = host.wait();

    let settle = Instant::now() + Duration::from_secs(3);
    while process_is_live(child_pid) && Instant::now() < settle {
        std::thread::sleep(Duration::from_millis(20));
    }
    let survived = process_is_live(child_pid);
    if survived {
        // SAFETY: best-effort cleanup of our own leaked test child.
        unsafe {
            kill(child_pid as i32, 9);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        !survived,
        "hung runner pid {child_pid} survived host SIGKILL (orphan leak)"
    );
}
