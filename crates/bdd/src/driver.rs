// SPDX-License-Identifier: GPL-2.0-only
//! Black-box process launcher and typed `oblikovati-api` wire client driving the live `oblikovati`
//! executable over loopback TCP (`--automation-listen`, default) or headless `--wire-stdio`.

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
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

const CLEAN_EXIT_TIMEOUT: Duration = Duration::from_secs(2);
const CLEAN_EXIT_POLL: Duration = Duration::from_millis(25);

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
    fn round_trip(&mut self, request_line: &str) -> Result<String, String> {
        let (writer, reader): (&mut dyn Write, &mut dyn BufRead) = match self {
            Self::Stdio { writer, reader } => (writer, reader),
            Self::Tcp { writer, reader } => (writer, reader),
        };
        write_line(writer, request_line)?;
        read_line(reader)
    }
}

fn write_line(writer: &mut dyn Write, line: &str) -> Result<(), String> {
    writer
        .write_all(line.as_bytes())
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|e| format!("wire write: {e}"))
}

fn read_line(reader: &mut dyn BufRead) -> Result<String, String> {
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .map_err(|e| format!("wire read: {e}"))?;
    if n == 0 {
        return Err("wire EOF: oblikovati process closed connection".into());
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
        let raw_reply = self.io.borrow_mut().round_trip(&line)?;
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
        match mode {
            LaunchMode::LiveWindowTcp => Self::spawn_live_tcp(&bin, documents, extra_env),
            LaunchMode::WireStdio => Self::spawn_stdio(&bin, documents, extra_env),
        }
    }

    fn spawn_stdio(
        bin: &Path,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
    ) -> Result<Self, String> {
        let mut child = spawn_child(bin, &["--wire-stdio"], documents, extra_env, Stdio::piped())?;
        let writer = child
            .stdin
            .take()
            .ok_or_else(|| "spawn --wire-stdio: missing stdin pipe".to_owned())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "spawn --wire-stdio: missing stdout pipe".to_owned())?;
        Ok(Self::from_io(
            LaunchMode::WireStdio,
            child,
            TransportIo::Stdio {
                writer,
                reader: BufReader::new(stdout),
            },
            None,
        ))
    }

    fn spawn_live_tcp(
        bin: &Path,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
    ) -> Result<Self, String> {
        let mut child = spawn_child(
            bin,
            &["--automation-listen", "127.0.0.1:0"],
            documents,
            extra_env,
            Stdio::null(),
        )?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "spawn --automation-listen: missing stdout pipe".to_owned())?;
        let mut reader = BufReader::new(stdout);
        let addr = read_automation_addr(&mut reader)?;
        let drain = spawn_stdout_drain(reader);
        let io = connect_tcp_io(&addr)?;
        Ok(Self::from_io(
            LaunchMode::LiveWindowTcp,
            child,
            io,
            Some(drain),
        ))
    }

    fn from_io(
        mode: LaunchMode,
        child: Child,
        io: TransportIo,
        stdout_drain: Option<std::thread::JoinHandle<()>>,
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

fn spawn_child(
    bin: &Path,
    flags: &[&str],
    documents: &[PathBuf],
    extra_env: &[(&str, &str)],
    stdin: Stdio,
) -> Result<Child, String> {
    let mut cmd = Command::new(bin);
    cmd.args(flags)
        .args(documents)
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    for &(key, val) in extra_env {
        cmd.env(key, val);
    }
    cmd.spawn()
        .map_err(|e| format!("spawn {} {:?}: {e}", bin.display(), flags))
}

fn connect_tcp_io(addr: &str) -> Result<TransportIo, String> {
    let stream =
        TcpStream::connect(addr).map_err(|e| format!("connect automation TCP {addr:?}: {e}"))?;
    let writer = stream
        .try_clone()
        .map_err(|e| format!("clone automation TCP stream: {e}"))?;
    Ok(TransportIo::Tcp {
        writer,
        reader: BufReader::new(stream),
    })
}

fn spawn_stdout_drain(mut reader: BufReader<ChildStdout>) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("obk-bdd-stdout".into())
        .spawn(move || {
            let mut sink = String::new();
            while reader.read_line(&mut sink).unwrap_or(0) > 0 {
                sink.clear();
            }
        })
        .expect("spawn stdout drain thread")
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

/// Locate and freshly build (once per test process) the `oblikovati` binary unless `OBK_BDD_BIN` is set.
pub fn resolve_oblikovati_binary() -> Result<PathBuf, String> {
    if let Ok(explicit) = std::env::var("OBK_BDD_BIN") {
        let path = PathBuf::from(explicit);
        return path
            .is_file()
            .then_some(path)
            .ok_or_else(|| "OBK_BDD_BIN: file does not exist".to_owned());
    }
    if std::env::var_os("CI").is_some()
        && let Some(existing) = find_built_binary()
    {
        return Ok(existing);
    }
    build_binary_once()?;
    find_built_binary().ok_or_else(|| {
        "oblikovati binary not found after building oblikovati-head --bin oblikovati".into()
    })
}

fn find_built_binary() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "oblikovati.exe"
    } else {
        "oblikovati"
    };
    candidate_target_dirs()
        .into_iter()
        .map(|dir| dir.join(exe_name))
        .find(|p| p.is_file())
}

fn candidate_target_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(target) = std::env::var("CARGO_TARGET_DIR") {
        dirs.push(PathBuf::from(target).join("debug"));
    }
    if let Ok(current) = std::env::current_exe()
        && let Some(deps) = current.parent()
    {
        dirs.push(deps.to_path_buf());
        if let Some(profile_dir) = deps.parent() {
            dirs.push(profile_dir.to_path_buf());
        }
    }
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug"));
    dirs
}

fn build_binary_once() -> Result<(), String> {
    static BUILT: OnceLock<Result<(), String>> = OnceLock::new();
    BUILT.get_or_init(run_cargo_build_head).clone()
}

fn run_cargo_build_head() -> Result<(), String> {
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
}
