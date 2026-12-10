// SPDX-License-Identifier: GPL-2.0-only
//! Input-channel provenance enforcement, native OS X11 XTest input, X11 window-property
//! inspection (`_NET_WM_PID`, `_NET_WM_NAME`, `WM_DELETE_WINDOW`), and AT-SPI / AccessKit probes.

use serde::{Deserialize, Serialize};
use std::process::Command;

/// Provenance channel that delivered an input action into the running `oblikovati` process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputChannelProvenance {
    NativeOsX11XTest,
    NativeOsWayland,
    NativeOsWin32,
    PublicWireApi,
    Synthetic,
}

impl InputChannelProvenance {
    pub const fn is_synthetic(self) -> bool {
        matches!(self, Self::Synthetic)
    }

    pub const fn is_native_os(self) -> bool {
        matches!(
            self,
            Self::NativeOsX11XTest | Self::NativeOsWayland | Self::NativeOsWin32
        )
    }
}

/// Recorded input action and its channel provenance for post-scenario verification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedInput {
    pub action: String,
    pub provenance: InputChannelProvenance,
}

/// External OS window metadata observed via X11 window properties (zero white-box access).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OsWindowInfo {
    pub window_id: u32,
    pub title: String,
    pub bounds: [i16; 4],
}

impl OsWindowInfo {
    /// Center screen coordinate `[x, y]` of the observed OS window.
    pub fn center(&self) -> [i16; 2] {
        [
            self.bounds[0].saturating_add(self.bounds[2] / 2),
            self.bounds[1].saturating_add(self.bounds[3] / 2),
        ]
    }
}

/// Per-scenario input provenance ledger enforcing acceptance-mode non-synthetic rules.
#[derive(Clone, Debug, Default)]
pub struct InputProvenanceLedger {
    acceptance_mode: bool,
    entries: Vec<RecordedInput>,
}

impl InputProvenanceLedger {
    pub fn from_env() -> Self {
        let acceptance = std::env::var("OBK_BDD_ACCEPTANCE")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        Self::new(acceptance)
    }

    pub fn new(acceptance_mode: bool) -> Self {
        Self {
            acceptance_mode,
            entries: Vec::new(),
        }
    }

    pub fn acceptance_mode(&self) -> bool {
        self.acceptance_mode
    }

    pub fn entries(&self) -> &[RecordedInput] {
        &self.entries
    }

    pub fn has_native_os_input(&self) -> bool {
        self.entries.iter().any(|e| e.provenance.is_native_os())
    }

    pub fn record(
        &mut self,
        action: impl Into<String>,
        provenance: InputChannelProvenance,
    ) -> Result<(), String> {
        let action = action.into();
        if self.acceptance_mode && provenance.is_synthetic() {
            return Err(format!(
                "acceptance provenance violation: action {action:?} used synthetic input channel"
            ));
        }
        self.entries.push(RecordedInput { action, provenance });
        Ok(())
    }

    pub fn verify_acceptance(&self) -> Result<(), String> {
        if !self.acceptance_mode {
            return Ok(());
        }
        if let Some(bad) = self.entries.iter().find(|e| e.provenance.is_synthetic()) {
            return Err(format!(
                "acceptance provenance violation: recorded synthetic action {:?}",
                bad.action
            ));
        }
        Ok(())
    }
}

/// Native OS input & window observer driving the live `oblikovati` window externally.
pub struct NativeOsInput;

impl NativeOsInput {
    /// Locate a mapped X11 window belonging to `pid` (or titled `"Oblikovati"`), reading its title & bounds.
    #[cfg(target_os = "linux")]
    pub fn find_window_by_pid(pid: u32) -> Result<Option<OsWindowInfo>, String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        let atoms = X11Atoms::intern(&conn)?;
        find_matching_window(&conn, root, pid, &atoms)
    }

    /// Send a real OS `WM_DELETE_WINDOW` close request to `window_id`.
    #[cfg(target_os = "linux")]
    pub fn send_window_close(window_id: u32) -> Result<(), String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{
            ClientMessageData, ClientMessageEvent, ConnectionExt as _, EventMask,
        };
        let (conn, _) = x11_connect()?;
        let atoms = X11Atoms::intern(&conn)?;
        let data = ClientMessageData::from([atoms.wm_delete, 0, 0, 0, 0]);
        let event = ClientMessageEvent::new(32, window_id, atoms.wm_protocols, data);
        conn.send_event(false, window_id, EventMask::NO_EVENT, event)
            .map_err(|e| format!("X11 send WM_DELETE_WINDOW: {e}"))?;
        conn.flush().map_err(|e| format!("X11 flush: {e}"))
    }

    /// Send a real left mouse click at screen coordinates `[x, y]` through Linux X11 XTest.
    #[cfg(target_os = "linux")]
    pub fn x11_click(ledger: &mut InputProvenanceLedger, position: [i16; 2]) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        xtest_move(&conn, root, position)?;
        xtest_click_button(&conn, root, 1, position)?;
        ledger.record(
            format!("x11_click({},{})", position[0], position[1]),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Send a real mouse wheel scroll at screen coordinates `[x, y]` through Linux X11 XTest.
    #[cfg(target_os = "linux")]
    pub fn x11_scroll(
        ledger: &mut InputProvenanceLedger,
        position: [i16; 2],
        notches: i32,
    ) -> Result<(), String> {
        if notches == 0 || notches.unsigned_abs() > 20 {
            return Err(format!("x11_scroll notches {notches}: expected 1..=20"));
        }
        send_x11_scroll(position, notches)?;
        let action = format!("x11_scroll({},{},{notches})", position[0], position[1]);
        ledger.record(action, InputChannelProvenance::NativeOsX11XTest)
    }

    /// Probe whether the desktop AT-SPI / AccessKit accessibility bus is reachable on Linux.
    pub fn probe_accessibility_bus() -> bool {
        if cfg!(not(target_os = "linux")) {
            return false;
        }
        Command::new("busctl")
            .args(["--user", "status", "org.a11y.Bus"])
            .output()
            .is_ok_and(|o| o.status.success())
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn x11_connect() -> Result<(x11rb::rust_connection::RustConnection, usize), String> {
    x11rb::connect(None).map_err(|e| format!("X11 connect: {e}"))
}

#[cfg(target_os = "linux")]
pub(crate) fn xtest_move(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
    pos: [i16; 2],
) -> Result<(), String> {
    use x11rb::protocol::xproto::MOTION_NOTIFY_EVENT;
    use x11rb::protocol::xtest::ConnectionExt as _;
    conn.xtest_fake_input(MOTION_NOTIFY_EVENT, 0, 0, root, pos[0], pos[1], 0)
        .map_err(|e| format!("XTest motion: {e}"))?
        .check()
        .map_err(|e| format!("XTest motion check: {e}"))
}

#[cfg(target_os = "linux")]
pub(crate) fn xtest_click_button(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
    button: u8,
    pos: [i16; 2],
) -> Result<(), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT};
    use x11rb::protocol::xtest::ConnectionExt as _;
    for ev in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT] {
        conn.xtest_fake_input(ev, button, 0, root, pos[0], pos[1], 0)
            .map_err(|e| format!("XTest button {button}: {e}"))?
            .check()
            .map_err(|e| format!("XTest button check: {e}"))?;
    }
    conn.flush().map_err(|e| format!("X11 flush: {e}"))
}

#[cfg(target_os = "linux")]
struct X11Atoms {
    net_wm_pid: u32,
    net_wm_name: u32,
    utf8_string: u32,
    wm_protocols: u32,
    wm_delete: u32,
}

#[cfg(target_os = "linux")]
impl X11Atoms {
    fn intern(conn: &x11rb::rust_connection::RustConnection) -> Result<Self, String> {
        Ok(Self {
            net_wm_pid: intern_atom(conn, b"_NET_WM_PID")?,
            net_wm_name: intern_atom(conn, b"_NET_WM_NAME")?,
            utf8_string: intern_atom(conn, b"UTF8_STRING")?,
            wm_protocols: intern_atom(conn, b"WM_PROTOCOLS")?,
            wm_delete: intern_atom(conn, b"WM_DELETE_WINDOW")?,
        })
    }
}

#[cfg(target_os = "linux")]
fn intern_atom(conn: &x11rb::rust_connection::RustConnection, name: &[u8]) -> Result<u32, String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    conn.intern_atom(false, name)
        .map_err(|e| format!("X11 intern_atom: {e}"))?
        .reply()
        .map(|r| r.atom)
        .map_err(|e| format!("X11 intern_atom reply: {e}"))
}

#[cfg(target_os = "linux")]
fn send_x11_scroll(position: [i16; 2], notches: i32) -> Result<(), String> {
    use x11rb::connection::Connection;
    let (conn, screen) = x11_connect()?;
    let root = conn.setup().roots[screen].root;
    xtest_move(&conn, root, position)?;
    let button = if notches > 0 { 4 } else { 5 };
    for _ in 0..notches.unsigned_abs() {
        xtest_click_button(&conn, root, button, position)?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn find_matching_window(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    pid: u32,
    atoms: &X11Atoms,
) -> Result<Option<OsWindowInfo>, String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    if let Some(info) = inspect_candidate_window(conn, win, pid, atoms)? {
        return Ok(Some(info));
    }
    let tree = conn
        .query_tree(win)
        .map_err(|e| format!("X11 query_tree: {e}"))?;
    for child in tree
        .reply()
        .map_err(|e| format!("X11 query_tree reply: {e}"))?
        .children
    {
        if let Some(found) = find_matching_window(conn, child, pid, atoms)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn inspect_candidate_window(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    pid: u32,
    atoms: &X11Atoms,
) -> Result<Option<OsWindowInfo>, String> {
    let title = read_window_title(conn, win, atoms)?;
    let pid_ok = read_window_pid(conn, win, atoms)? == Some(pid);
    let title_ok = title.as_deref().is_some_and(|t| t.contains("Oblikovati"));
    if !pid_ok && !title_ok {
        return Ok(None);
    }
    let bounds = read_window_bounds(conn, win)?;
    Ok(
        (bounds[2] >= 100 && bounds[3] >= 100).then(|| OsWindowInfo {
            window_id: win,
            title: title.unwrap_or_default(),
            bounds,
        }),
    )
}

#[cfg(target_os = "linux")]
fn read_window_pid(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    atoms: &X11Atoms,
) -> Result<Option<u32>, String> {
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
    let reply = conn
        .get_property(false, win, atoms.net_wm_pid, AtomEnum::CARDINAL, 0, 1)
        .map_err(|e| format!("X11 get _NET_WM_PID: {e}"))?
        .reply()
        .map_err(|e| format!("X11 _NET_WM_PID reply: {e}"))?;
    Ok(reply.value32().and_then(|mut it| it.next()))
}

#[cfg(target_os = "linux")]
fn read_window_title(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    atoms: &X11Atoms,
) -> Result<Option<String>, String> {
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
    let props = [
        (atoms.net_wm_name, atoms.utf8_string),
        (AtomEnum::WM_NAME.into(), AtomEnum::STRING.into()),
    ];
    for (prop, ty) in props {
        let cookie = conn
            .get_property(false, win, prop, ty, 0, 256)
            .map_err(|e| format!("X11 title: {e}"))?;
        let val = cookie
            .reply()
            .map_err(|e| format!("X11 title reply: {e}"))?
            .value;
        if !val.is_empty() {
            return Ok(Some(String::from_utf8_lossy(&val).into_owned()));
        }
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn read_window_bounds(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
) -> Result<[i16; 4], String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let geom = conn
        .get_geometry(win)
        .map_err(|e| format!("X11 get_geometry: {e}"))?
        .reply()
        .map_err(|e| format!("X11 get_geometry reply: {e}"))?;
    Ok([geom.x, geom.y, geom.width as i16, geom.height as i16])
}
