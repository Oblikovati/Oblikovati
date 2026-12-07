// SPDX-License-Identifier: GPL-2.0-only
//! Black-box process launcher and typed `oblikovati-api` wire client driving the real `oblikovati`
//! executable over stdin/stdout (`--wire-stdio`) or loopback TCP (`--automation-listen`).

use crate::wait::{PumpOutcome, pump_until};
use oblikovati_api::{
    Error as ApiError,
    client::{Caller, Client},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

/// Launch transport mode for the black-box `oblikovati` child process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchMode {
    /// Headless `oblikovati --wire-stdio` executing `DesktopRuntime` + `DisplayHost`.
    WireStdio,
    /// Native OS window `oblikovati --automation-listen 127.0.0.1:0` over loopback TCP.
    LiveWindowTcp,
}

impl LaunchMode {
    /// Select launch mode from environment (`OBK_BDD_LIVE_WINDOW=1` selects native window TCP).
    pub fn from_env() -> Self {
        let live = std::env::var("OBK_BDD_LIVE_WINDOW")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        if live {
            Self::LiveWindowTcp
        } else {
            Self::WireStdio
        }
    }
}

#[derive(Serialize)]
struct WireEnvelope<'a> {
    id: u64,
    method: &'a str,
    params: Value,
}

#[derive(Deserialize)]
struct WireReply {
    #[allow(dead_code)]
    id: u64,
    ok: Option<Value>,
    error: Option<String>,
}

enum TransportIo {
    Stdio {
        writer: ChildStdin,
        reader: BufReader<ChildStdout>,
    },
    Tcp {
        writer: TcpStream,
        reader: BufReader<TcpStream>,
    },
}

impl TransportIo {
    fn round_trip(&mut self, request_line: &str) -> Result<String, String> {
        let (writer, reader): (&mut dyn Write, &mut dyn BufRead) = match self {
            Self::Stdio { writer, reader } => (writer, reader),
            Self::Tcp { writer, reader } => (writer, reader),
        };
        writer
            .write_all(request_line.as_bytes())
            .and_then(|()| writer.write_all(b"\n"))
            .and_then(|()| writer.flush())
            .map_err(|e| format!("wire write: {e}"))?;
        let mut line = String::new();
        let read = reader
            .read_line(&mut line)
            .map_err(|e| format!("wire read: {e}"))?;
        if read == 0 {
            return Err("wire EOF: oblikovati process closed connection".into());
        }
        Ok(line)
    }
}

/// [`Caller`] implementation talking to the spawned `oblikovati` child process via JSON lines.
pub struct WireCaller {
    next_id: AtomicU64,
    io: RefCell<TransportIo>,
}

impl WireCaller {
    /// Send a raw JSON method call (used for both public wire methods and `runtime.*` probes).
    pub fn call_json(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let env = WireEnvelope { id, method, params };
        let line = serde_json::to_string(&env).map_err(|e| format!("wire encode: {e}"))?;
        let raw_reply = self.io.borrow_mut().round_trip(&line)?;
        let reply: WireReply =
            serde_json::from_str(&raw_reply).map_err(|e| format!("wire decode reply: {e}"))?;
        if let Some(err) = reply.error {
            return Err(err);
        }
        reply
            .ok
            .ok_or_else(|| format!("wire reply for {method:?}: missing `ok` payload"))
    }
}

impl Caller for &WireCaller {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        let params = if request.is_empty() {
            json!({})
        } else {
            serde_json::from_slice(request)
                .map_err(|e| ApiError(format!("wire request JSON for {method:?}: {e}")))?
        };
        let value = self.call_json(method, params).map_err(ApiError)?;
        serde_json::to_vec(&value)
            .map_err(|e| ApiError(format!("wire encode reply for {method:?}: {e}")))
    }
}

/// Runtime status snapshot returned by `runtime.status`.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub frames_rendered: u64,
    pub window_title: String,
    pub status_message: String,
    pub exit_requested: bool,
    pub property_panel_open: bool,
    pub command_line: String,
}

/// Running black-box `oblikovati` application process owned by a BDD scenario.
pub struct AppProcess {
    mode: LaunchMode,
    child: Child,
    caller: WireCaller,
}

impl AppProcess {
    /// Spawn the compiled `oblikovati` binary in `mode` with optional initial document paths.
    pub fn spawn(mode: LaunchMode, documents: &[PathBuf]) -> Result<Self, String> {
        let bin = resolve_oblikovati_binary()?;
        match mode {
            LaunchMode::WireStdio => Self::spawn_stdio(&bin, documents),
            LaunchMode::LiveWindowTcp => Self::spawn_live_tcp(&bin, documents),
        }
    }

    fn spawn_stdio(bin: &Path, documents: &[PathBuf]) -> Result<Self, String> {
        let mut cmd = Command::new(bin);
        cmd.arg("--wire-stdio")
            .args(documents)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("spawn {} --wire-stdio: {e}", bin.display()))?;
        let writer = child
            .stdin
            .take()
            .ok_or_else(|| "spawn --wire-stdio: missing stdin pipe".to_owned())?;
        let reader = BufReader::new(
            child
                .stdout
                .take()
                .ok_or_else(|| "spawn --wire-stdio: missing stdout pipe".to_owned())?,
        );
        Ok(Self {
            mode: LaunchMode::WireStdio,
            child,
            caller: WireCaller {
                next_id: AtomicU64::new(1),
                io: RefCell::new(TransportIo::Stdio { writer, reader }),
            },
        })
    }

    fn spawn_live_tcp(bin: &Path, documents: &[PathBuf]) -> Result<Self, String> {
        let mut cmd = Command::new(bin);
        cmd.args(["--automation-listen", "127.0.0.1:0"])
            .args(documents)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("spawn {} --automation-listen: {e}", bin.display()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "spawn --automation-listen: missing stdout pipe".to_owned())?;
        let addr = read_automation_addr(BufReader::new(stdout))?;
        let stream = TcpStream::connect(&addr)
            .map_err(|e| format!("connect automation TCP {addr:?}: {e}"))?;
        let writer = stream
            .try_clone()
            .map_err(|e| format!("clone automation TCP stream: {e}"))?;
        let reader = BufReader::new(stream);
        Ok(Self {
            mode: LaunchMode::LiveWindowTcp,
            child,
            caller: WireCaller {
                next_id: AtomicU64::new(1),
                io: RefCell::new(TransportIo::Tcp { writer, reader }),
            },
        })
    }

    pub fn mode(&self) -> LaunchMode {
        self.mode
    }

    /// Return a typed [`oblikovati_api::client::Client`] bound to this process's wire transport.
    pub fn client(&self) -> Client<&WireCaller> {
        Client::new(&self.caller)
    }

    /// Access the underlying JSON-line [`WireCaller`].
    pub fn caller(&self) -> &WireCaller {
        &self.caller
    }

    /// Query `runtime.status` over the wire channel.
    pub fn status(&self) -> Result<RuntimeStatus, String> {
        let raw = self.caller.call_json("runtime.status", json!({}))?;
        serde_json::from_value(raw).map_err(|e| format!("decode runtime.status: {e}"))
    }

    /// Pump a single headless UI frame (`runtime.stepFrame`) when in [`LaunchMode::WireStdio`].
    pub fn step_frame(&self, width: u32, height: u32) -> Result<u64, String> {
        if self.mode == LaunchMode::LiveWindowTcp {
            return Ok(self.status()?.frames_rendered);
        }
        let val = self.caller.call_json(
            "runtime.stepFrame",
            json!({"width": width, "height": height}),
        )?;
        Ok(val["framesRendered"].as_u64().unwrap_or(0))
    }

    /// Wait with bounded frame pumping until `predicate(&self)` returns `Ok(true)`.
    pub fn pump_until<P>(
        &self,
        label: impl Into<String>,
        max_frames: usize,
        mut predicate: P,
    ) -> Result<PumpOutcome, String>
    where
        P: FnMut(&Self) -> Result<bool, String>,
    {
        let interval = if self.mode == LaunchMode::LiveWindowTcp {
            Duration::from_millis(16)
        } else {
            Duration::ZERO
        };
        pump_until(
            label,
            max_frames,
            interval,
            |_| self.step_frame(1280, 720).map(|_| ()),
            || predicate(self),
        )
    }

    /// Gracefully shut down the spawned `oblikovati` process.
    pub fn shutdown(&mut self) {
        let _ = self.caller.call_json("runtime.shutdown", json!({}));
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for AppProcess {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn read_automation_addr<R: BufRead>(mut reader: R) -> Result<String, String> {
    let mut line = String::new();
    for _ in 0..32 {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("read OBK_AUTOMATION_ADDR: {e}"))?;
        if n == 0 {
            break;
        }
        if let Some(addr) = line.trim().strip_prefix("OBK_AUTOMATION_ADDR=") {
            return Ok(addr.to_owned());
        }
    }
    Err("oblikovati --automation-listen exited before announcing OBK_AUTOMATION_ADDR".into())
}

/// Locate the compiled `oblikovati` executable (`OBK_BDD_BIN` or cargo target directory).
///
/// If the binary has not been compiled yet (e.g. standalone `cargo test -p oblikovati-bdd` on a
/// fresh checkout), invokes `cargo build --locked -p oblikovati-head --bin oblikovati` once.
pub fn resolve_oblikovati_binary() -> Result<PathBuf, String> {
    if let Ok(explicit) = std::env::var("OBK_BDD_BIN") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "OBK_BDD_BIN={}: file does not exist",
            path.display()
        ));
    }
    if let Some(found) = find_existing_binary() {
        return Ok(found);
    }
    build_binary_once()?;
    find_existing_binary().ok_or_else(|| {
        "oblikovati binary not found after building oblikovati-head --bin oblikovati".into()
    })
}

fn find_existing_binary() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "oblikovati.exe"
    } else {
        "oblikovati"
    };
    if let Ok(current) = std::env::current_exe()
        && let Some(deps_dir) = current.parent()
    {
        for dir in [deps_dir, deps_dir.parent().unwrap_or(deps_dir)] {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/debug")
        .join(exe_name);
    fallback.is_file().then_some(fallback)
}

fn build_binary_once() -> Result<(), String> {
    static BUILT: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let status = Command::new("cargo")
                .current_dir(&workspace_root)
                .args([
                    "build",
                    "--locked",
                    "-p",
                    "oblikovati-head",
                    "--bin",
                    "oblikovati",
                ])
                .status()
                .map_err(|e| format!("spawn cargo build oblikovati: {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!(
                    "cargo build --locked -p oblikovati-head --bin oblikovati failed ({status})"
                ))
            }
        })
        .clone()
}
