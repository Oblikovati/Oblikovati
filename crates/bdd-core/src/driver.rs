// SPDX-License-Identifier: GPL-2.0-only
//! Black-box process launcher and typed `oblikovati-api` wire client driving the live `oblikovati`
//! executable over loopback TCP (`--automation-listen`, default) or headless `--wire-stdio`.

pub use crate::binary_locator::resolve_oblikovati_binary;
pub use crate::driver_transport::WireCaller;
pub use crate::driver_transport::poll_child_exit;
use crate::driver_transport::{TransportIo, connect_tcp_io, terminate_running_child};
#[cfg(target_os = "linux")]
use crate::input::{NativeOsInput, OsWindowInfo};
use crate::wait::{PumpOutcome, pump_until};
use oblikovati_api::client::{Caller, Client};
#[cfg(target_os = "linux")]
use std::cell::RefCell;
use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::Duration,
};
use tempfile::TempDir;

const CLEAN_EXIT_TIMEOUT: Duration = Duration::from_secs(2);
const STARTUP_ADDR_TIMEOUT: Duration = Duration::from_secs(60);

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
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd_core::LaunchMode;
    /// let _mode = LaunchMode::from_env();
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let _app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// ```
    pub fn spawn(mode: LaunchMode, documents: &[PathBuf]) -> Result<Self, String> {
        Self::spawn_with_env(mode, documents, &[])
    }

    /// Spawn the compiled `oblikovati` binary with explicit environment variables.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let _app = AppProcess::spawn_with_env(
    ///     LaunchMode::LiveWindowTcp,
    ///     &[],
    ///     &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    /// )
    /// .unwrap();
    /// ```
    pub fn spawn_with_env(
        mode: LaunchMode,
        documents: &[PathBuf],
        extra_env: &[(&str, &str)],
    ) -> Result<Self, String> {
        let bin = resolve_oblikovati_binary()?;
        let config_dir = prepare_isolated_config_dir(extra_env)?;
        match mode {
            LaunchMode::LiveWindowTcp => {
                crate::display_guard::require_usable_display()?;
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
        let dir = config_dir.as_ref().map(TempDir::path);
        let flags = &["--wire-stdio"];
        let mut child = spawn_child(bin, flags, documents, dir, extra_env, Stdio::piped())?;
        let io = take_stdio_transport(&mut child)?;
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
        let (io, drain) = connect_live_automation(&mut child)?;
        Ok(Self::from_io(
            LaunchMode::LiveWindowTcp,
            child,
            io,
            Some(drain),
            config_dir,
        ))
    }

    pub fn from_io(
        mode: LaunchMode,
        child: Child,
        io: TransportIo,
        stdout_drain: Option<std::thread::JoinHandle<()>>,
        config_dir: Option<TempDir>,
    ) -> Self {
        Self {
            mode,
            child,
            caller: WireCaller::new(io),
            #[cfg(target_os = "linux")]
            window_id: RefCell::new(None),
            _stdout_drain: stdout_drain,
            _config_dir: config_dir,
        }
    }

    /// Return the launch transport mode used to spawn this process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// assert_eq!(app.mode(), LaunchMode::LiveWindowTcp);
    /// ```
    pub fn mode(&self) -> LaunchMode {
        self.mode
    }

    /// Return the OS process identifier of the spawned `oblikovati` child.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// assert!(app.pid() > 0);
    /// ```
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Return the isolated `OBK_CONFIG_DIR` path owned by this process, if allocated.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _dir = app.config_dir();
    /// ```
    pub fn config_dir(&self) -> Option<&Path> {
        self._config_dir.as_ref().map(TempDir::path)
    }

    /// Return a typed [`oblikovati_api::client::Client`] bound to this process's wire transport.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _ver = app.client().application().api_version().unwrap();
    /// ```
    pub fn client(&self) -> Client<&WireCaller> {
        Client::new(&self.caller)
    }

    /// Invoke one canonical wire method with raw JSON bytes against this live process.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _reply = app.call_wire("documents.list", b"{}").unwrap();
    /// ```
    pub fn call_wire(
        &self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        (&self.caller).call(method, request)
    }

    /// Wait with bounded retries until the live OS window is mapped and return its metadata.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _win = app.wait_for_os_window(150).unwrap();
    /// ```
    #[cfg(target_os = "linux")]
    pub fn wait_for_os_window(&self, max_frames: usize) -> Result<OsWindowInfo, String> {
        let mut observed = None;
        self.pump_until("native OS window mapped", max_frames, |app| {
            observed = NativeOsInput::find_window_by_pid(app.pid())?;
            Ok(observed.is_some())
        })?;
        let info =
            observed.ok_or_else(|| "native OS window info missing after pump_until".to_owned())?;
        // A Wayland window has no X11 ID, thus its process gets the signal to close.
        *self.window_id.borrow_mut() = Some(info.window_id).filter(|id| *id != 0);
        Ok(info)
    }

    /// Wait with bounded frame polling until `predicate(&self)` returns `Ok(true)`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _ = app.pump_until("ready", 10, |_| Ok(true)).unwrap();
    /// ```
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

    /// Poll whether the spawned `oblikovati` process has exited without killing it.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let mut app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _ = app.has_exited().unwrap();
    /// ```
    pub fn has_exited(&mut self) -> Result<bool, String> {
        let pid = self.pid();
        self.child
            .try_wait()
            .map(|s| s.is_some())
            .map_err(|e| format!("poll exit status for pid {pid}: {e}"))
    }

    /// Wait up to `timeout` for the spawned `oblikovati` process to exit on its own.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let mut app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// let _ = app.wait_for_exit(std::time::Duration::from_secs(2)).unwrap();
    /// ```
    pub fn wait_for_exit(
        &mut self,
        timeout: Duration,
    ) -> Result<Option<std::process::ExitStatus>, String> {
        let pid = self.pid();
        poll_child_exit(&mut self.child, timeout)
            .map_err(|e| format!("wait for exit of pid {pid}: {e}"))
    }

    /// End the process at once: nobody reads its temporary profile again.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap().discard();
    /// ```
    pub fn discard(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Gracefully shut down the spawned `oblikovati` process (OS close + bounded wait before kill).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{AppProcess, LaunchMode};
    /// let mut app = AppProcess::spawn(LaunchMode::LiveWindowTcp, &[]).unwrap();
    /// app.shutdown();
    /// ```
    pub fn shutdown(&mut self) {
        self.request_graceful_exit();
        if poll_child_exit(&mut self.child, CLEAN_EXIT_TIMEOUT)
            .ok()
            .flatten()
            .is_none()
        {
            self.discard();
        }
    }

    fn request_graceful_exit(&mut self) {
        if self.mode != LaunchMode::LiveWindowTcp {
            return;
        }
        #[cfg(target_os = "linux")]
        if self.try_close_x11_window() {
            return;
        }
        terminate_running_child(&mut self.child);
    }

    #[cfg(target_os = "linux")]
    fn try_close_x11_window(&mut self) -> bool {
        let Some(win_id) = *self.window_id.borrow() else {
            return false;
        };
        let _ = NativeOsInput::send_window_close(win_id);
        poll_child_exit(&mut self.child, Duration::from_millis(300))
            .ok()
            .flatten()
            .is_some()
    }
}

impl Drop for AppProcess {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn take_stdio_transport(child: &mut Child) -> Result<TransportIo, String> {
    let writer = child
        .stdin
        .take()
        .ok_or_else(|| "spawn --wire-stdio: missing stdin pipe".to_owned())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "spawn --wire-stdio: missing stdout pipe".to_owned())?;
    Ok(TransportIo::Stdio {
        writer,
        reader: BufReader::new(stdout),
    })
}

fn connect_live_automation(
    child: &mut Child,
) -> Result<(TransportIo, std::thread::JoinHandle<()>), String> {
    let Some(stdout) = child.stdout.take() else {
        return abort_spawn(child, "spawn --automation-listen: missing stdout");
    };
    let (addr, drain) = match await_automation_addr(stdout, STARTUP_ADDR_TIMEOUT) {
        Ok(pair) => pair,
        Err(err) => return abort_spawn(child, &err),
    };
    match connect_tcp_io(&addr) {
        Ok(io) => Ok((io, drain)),
        Err(err) => abort_spawn(child, &err),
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

pub fn effective_child_env(
    config_dir: Option<&Path>,
    extra_env: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut pairs = vec![("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "1".into())];
    let explicit = extra_env.iter().find(|(key, _)| *key == "OBK_CONFIG_DIR");
    if let Some(dir) = config_dir.or(explicit.map(|(_, dir)| Path::new(dir))) {
        let addins = dir.join("addins").to_string_lossy().into_owned();
        pairs.push(("OBK_CONFIG_DIR".into(), dir.to_string_lossy().into_owned()));
        // The live window loads add-ins, and those of a developer must not change a scenario.
        pairs.push(("OBK_ADDINS_DIR".into(), addins));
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

pub fn await_automation_addr<R: std::io::Read + Send + 'static>(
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
