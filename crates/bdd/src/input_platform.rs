// SPDX-License-Identifier: GPL-2.0-only
//! Cross-platform native OS pointer and keyboard dispatch (Linux X11 XTest,
//! Windows Win32 `user32.dll`, macOS CoreGraphics `CGEvent`) with provenance recording (#4301).

use crate::input::InputProvenanceLedger;
#[cfg(target_os = "macos")]
use crate::input_platform_scripts::macos_scripts;
#[cfg(target_os = "windows")]
use crate::input_platform_scripts::win32_scripts;

/// Pointer click variant dispatched through the host OS input subsystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerAction {
    Hover,
    Click,
    DoubleClick,
    RightClick,
}

impl PointerAction {
    /// Canonical lowercase action label used in provenance records and diagnostics.
    ///
    /// # Example
    /// ```
    /// use oblikovati_bdd::PointerAction;
    /// assert_eq!(PointerAction::DoubleClick.label(), "double_click");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Click => "click",
            Self::DoubleClick => "double_click",
            Self::RightClick => "right_click",
        }
    }
}

/// Dispatch a pointer click, double-click, or right-click at screen coordinates `[x, y]`.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{InputProvenanceLedger, PointerAction, dispatch_pointer_action};
/// let mut ledger = InputProvenanceLedger::new(true);
/// let _ = dispatch_pointer_action(&mut ledger, PointerAction::Click, [100, 100]);
/// ```
pub fn dispatch_pointer_action(
    ledger: &mut InputProvenanceLedger,
    action: PointerAction,
    position: [i16; 2],
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        dispatch_linux_pointer(ledger, action, position)
    }
    #[cfg(target_os = "windows")]
    {
        let script = win32_scripts::win32_pointer_script(action, position);
        run_powershell(&script, action.label())?;
        record_win32(
            ledger,
            format!("win32_{}({},{})", action.label(), position[0], position[1]),
        )
    }
    #[cfg(target_os = "macos")]
    {
        let script = macos_scripts::macos_pointer_script(action, position);
        run_jxa(&script, action.label())?;
        record_macos(
            ledger,
            format!("macos_{}({},{})", action.label(), position[0], position[1]),
        )
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (ledger, position);
        unsupported_platform_err(action.label())
    }
}

/// Dispatch a mouse wheel scroll at screen coordinates `[x, y]` by `notches` (`1..=20` abs).
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{InputProvenanceLedger, dispatch_scroll};
/// let mut ledger = InputProvenanceLedger::new(true);
/// let _ = dispatch_scroll(&mut ledger, [100, 100], 2);
/// ```
pub fn dispatch_scroll(
    ledger: &mut InputProvenanceLedger,
    position: [i16; 2],
    notches: i32,
) -> Result<(), String> {
    if notches == 0 || notches.unsigned_abs() > 20 {
        return Err(format!("scroll notches {notches}: expected 1..=20"));
    }
    #[cfg(target_os = "linux")]
    {
        if use_wayland_backend() {
            return dispatch_wayland_scroll(ledger, position, notches);
        }
        crate::input::NativeOsInput::x11_scroll(ledger, position, notches)
    }
    #[cfg(target_os = "windows")]
    {
        run_powershell(
            &win32_scripts::win32_scroll_script(position, notches),
            "scroll",
        )?;
        record_win32(
            ledger,
            format!("win32_scroll({},{},{notches})", position[0], position[1]),
        )
    }
    #[cfg(target_os = "macos")]
    {
        run_jxa(
            &macos_scripts::macos_scroll_script(position, notches),
            "scroll",
        )?;
        record_macos(
            ledger,
            format!("macos_scroll({},{},{notches})", position[0], position[1]),
        )
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (ledger, position, notches);
        unsupported_platform_err("scroll")
    }
}

/// Dispatch a left-button drag from `from` to `to` across `steps` interpolated frames.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{InputProvenanceLedger, dispatch_drag};
/// let mut ledger = InputProvenanceLedger::new(true);
/// let _ = dispatch_drag(&mut ledger, [100, 100], [160, 120], 4);
/// ```
pub fn dispatch_drag(
    ledger: &mut InputProvenanceLedger,
    from: [i16; 2],
    to: [i16; 2],
    steps: usize,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if use_wayland_backend() {
            return dispatch_wayland_drag(ledger, from, to);
        }
        crate::input::NativeOsInput::x11_drag(ledger, from, to, steps)
    }
    #[cfg(target_os = "windows")]
    {
        run_powershell(&win32_scripts::win32_drag_script(from, to, steps), "drag")?;
        let label = format!("win32_drag({},{})->({},{})", from[0], from[1], to[0], to[1]);
        record_win32(ledger, label)
    }
    #[cfg(target_os = "macos")]
    {
        run_jxa(&macos_scripts::macos_drag_script(from, to, steps), "drag")?;
        let label = format!("macos_drag({},{})->({},{})", from[0], from[1], to[0], to[1]);
        record_macos(ledger, label)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (ledger, from, to, steps);
        unsupported_platform_err("drag")
    }
}

/// Dispatch a modifier + key combination via native OS keyboard input.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{InputProvenanceLedger, KEYSYM_CONTROL_L, dispatch_key_combo};
/// let mut ledger = InputProvenanceLedger::new(true);
/// let _ = dispatch_key_combo(&mut ledger, &[KEYSYM_CONTROL_L], b'z' as u32);
/// ```
pub fn dispatch_key_combo(
    ledger: &mut InputProvenanceLedger,
    modifiers: &[u32],
    keysym: u32,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if use_wayland_backend() {
            return dispatch_wayland_key_combo(ledger, modifiers, keysym);
        }
        crate::input::NativeOsInput::x11_key_combo(ledger, modifiers, keysym)
    }
    #[cfg(target_os = "windows")]
    {
        dispatch_win32_key_combo(ledger, modifiers, keysym)
    }
    #[cfg(target_os = "macos")]
    {
        dispatch_macos_key_combo(ledger, modifiers, keysym)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (ledger, modifiers, keysym);
        unsupported_platform_err("key_combo")
    }
}

#[cfg(target_os = "windows")]
fn dispatch_win32_key_combo(
    ledger: &mut InputProvenanceLedger,
    modifiers: &[u32],
    keysym: u32,
) -> Result<(), String> {
    let script = win32_scripts::win32_key_combo_script(modifiers, keysym)?;
    run_powershell(&script, "key_combo")?;
    record_win32(
        ledger,
        format!("win32_key_combo({modifiers:?},{keysym:#x})"),
    )
}

#[cfg(target_os = "macos")]
fn dispatch_macos_key_combo(
    ledger: &mut InputProvenanceLedger,
    modifiers: &[u32],
    keysym: u32,
) -> Result<(), String> {
    let script = macos_scripts::macos_key_combo_script(modifiers, keysym)?;
    run_jxa(&script, "key_combo")?;
    record_macos(
        ledger,
        format!("macos_key_combo({modifiers:?},{keysym:#x})"),
    )
}

/// Dispatch printable ASCII text typing via native OS keyboard input.
///
/// # Example
/// ```no_run
/// use oblikovati_bdd::{InputProvenanceLedger, dispatch_type_text};
/// let mut ledger = InputProvenanceLedger::new(true);
/// let _ = dispatch_type_text(&mut ledger, "10,10");
/// ```
pub fn dispatch_type_text(ledger: &mut InputProvenanceLedger, text: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if use_wayland_backend() {
            return dispatch_wayland_type_text(ledger, text);
        }
        crate::input::NativeOsInput::x11_type_text(ledger, text)
    }
    #[cfg(target_os = "windows")]
    {
        run_powershell(&win32_scripts::win32_type_text_script(text)?, "type_text")?;
        record_win32(ledger, format!("win32_type_text({text:?})"))
    }
    #[cfg(target_os = "macos")]
    {
        run_jxa(&macos_scripts::macos_type_text_script(text)?, "type_text")?;
        record_macos(ledger, format!("macos_type_text({text:?})"))
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (ledger, text);
        unsupported_platform_err("type_text")
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn unsupported_platform_err(action: &str) -> Result<(), String> {
    Err(format!(
        "native OS {action} is not supported on OS {:?}: expected linux, windows, or macos",
        std::env::consts::OS
    ))
}

#[cfg(target_os = "linux")]
fn use_wayland_backend() -> bool {
    let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let forced = std::env::var_os("OBK_BDD_WAYLAND").is_some_and(|v| v == "1");
    let no_x11 = std::env::var_os("DISPLAY").is_none_or(|v| v.is_empty());
    has_wayland && (forced || no_x11)
}

#[cfg(target_os = "linux")]
fn run_ydotool(action: &str, args: &[&str]) -> Result<(), String> {
    let status = std::process::Command::new("ydotool")
        .args(args)
        .status()
        .map_err(|e| {
            format!("wayland {action}: spawn ydotool failed ({e}); install ydotool or set DISPLAY")
        })?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("wayland {action}: ydotool exited with {status}"))
}

#[cfg(target_os = "linux")]
fn wayland_move_to(action: &str, pos: [i16; 2]) -> Result<(), String> {
    let (x, y) = (pos[0].to_string(), pos[1].to_string());
    run_ydotool(action, &["mousemove", "--absolute", "-x", &x, "-y", &y])
}

#[cfg(target_os = "linux")]
fn record_wayland(ledger: &mut InputProvenanceLedger, label: String) -> Result<(), String> {
    ledger.record(label, crate::input::InputChannelProvenance::NativeOsWayland)
}

#[cfg(target_os = "linux")]
fn dispatch_wayland_pointer(
    ledger: &mut InputProvenanceLedger,
    action: PointerAction,
    position: [i16; 2],
) -> Result<(), String> {
    wayland_move_to(action.label(), position)?;
    let (btn, repeats) = match action {
        PointerAction::Hover => ("", 0),
        PointerAction::Click => ("0xC0", 1),
        PointerAction::DoubleClick => ("0xC0", 2),
        PointerAction::RightClick => ("0xC1", 1),
    };
    for _ in 0..repeats {
        run_ydotool(action.label(), &["click", btn])?;
    }
    record_wayland(
        ledger,
        format!(
            "wayland_{}({},{})",
            action.label(),
            position[0],
            position[1]
        ),
    )
}

#[cfg(target_os = "linux")]
fn dispatch_wayland_scroll(
    ledger: &mut InputProvenanceLedger,
    position: [i16; 2],
    notches: i32,
) -> Result<(), String> {
    wayland_move_to("scroll", position)?;
    let delta = notches.to_string();
    run_ydotool("scroll", &["mousemove", "--wheel", "--", "0", &delta])?;
    record_wayland(
        ledger,
        format!("wayland_scroll({},{},{notches})", position[0], position[1]),
    )
}

#[cfg(target_os = "linux")]
fn dispatch_wayland_drag(
    ledger: &mut InputProvenanceLedger,
    from: [i16; 2],
    to: [i16; 2],
) -> Result<(), String> {
    wayland_move_to("drag", from)?;
    run_ydotool("drag", &["click", "0x40"])?;
    wayland_move_to("drag", to)?;
    run_ydotool("drag", &["click", "0x80"])?;
    record_wayland(
        ledger,
        format!(
            "wayland_drag({},{})->({},{})",
            from[0], from[1], to[0], to[1]
        ),
    )
}

#[cfg(target_os = "linux")]
fn dispatch_wayland_key_combo(
    ledger: &mut InputProvenanceLedger,
    modifiers: &[u32],
    keysym: u32,
) -> Result<(), String> {
    let mut seq = Vec::with_capacity((modifiers.len() + 1) * 2 + 1);
    seq.push("key".to_owned());
    for &m in modifiers {
        seq.push(format!("{}:1", keysym_to_evdev(m)?));
    }
    let code = keysym_to_evdev(keysym)?;
    seq.push(format!("{code}:1"));
    seq.push(format!("{code}:0"));
    for &m in modifiers.iter().rev() {
        seq.push(format!("{}:0", keysym_to_evdev(m)?));
    }
    let refs: Vec<&str> = seq.iter().map(String::as_str).collect();
    run_ydotool("key_combo", &refs)?;
    record_wayland(
        ledger,
        format!("wayland_key_combo({modifiers:?},{keysym:#x})"),
    )
}

#[cfg(target_os = "linux")]
fn dispatch_wayland_type_text(
    ledger: &mut InputProvenanceLedger,
    text: &str,
) -> Result<(), String> {
    run_ydotool("type_text", &["type", "--", text])?;
    record_wayland(ledger, format!("wayland_type_text({text:?})"))
}

#[cfg(target_os = "linux")]
fn keysym_to_evdev(keysym: u32) -> Result<u16, String> {
    use crate::input_actions::*;
    const TABLE: &[(u32, u16)] = &[
        (KEYSYM_ESCAPE, 1),
        (KEYSYM_BACKSPACE, 14),
        (KEYSYM_TAB, 15),
        (KEYSYM_RETURN, 28),
        (KEYSYM_CONTROL_L, 29),
        (KEYSYM_SHIFT_L, 42),
        (KEYSYM_ALT_L, 56),
        (KEYSYM_DELETE, 111),
        (0xFF50, 102),
        (0xFF51, 105),
        (0xFF52, 103),
        (0xFF53, 106),
        (0xFF54, 108),
        (0xFF57, 107),
    ];
    TABLE
        .iter()
        .find(|&&(k, _)| k == keysym)
        .map(|&(_, code)| code)
        .ok_or_else(|| format!("wayland evdev keycode not mapped for keysym {keysym:#x}"))
}

#[cfg(target_os = "linux")]
fn dispatch_linux_pointer(
    ledger: &mut InputProvenanceLedger,
    action: PointerAction,
    position: [i16; 2],
) -> Result<(), String> {
    if use_wayland_backend() {
        return dispatch_wayland_pointer(ledger, action, position);
    }
    use crate::input::NativeOsInput;
    match action {
        PointerAction::Hover => NativeOsInput::x11_hover(ledger, position),
        PointerAction::Click => NativeOsInput::x11_click(ledger, position),
        PointerAction::DoubleClick => NativeOsInput::x11_double_click(ledger, position),
        PointerAction::RightClick => NativeOsInput::x11_right_click(ledger, position),
    }
}

#[cfg(target_os = "windows")]
fn record_win32(ledger: &mut InputProvenanceLedger, action: String) -> Result<(), String> {
    ledger.record(action, crate::input::InputChannelProvenance::NativeOsWin32)
}

#[cfg(target_os = "macos")]
fn record_macos(ledger: &mut InputProvenanceLedger, action: String) -> Result<(), String> {
    ledger.record(
        action,
        crate::input::InputChannelProvenance::NativeOsMacOsQuartz,
    )
}

#[cfg(target_os = "windows")]
fn run_powershell(script: &str, label: &str) -> Result<(), String> {
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .map_err(|e| format!("spawn powershell for {label}: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Win32 {label} failed: {}", stderr.trim()));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn run_jxa(script: &str, label: &str) -> Result<(), String> {
    let out = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", script])
        .output()
        .map_err(|e| format!("spawn osascript for {label}: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("macOS Quartz {label} failed: {}", stderr.trim()));
    }
    Ok(())
}
