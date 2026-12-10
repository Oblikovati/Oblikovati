// SPDX-License-Identifier: GPL-2.0-only
//! Black-box process launcher and typed `oblikovati-api` wire client driving the live `oblikovati`
//! executable over loopback TCP (`--automation-listen`, default) or headless `--wire-stdio`.

pub use crate::binary_locator::resolve_oblikovati_binary;
#[cfg(target_os = "linux")]
use crate::input::{NativeOsInput, OsWindowInfo};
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
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use tempfile::TempDir;

const CLEAN_EXIT_TIMEOUT: Duration = Duration::from_secs(2);
const CLEAN_EXIT_POLL: Duration = Duration::from_millis(25);
const STARTUP_ADDR_TIMEOUT: Duration = Duration::from_secs(60);
const WIRE_RPC_TIMEOUT: Duration = Duration::from_secs(60);

/// Launch transport mode for the black-box `oblikovati` child process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchMode {
    /// Live native OS window `oblikovati --automation-listen 127.0.0.1:0` (default).
    LiveWindowTcp,
    /// Headless `oblikovati --wire-stdio` (only when explicitly requested outside acceptance runs).
    WireStdio,
}

impl LaunchMode {
    /// Default to live native window (`LiveWindowTcp`). Only explicit `OBK_BDD_HEADLESS=1`
    /// outside acceptance/pinned runs selects `WireStdio`.
    pub fn from_env() -> Self {
        let headless = std::env::var("OBK_BDD_HEADLESS")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        let require_live = crate::snapshot::is_strict_pinned()
            || std::env::var("OBK_BDD_ACCEPTANCE")
                .ok()
                .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        if headless && !require_live {
            Self::WireStdio
        } else {
            Self::LiveWindowTcp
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
    fn round_trip(&mut self, method: &str, request_line: &str) -> Result<String, String> {
        let (writer, reader): (&mut dyn Write, &mut dyn BufRead) = match self {
            Self::Stdio { writer, reader } => (writer, reader),
            Self::Tcp { writer, reader } => (writer, reader),
        };
        write_line(method, writer, request_line)?;
        read_line(method, reader)
    }
}

fn write_line(method: &str, writer: &mut dyn Write, line: &str) -> Result<(), String> {
    writer
        .write_all(line.as_bytes())
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|e| format!("wire write for {method:?}: {e}"))
}

fn read_line(method: &str, reader: &mut dyn BufRead) -> Result<String, String> {
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .map_err(|e| format!("wire read for {method:?}: {e}"))?;
    if n == 0 {
        return Err(format!(
            "wire EOF for {method:?}: oblikovati process closed connection"
        ));
    }
    Ok(line)
}

/// [`Caller`] implementation talking to the spawned `oblikovati` process via public wire JSON lines.
pub struct WireCaller {
    next_id: AtomicU64,
    io: RefCell<TransportIo>,
}

impl WireCaller {
    fn call_public(&self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let line = serde_json::to_string(&WireEnvelope { id, method, params })
            .map_err(|e| format!("wire encode: {e}"))?;
        let raw_reply = self.io.borrow_mut().round_trip(method, &line)?;
        decode_reply(method, &raw_reply)
    }
}

fn decode_reply(method: &str, raw_reply: &str) -> Result<Value, String> {
    let reply: WireReply =
        serde_json::from_str(raw_reply).map_err(|e| format!("wire decode reply: {e}"))?;
    if let Some(err) = reply.error {
        return Err(err);
    }
    reply
        .ok
        .ok_or_else(|| format!("wire reply for {method:?}: missing `ok` payload"))
}

impl Caller for &WireCaller {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        let params = if request.is_empty() {
            json!({})
        } else {
            serde_json::from_slice(request)
                .map_err(|e| ApiError(format!("wire request JSON for {method:?}: {e}")))?
        };
        let value = self.call_public(method, params).map_err(ApiError)?;
        serde_json::to_vec(&value)
            .map_err(|e| ApiError(format!("wire encode reply for {method:?}: {e}")))
    }
}

/// Running black-box `oblikovati` application process owned by a BDD scenario.
pub struct AppProcess {
    mode: LaunchMode,
    child: Child,
    caller: WireCaller,
    #[cfg(target_os = "linux")]
    window_id: RefCell<Option<u32>>,
    _stdout_drain: Option<std::thread::JoinHandle<()>>,
    _config_dir: Option<TempDir>,
}

impl AppProcess {
    /// Spawn the compiled `oblikovati` binary in `mode` with optional initial document paths.
    pub fn spawn(mode: LaunchMode, documents: &[PathBuf]) -> Result<Self, String> {
        Self::spawn_with_env(mode, documents, &[])
    }

    /// Spawn the compiled `oblikovati` binary with explicit environment variables.
    pub fn spawn_with_env(
        mode: LaunchMode,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
    ) -> Result<Self, String> {
        let bin = resolve_oblikovati_binary()?;
        let config_dir = prepare_isolated_config_dir(extra_env)?;
        match mode {
            LaunchMode::LiveWindowTcp => {
                Self::spawn_live_tcp(&bin, documents, extra_env, config_dir)
            }
            LaunchMode::WireStdio => Self::spawn_stdio(&bin, documents, extra_env, config_dir),
        }
    }

    fn spawn_stdio(
        bin: &Path,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
        config_dir: Option<TempDir>,
    ) -> Result<Self, String> {
        let dir_path = config_dir.as_ref().map(TempDir::path);
        let mut child = spawn_child(
            bin,
            &["--wire-stdio"],
            documents,
            dir_path,
            extra_env,
            Stdio::piped(),
        )?;
        let writer = child
            .stdin
            .take()
            .ok_or_else(|| "spawn --wire-stdio: missing stdin pipe".to_owned())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "spawn --wire-stdio: missing stdout pipe".to_owned())?;
        let io = TransportIo::Stdio {
            writer,
            reader: BufReader::new(stdout),
        };
        Ok(Self::from_io(
            LaunchMode::WireStdio,
            child,
            io,
            None,
            config_dir,
        ))
    }

    fn spawn_live_tcp(
        bin: &Path,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
        config_dir: Option<TempDir>,
    ) -> Result<Self, String> {
        let dir_path = config_dir.as_ref().map(TempDir::path);
        let flags = &["--automation-listen", "127.0.0.1:0"];
        let mut child = spawn_child(bin, flags, documents, dir_path, extra_env, Stdio::null())?;
        let stdout = match child.stdout.take() {
            Some(out) => out,
            None => return abort_spawn(&mut child, "spawn --automation-listen: missing stdout"),
        };
        let (addr, drain) = match await_automation_addr(stdout, STARTUP_ADDR_TIMEOUT) {
            Ok(pair) => pair,
            Err(err) => return abort_spawn(&mut child, &err),
        };
        let io = match connect_tcp_io(&addr) {
            Ok(io) => io,
            Err(err) => return abort_spawn(&mut child, &err),
        };
        Ok(Self::from_io(
            LaunchMode::LiveWindowTcp,
            child,
            io,
            Some(drain),
            config_dir,
        ))
    }

    fn from_io(
        mode: LaunchMode,
        child: Child,
        io: TransportIo,
        stdout_drain: Option<std::thread::JoinHandle<()>>,
        config_dir: Option<TempDir>,
    ) -> Self {
        Self {
            mode,
            child,
            caller: WireCaller {
                next_id: AtomicU64::new(1),
                io: RefCell::new(io),
            },
            #[cfg(target_os = "linux")]
            window_id: RefCell::new(None),
            _stdout_drain: stdout_drain,
            _config_dir: config_dir,
        }
    }

    pub fn mode(&self) -> LaunchMode {
        self.mode
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Return a typed [`oblikovati_api::client::Client`] bound to this process's wire transport.
    pub fn client(&self) -> Client<&WireCaller> {
        Client::new(&self.caller)
    }

    /// Invoke one canonical wire method with raw JSON bytes against this live process.
    pub fn call_wire(
        &self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        (&self.caller).call(method, request)
    }

    /// Wait with bounded retries until the live OS window is mapped and return its metadata.
    #[cfg(target_os = "linux")]
    pub fn wait_for_os_window(&self, max_frames: usize) -> Result<OsWindowInfo, String> {
        let mut observed = None;
        self.pump_until("native OS window mapped", max_frames, |app| {
            observed = NativeOsInput::find_window_by_pid(app.pid())?;
            Ok(observed.is_some())
        })?;
        let info =
            observed.ok_or_else(|| "native OS window info missing after pump_until".to_owned())?;
        *self.window_id.borrow_mut() = Some(info.window_id);
        Ok(info)
    }

    /// Wait with bounded frame polling until `predicate(&self)` returns `Ok(true)`.
    pub fn pump_until<P>(
        &self,
        label: impl Into<String>,
        max_frames: usize,
        mut predicate: P,
    ) -> Result<PumpOutcome, String>
    where
        P: FnMut(&Self) -> Result<bool, String>,
    {
        let interval = Duration::from_millis(20);
        pump_until(label, max_frames, interval, |_| Ok(()), || predicate(self))
    }

    /// Gracefully shut down the spawned `oblikovati` process (OS close + bounded wait before kill).
    pub fn shutdown(&mut self) {
        self.request_graceful_exit();
        if !wait_for_clean_exit(&mut self.child, CLEAN_EXIT_TIMEOUT) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    fn request_graceful_exit(&mut self) {
        #[cfg(target_os = "linux")]
        if self.mode == LaunchMode::LiveWindowTcp {
            if let Some(win_id) = *self.window_id.borrow() {
                let _ = NativeOsInput::send_window_close(win_id);
                if wait_for_clean_exit(&mut self.child, Duration::from_millis(300)) {
                    return;
                }
            }
            if self.child.try_wait().ok().flatten().is_none() {
                let _ = Command::new("kill")
                    .args(["-TERM", &self.child.id().to_string()])
                    .status();
            }
        }
        #[cfg(target_os = "macos")]
        if self.mode == LaunchMode::LiveWindowTcp && self.child.try_wait().ok().flatten().is_none()
        {
            let _ = Command::new("kill")
                .args(["-TERM", &self.child.id().to_string()])
                .status();
        }
        #[cfg(target_os = "windows")]
        if self.mode == LaunchMode::LiveWindowTcp && self.child.try_wait().ok().flatten().is_none()
        {
            let _ = self.child.kill();
        }
    }
}

impl Drop for AppProcess {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn abort_spawn<T>(child: &mut Child, err: &str) -> Result<T, String> {
    let _ = child.kill();
    let _ = child.wait();
    Err(err.to_owned())
}

fn prepare_isolated_config_dir(extra_env: &[(&str, &str)]) -> Result<Option<TempDir>, String> {
    let explicit = extra_env.iter().any(|(k, _)| *k == "OBK_CONFIG_DIR")
        || std::env::var_os("OBK_CONFIG_DIR").is_some();
    if explicit {
        return Ok(None);
    }
    TempDir::new()
        .map(Some)
        .map_err(|e| format!("create isolated OBK_CONFIG_DIR tempdir: {e}"))
}

pub(crate) fn effective_child_env(
    config_dir: Option<&Path>,
    extra_env: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut pairs = vec![("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "1".into())];
    if let Some(dir) = config_dir {
        pairs.push(("OBK_CONFIG_DIR".into(), dir.to_string_lossy().into_owned()));
    }
    for &(key, val) in extra_env {
        pairs.retain(|(existing, _)| existing != key);
        pairs.push((key.to_owned(), val.to_owned()));
    }
    pairs
}

fn spawn_child(
    bin: &Path,
    flags: &[&str],
    documents: &[PathBuf],
    config_dir: Option<&Path>,
    extra_env: &[(&str, &str)],
    stdin: Stdio,
) -> Result<Child, String> {
    let mut cmd = Command::new(bin);
    cmd.args(flags)
        .args(documents)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    for (key, val) in effective_child_env(config_dir, extra_env) {
        cmd.env(key, val);
    }
    cmd.spawn()
        .map_err(|e| format!("spawn {} {:?}: {e}", bin.display(), flags))
}

fn connect_tcp_io(addr: &str) -> Result<TransportIo, String> {
    let sock_addr: SocketAddr = addr
        .parse()
        .map_err(|e| format!("parse automation TCP {addr:?}: {e}"))?;
    let stream = TcpStream::connect_timeout(&sock_addr, WIRE_RPC_TIMEOUT)
        .map_err(|e| format!("connect automation TCP {addr:?}: {e}"))?;
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(WIRE_RPC_TIMEOUT));
    let _ = stream.set_write_timeout(Some(WIRE_RPC_TIMEOUT));
    let writer = stream
        .try_clone()
        .map_err(|e| format!("clone automation TCP stream: {e}"))?;
    Ok(TransportIo::Tcp {
        writer,
        reader: BufReader::new(stream),
    })
}

pub(crate) fn await_automation_addr<R: std::io::Read + Send + 'static>(
    reader_src: R,
    timeout: Duration,
) -> Result<(String, std::thread::JoinHandle<()>), String> {
    let (tx, rx) = mpsc::sync_channel(1);
    let drain = std::thread::Builder::new()
        .name("obk-bdd-stdout".into())
        .spawn(move || read_addr_then_drain(BufReader::new(reader_src), tx))
        .map_err(|e| format!("spawn stdout drain thread: {e}"))?;
    let addr = rx
        .recv_timeout(timeout)
        .map_err(|e| format!("wait for OBK_AUTOMATION_ADDR timed out after {timeout:?}: {e}"))??;
    Ok((addr, drain))
}

fn read_addr_then_drain<R: BufRead>(mut reader: R, tx: mpsc::SyncSender<Result<String, String>>) {
    let _ = tx.send(read_automation_addr(&mut reader));
    let mut sink = String::new();
    while reader.read_line(&mut sink).unwrap_or(0) > 0 {
        sink.clear();
    }
}

fn wait_for_clean_exit(child: &mut Child, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if child.try_wait().ok().flatten().is_some() {
            return true;
        }
        std::thread::sleep(CLEAN_EXIT_POLL);
    }
    child.try_wait().ok().flatten().is_some()
}

fn read_automation_addr<R: BufRead>(reader: &mut R) -> Result<String, String> {
    let mut line = String::new();
    for _ in 0..64 {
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
