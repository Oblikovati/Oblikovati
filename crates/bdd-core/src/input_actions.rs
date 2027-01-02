// SPDX-License-Identifier: GPL-2.0-only
//! Extended native OS pointer (`double_click`, `right_click`, `drag`) and keyboard
//! (`key_tap`, `key_combo`, `type_text`) actions with strict provenance recording (#4301).

#[path = "input_held_drag.rs"]
mod held_drag;

use crate::input::NativeOsInput;
#[cfg(target_os = "linux")]
use crate::input::{InputChannelProvenance, InputProvenanceLedger};
#[cfg(target_os = "linux")]
use crate::input::{x11_connect, xtest_click_button, xtest_move};
pub use held_drag::HeldDrag;
#[cfg(target_os = "linux")]
use std::{thread, time::Duration};

/// The time between two points of a drag. It is the speed of the hand, and not a wait for the
/// window: points without time between them come to one frame, and that frame shows a jump.
#[cfg(target_os = "linux")]
const DRAG_PACE: Duration = Duration::from_millis(5);

/// X11 keysym constants for common control and navigation keys.
pub const KEYSYM_RETURN: u32 = 0xFF0D;
pub const KEYSYM_ESCAPE: u32 = 0xFF1B;
pub const KEYSYM_TAB: u32 = 0xFF09;
/// X11 encodes Latin-1 keysyms, Space included, as the character code.
pub const KEYSYM_SPACE: u32 = 0x20;
pub const KEYSYM_BACKSPACE: u32 = 0xFF08;
pub const KEYSYM_DELETE: u32 = 0xFFFF;
pub const KEYSYM_HOME: u32 = 0xFF50;
pub const KEYSYM_LEFT: u32 = 0xFF51;
pub const KEYSYM_UP: u32 = 0xFF52;
pub const KEYSYM_RIGHT: u32 = 0xFF53;
pub const KEYSYM_DOWN: u32 = 0xFF54;
pub const KEYSYM_PAGE_UP: u32 = 0xFF55;
pub const KEYSYM_PAGE_DOWN: u32 = 0xFF56;
pub const KEYSYM_END: u32 = 0xFF57;
pub const KEYSYM_SHIFT_L: u32 = 0xFFE1;
pub const KEYSYM_CONTROL_L: u32 = 0xFFE3;
pub const KEYSYM_ALT_L: u32 = 0xFFE9;
/// `Super_L`; mapped to the Command modifier on macOS.
pub const KEYSYM_SUPER_L: u32 = 0xFFEB;

/// Linearly interpolate drag points from `from` to `to` across `steps >= 1` segments.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::interpolate_drag_points;
/// assert_eq!(interpolate_drag_points([0, 0], [10, 0], 2), vec![[5, 0], [10, 0]]);
/// ```
pub fn interpolate_drag_points(from: [i16; 2], to: [i16; 2], steps: usize) -> Vec<[i16; 2]> {
    let n = steps.max(1);
    (1..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let x = from[0] as f64 + (to[0] as f64 - from[0] as f64) * t;
            let y = from[1] as f64 + (to[1] as f64 - from[1] as f64) * t;
            [x.round() as i16, y.round() as i16]
        })
        .collect()
}

const SHIFTED_ASCII_SYMBOLS: &str = "!@#$%^&*()_+{}|:\"<>?~";

/// Map a printable ASCII character into `(x11_keysym, needs_shift)`.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::ascii_to_keysym;
/// assert_eq!(ascii_to_keysym('A').unwrap(), (b'A' as u32, true));
/// ```
pub fn ascii_to_keysym(ch: char) -> Result<(u32, bool), String> {
    if !ch.is_ascii() || ch.is_ascii_control() {
        return Err(format!("type_text char {ch:?}: expected printable ASCII"));
    }
    let shifted = ch.is_ascii_uppercase() || SHIFTED_ASCII_SYMBOLS.contains(ch);
    Ok((ch as u32, shifted))
}

const NAMED_KEYSYMS: &[(&str, u32)] = &[
    ("return", KEYSYM_RETURN),
    ("enter", KEYSYM_RETURN),
    ("escape", KEYSYM_ESCAPE),
    ("esc", KEYSYM_ESCAPE),
    ("tab", KEYSYM_TAB),
    ("space", KEYSYM_SPACE),
    ("backspace", KEYSYM_BACKSPACE),
    ("delete", KEYSYM_DELETE),
    ("del", KEYSYM_DELETE),
    ("home", KEYSYM_HOME),
    ("end", KEYSYM_END),
    ("left", KEYSYM_LEFT),
    ("arrowleft", KEYSYM_LEFT),
    ("up", KEYSYM_UP),
    ("arrowup", KEYSYM_UP),
    ("right", KEYSYM_RIGHT),
    ("arrowright", KEYSYM_RIGHT),
    ("down", KEYSYM_DOWN),
    ("arrowdown", KEYSYM_DOWN),
    ("pageup", KEYSYM_PAGE_UP),
    ("pgup", KEYSYM_PAGE_UP),
    ("pagedown", KEYSYM_PAGE_DOWN),
    ("pgdn", KEYSYM_PAGE_DOWN),
    ("shift", KEYSYM_SHIFT_L),
    ("ctrl", KEYSYM_CONTROL_L),
    ("control", KEYSYM_CONTROL_L),
    ("alt", KEYSYM_ALT_L),
    ("super", KEYSYM_SUPER_L),
    ("cmd", KEYSYM_SUPER_L),
    ("command", KEYSYM_SUPER_L),
    ("meta", KEYSYM_SUPER_L),
];

/// Resolve a symbolic key name (`"Return"`, `"Escape"`, `"Tab"`, `"BackSpace"`, `"Delete"`,
/// `"Ctrl"`, `"Shift"`, `"Alt"`, `"Super"`, or single ASCII character) to an X11 keysym.
///
/// # Example
/// ```
/// use oblikovati_bdd_core::{KEYSYM_RETURN, named_key_keysym};
/// assert_eq!(named_key_keysym("Return").unwrap(), KEYSYM_RETURN);
/// ```
pub fn named_key_keysym(name: &str) -> Result<u32, String> {
    let lower = name.trim().to_ascii_lowercase();
    if let Some(&(_, keysym)) = NAMED_KEYSYMS.iter().find(|&&(k, _)| k == lower) {
        return Ok(keysym);
    }
    if is_function_key_name(&lower) {
        return function_key_keysym(&lower);
    }
    let mut chars = lower.chars();
    if let (Some(ch), None) = (chars.next(), chars.next()) {
        return Ok(ascii_to_keysym(ch)?.0);
    }
    Err(format!(
        "unknown key name {name:?}: expected a named key, F1..F12, or single ASCII character"
    ))
}

fn is_function_key_name(lower: &str) -> bool {
    lower
        .strip_prefix('f')
        .and_then(|n| n.parse::<u32>().ok())
        .is_some_and(|n| (1..=12).contains(&n))
}

fn function_key_keysym(lower: &str) -> Result<u32, String> {
    let idx = lower
        .strip_prefix('f')
        .and_then(|n| n.parse::<u32>().ok())
        .filter(|n| (1..=12).contains(n))
        .ok_or_else(|| format!("function key {lower:?}: expected F1..F12"))?;
    Ok(0xFFBE + (idx - 1))
}

impl NativeOsInput {
    /// Move the OS pointer to screen coordinates `[x, y]` through X11 XTest without clicking.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_hover(&mut ledger, [100, 100]);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_hover(ledger: &mut InputProvenanceLedger, position: [i16; 2]) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        xtest_move(&conn, root, position)?;
        ledger.record(
            format!("x11_hover({},{})", position[0], position[1]),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Send a real left double-click at screen coordinates `[x, y]` through X11 XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_double_click(&mut ledger, [100, 100]);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_double_click(
        ledger: &mut InputProvenanceLedger,
        position: [i16; 2],
    ) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        xtest_move(&conn, root, position)?;
        xtest_click_button(&conn, root, 1, position)?;
        xtest_click_button(&conn, root, 1, position)?;
        ledger.record(
            format!("x11_double_click({},{})", position[0], position[1]),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Send a real right mouse click (button 3) at screen coordinates `[x, y]` through X11 XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_right_click(&mut ledger, [100, 100]);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_right_click(
        ledger: &mut InputProvenanceLedger,
        position: [i16; 2],
    ) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        xtest_move(&conn, root, position)?;
        xtest_click_button(&conn, root, 3, position)?;
        ledger.record(
            format!("x11_right_click({},{})", position[0], position[1]),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Send a real left-button pointer drag from `from` to `to` across `steps` motion frames.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_drag(&mut ledger, [100, 100], [140, 120], 4);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_drag(
        ledger: &mut InputProvenanceLedger,
        from: [i16; 2],
        to: [i16; 2],
        steps: usize,
    ) -> Result<(), String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT};
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        xtest_move(&conn, root, from)?;
        send_xtest_button(&conn, root, BUTTON_PRESS_EVENT, from, "drag press")?;
        for pt in interpolate_drag_points(from, to, steps) {
            xtest_move(&conn, root, pt)?;
            thread::sleep(DRAG_PACE);
        }
        send_xtest_button(&conn, root, BUTTON_RELEASE_EVENT, to, "drag release")?;
        conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
        let label = format!("x11_drag({},{})->({},{})", from[0], from[1], to[0], to[1]);
        ledger.record(label, InputChannelProvenance::NativeOsX11XTest)
    }

    /// Tap a single key by X11 keysym (`KEYSYM_RETURN`, `KEYSYM_ESCAPE`, etc.) through XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, KEYSYM_ESCAPE, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_key_tap(&mut ledger, KEYSYM_ESCAPE);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_key_tap(ledger: &mut InputProvenanceLedger, keysym: u32) -> Result<(), String> {
        Self::x11_key_combo(ledger, &[], keysym)
    }

    /// Press modifier keysyms, tap `keysym`, then release modifiers through XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, KEYSYM_CONTROL_L, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_key_combo(&mut ledger, &[KEYSYM_CONTROL_L], b'z' as u32);
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_key_combo(
        ledger: &mut InputProvenanceLedger,
        modifiers: &[u32],
        keysym: u32,
    ) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        focus_x11_oblikovati(&conn, root)?;
        let mod_codes = resolve_keycodes(&conn, modifiers)?;
        let main_code = resolve_keycode(&conn, keysym)?;
        send_key_sequence(&conn, root, &mod_codes, main_code)?;
        ledger.record(
            format!("x11_key_combo({modifiers:?},{keysym:#x})"),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }

    /// Type a printable ASCII text string into the focused X11 window through XTest.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{InputProvenanceLedger, NativeOsInput};
    /// let mut ledger = InputProvenanceLedger::new(true);
    /// let _ = NativeOsInput::x11_type_text(&mut ledger, "10,10");
    /// ```
    #[cfg(target_os = "linux")]
    pub fn x11_type_text(ledger: &mut InputProvenanceLedger, text: &str) -> Result<(), String> {
        use x11rb::connection::Connection;
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        focus_x11_oblikovati(&conn, root)?;
        let shift_code = resolve_keycode(&conn, KEYSYM_SHIFT_L)?;
        for ch in text.chars() {
            let (sym, shifted) = ascii_to_keysym(ch)?;
            let code = resolve_keycode(&conn, sym)?;
            let mods: &[u8] = if shifted { &[shift_code] } else { &[] };
            send_key_sequence(&conn, root, mods, code)?;
        }
        ledger.record(
            format!("x11_type_text({text:?})"),
            InputChannelProvenance::NativeOsX11XTest,
        )
    }
}

#[cfg(target_os = "linux")]
fn focus_x11_oblikovati(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
) -> Result<(), String> {
    let atoms = crate::input::X11Atoms::intern(conn)?;
    if let Some(win) = crate::input::find_matching_window(conn, root, u32::MAX, &atoms)? {
        crate::input_windows::focus_application(conn, win.window_id)?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn resolve_keycodes(
    conn: &x11rb::rust_connection::RustConnection,
    keysyms: &[u32],
) -> Result<Vec<u8>, String> {
    keysyms.iter().map(|&s| resolve_keycode(conn, s)).collect()
}

#[cfg(target_os = "linux")]
fn send_xtest_button(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
    event_type: u8,
    pos: [i16; 2],
    label: &str,
) -> Result<(), String> {
    use x11rb::protocol::xtest::ConnectionExt as _;
    conn.xtest_fake_input(event_type, 1, 0, root, pos[0], pos[1], 0)
        .map_err(|e| format!("XTest {label}: {e}"))?
        .check()
        .map_err(|e| format!("XTest {label} check: {e}"))
}

#[cfg(target_os = "linux")]
fn resolve_keycode(
    conn: &x11rb::rust_connection::RustConnection,
    keysym: u32,
) -> Result<u8, String> {
    let (min, per, keysyms) = fetch_keyboard_mapping(conn)?;
    if per == 0 {
        return Err("X11 keyboard mapping returned 0 keysyms per keycode".into());
    }
    for (idx, chunk) in keysyms.chunks(per).enumerate() {
        if chunk.first() == Some(&keysym) {
            return Ok(min.saturating_add(idx as u8));
        }
    }
    for (idx, chunk) in keysyms.chunks(per).enumerate() {
        if chunk.contains(&keysym) {
            return Ok(min.saturating_add(idx as u8));
        }
    }
    Err(format!("X11 keycode not found for keysym {keysym:#x}"))
}

#[cfg(target_os = "linux")]
fn fetch_keyboard_mapping(
    conn: &x11rb::rust_connection::RustConnection,
) -> Result<(u8, usize, Vec<u32>), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::ConnectionExt as _;
    let setup = conn.setup();
    let min = setup.min_keycode;
    let count = setup.max_keycode.saturating_sub(min).saturating_add(1);
    let reply = conn
        .get_keyboard_mapping(min, count)
        .map_err(|e| format!("X11 get_keyboard_mapping: {e}"))?
        .reply()
        .map_err(|e| format!("X11 keyboard_mapping reply: {e}"))?;
    Ok((min, usize::from(reply.keysyms_per_keycode), reply.keysyms))
}

#[cfg(target_os = "linux")]
fn send_key_sequence(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
    modifiers: &[u8],
    keycode: u8,
) -> Result<(), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
    for &m in modifiers {
        send_xtest_key(conn, root, KEY_PRESS_EVENT, m, "mod press")?;
    }
    send_xtest_key(conn, root, KEY_PRESS_EVENT, keycode, "key press")?;
    send_xtest_key(conn, root, KEY_RELEASE_EVENT, keycode, "key release")?;
    for &m in modifiers.iter().rev() {
        send_xtest_key(conn, root, KEY_RELEASE_EVENT, m, "mod release")?;
    }
    conn.flush().map_err(|e| format!("X11 flush: {e}"))
}

#[cfg(target_os = "linux")]
fn send_xtest_key(
    conn: &x11rb::rust_connection::RustConnection,
    root: u32,
    event_type: u8,
    keycode: u8,
    label: &str,
) -> Result<(), String> {
    use x11rb::protocol::xtest::ConnectionExt as _;
    conn.xtest_fake_input(event_type, keycode, 0, root, 0, 0, 0)
        .map_err(|e| format!("XTest {label} {keycode}: {e}"))?
        .check()
        .map_err(|e| format!("XTest {label} check: {e}"))
}
