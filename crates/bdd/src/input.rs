// SPDX-License-Identifier: GPL-2.0-only
//! Input-channel provenance enforcement, native OS X11 XTest input, X11 window-property
//! inspection (`_NET_WM_PID`, `_NET_WM_NAME`, `WM_DELETE_WINDOW`), and AT-SPI / AccessKit probes.

use serde::{Deserialize, Serialize};

/// Provenance channel that delivered an input action into the running `oblikovati` process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputChannelProvenance {
    NativeOsX11XTest,
    NativeOsWayland,
    NativeOsWin32,
    NativeOsMacOsQuartz,
    PublicWireApi,
    Synthetic,
}

impl InputChannelProvenance {
    /// Return `true` when this provenance represents synthetic (non-acceptance) input (`InputChannelProvenance::Synthetic.is_synthetic()`).
    pub const fn is_synthetic(self) -> bool {
        matches!(self, Self::Synthetic)
    }

    /// Return `true` when this provenance originates from a native OS input subsystem (`InputChannelProvenance::NativeOsX11XTest.is_native_os()`).
    pub const fn is_native_os(self) -> bool {
        matches!(
            self,
            Self::NativeOsX11XTest
                | Self::NativeOsWayland
                | Self::NativeOsWin32
                | Self::NativeOsMacOsQuartz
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
    /// Center screen coordinate `[x, y]` of the observed OS window (`win.center()`).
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
    /// Construct a ledger whose acceptance-mode strictness follows `OBK_BDD_ACCEPTANCE`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// let _ledger = InputProvenanceLedger::from_env();
    /// ```
    pub fn from_env() -> Self {
        let acceptance = std::env::var("OBK_BDD_ACCEPTANCE")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"));
        Self::new(acceptance)
    }

    /// Construct a ledger with explicit acceptance-mode enforcement.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// assert!(InputProvenanceLedger::new(true).acceptance_mode());
    /// ```
    pub fn new(acceptance_mode: bool) -> Self {
        Self {
            acceptance_mode,
            entries: Vec::new(),
        }
    }

    /// Return whether strict acceptance-mode validation is active on this ledger.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// assert!(!InputProvenanceLedger::new(false).acceptance_mode());
    /// ```
    pub fn acceptance_mode(&self) -> bool {
        self.acceptance_mode
    }

    /// Return all recorded input provenance entries in chronological order.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// assert!(InputProvenanceLedger::new(true).entries().is_empty());
    /// ```
    pub fn entries(&self) -> &[RecordedInput] {
        &self.entries
    }

    /// Return `true` when at least one native OS input action has been recorded.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// assert!(!InputProvenanceLedger::new(true).has_native_os_input());
    /// ```
    pub fn has_native_os_input(&self) -> bool {
        self.entries.iter().any(|e| e.provenance.is_native_os())
    }

    /// Record one input action and reject synthetic channels in acceptance mode.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::{InputChannelProvenance, InputProvenanceLedger};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// assert!(ledger.record("click", InputChannelProvenance::NativeOsX11XTest).is_ok());
    /// ```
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

    /// Verify that no synthetic input actions were recorded when acceptance mode is active.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::InputProvenanceLedger;
    /// assert!(InputProvenanceLedger::new(true).verify_acceptance().is_ok());
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::NativeOsInput;
    /// let _win = NativeOsInput::find_window_by_pid(std::process::id());
    /// ```
    #[cfg(target_os = "linux")]
    pub fn find_window_by_pid(pid: u32) -> Result<Option<OsWindowInfo>, String> {
        use x11rb::connection::Connection;
        if crate::nested_weston::is_active() {
            return crate::nested_weston::find_window(pid);
        }
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        let atoms = X11Atoms::intern(&conn)?;
        find_matching_window(&conn, root, pid, &atoms)
    }

    /// Send a real OS `WM_DELETE_WINDOW` close request to `window_id`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::NativeOsInput;
    /// let _ = NativeOsInput::send_window_close(1);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn send_window_close(window_id: u32) -> Result<(), String> {
        use x11rb::protocol::xproto::{
            ClientMessageData, ClientMessageEvent, ConnectionExt as _, EventMask,
        };
        let (conn, _) = x11_connect()?;
        let atoms = X11Atoms::intern(&conn)?;
        let message_payload = ClientMessageData::from([atoms.wm_delete, 0, 0, 0, 0]);
        let event = ClientMessageEvent::new(32, window_id, atoms.wm_protocols, message_payload);
        // The answer of the server proves the delivery; a closed connection can lose the request.
        conn.send_event(false, window_id, EventMask::NO_EVENT, event)
            .map_err(|e| format!("X11 send WM_DELETE_WINDOW: {e}"))?
            .check()
            .map_err(|e| format!("X11 window {window_id} refused WM_DELETE_WINDOW: {e}"))
    }

    /// Send a real left mouse click at screen coordinates `[x, y]` through Linux X11 XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_click(&mut ledger, [100, 100]);
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_scroll(&mut ledger, [100, 100], 1);
    /// ```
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

    /// Probe whether the desktop accessibility subsystem is reachable on the host OS.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::NativeOsInput;
    /// let _available = NativeOsInput::probe_accessibility_bus();
    /// ```
    pub fn probe_accessibility_bus() -> bool {
        crate::a11y::probe_accessibility_bus()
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
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::MOTION_NOTIFY_EVENT;
    use x11rb::protocol::xtest::ConnectionExt as _;
    conn.xtest_fake_input(MOTION_NOTIFY_EVENT, 0, 0, root, pos[0], pos[1], 0)
        .map_err(|e| format!("XTest motion: {e}"))?
        .check()
        .map_err(|e| format!("XTest motion check: {e}"))?;
    conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(25));
    Ok(())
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
    for (idx, ev) in [BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT]
        .into_iter()
        .enumerate()
    {
        conn.xtest_fake_input(ev, button, 0, root, pos[0], pos[1], 0)
            .map_err(|e| format!("XTest button {button}: {e}"))?
            .check()
            .map_err(|e| format!("XTest button check: {e}"))?;
        conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
        if idx == 0 && matches!(button, 1..=3) {
            std::thread::sleep(std::time::Duration::from_millis(35));
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) struct X11Atoms {
    net_wm_pid: u32,
    net_wm_name: u32,
    utf8_string: u32,
    wm_protocols: u32,
    wm_delete: u32,
}

#[cfg(target_os = "linux")]
impl X11Atoms {
    pub(crate) fn intern(conn: &x11rb::rust_connection::RustConnection) -> Result<Self, String> {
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
pub(crate) fn intern_atom(
    conn: &x11rb::rust_connection::RustConnection,
    name: &[u8],
) -> Result<u32, String> {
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
pub(crate) fn find_matching_window(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    pid: u32,
    atoms: &X11Atoms,
) -> Result<Option<OsWindowInfo>, String> {
    for child in query_child_windows(conn, win)? {
        if let Some(found) = find_matching_window(conn, child, pid, atoms)? {
            return Ok(Some(found));
        }
    }
    inspect_candidate_window(conn, win, pid, atoms)
}

#[cfg(target_os = "linux")]
pub(crate) fn query_child_windows(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
) -> Result<Vec<u32>, String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let reply = conn
        .query_tree(win)
        .map_err(|e| format!("X11 query_tree: {e}"))?
        .reply()
        .map_err(|e| format!("X11 query_tree reply: {e}"))?;
    Ok(reply.children)
}

#[cfg(target_os = "linux")]
fn inspect_candidate_window(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    pid: u32,
    atoms: &X11Atoms,
) -> Result<Option<OsWindowInfo>, String> {
    let title = read_window_title(conn, win, atoms)?;
    let is_target = read_window_pid(conn, win, atoms)? == Some(pid)
        || title.as_deref().is_some_and(|t| t.contains("Oblikovati"));
    if !is_target {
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
pub(crate) fn read_window_title(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    atoms: &X11Atoms,
) -> Result<Option<String>, String> {
    use x11rb::protocol::xproto::AtomEnum;
    let props = [
        (atoms.net_wm_name, atoms.utf8_string),
        (AtomEnum::WM_NAME.into(), AtomEnum::STRING.into()),
    ];
    for (prop, ty) in props {
        if let Some(text) = read_text_property(conn, win, prop, ty)? {
            return Ok(Some(text));
        }
    }
    Ok(None)
}

#[cfg(target_os = "linux")]
fn read_text_property(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
    prop: u32,
    ty: u32,
) -> Result<Option<String>, String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let val = conn
        .get_property(false, win, prop, ty, 0, 256)
        .map_err(|e| format!("X11 title: {e}"))?
        .reply()
        .map_err(|e| format!("X11 title reply: {e}"))?
        .value;
    Ok((!val.is_empty()).then(|| String::from_utf8_lossy(&val).into_owned()))
}

#[cfg(target_os = "linux")]
pub(crate) fn read_window_bounds(
    conn: &x11rb::rust_connection::RustConnection,
    win: u32,
) -> Result<[i16; 4], String> {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let geom = conn
        .get_geometry(win)
        .map_err(|e| format!("X11 get_geometry: {e}"))?
        .reply()
        .map_err(|e| format!("X11 get_geometry reply: {e}"))?;
    let trans = conn
        .translate_coordinates(win, geom.root, 0, 0)
        .map_err(|e| format!("X11 translate_coordinates: {e}"))?
        .reply()
        .map_err(|e| format!("X11 translate_coordinates reply: {e}"))?;
    Ok([
        trans.dst_x,
        trans.dst_y,
        geom.width as i16,
        geom.height as i16,
    ])
}
