// SPDX-License-Identifier: GPL-2.0-only
//! Opt-in Wayland `ydotool` pointer and keyboard dispatch for native BDD input (#4301).
//!
//! Selected only when `WAYLAND_DISPLAY` is set and either `OBK_BDD_WAYLAND=1` or no X11
//! `DISPLAY` exists. `ydotool` needs a running `ydotoold` and writable `/dev/uinput`; the
//! managed Weston/Labwc harness keeps the XTest path because its outer Xvfb forwards input.

use crate::input::{InputChannelProvenance, InputProvenanceLedger};
use crate::input_actions::{
    KEYSYM_ALT_L, KEYSYM_BACKSPACE, KEYSYM_CONTROL_L, KEYSYM_DELETE, KEYSYM_ESCAPE, KEYSYM_RETURN,
    KEYSYM_SHIFT_L, KEYSYM_TAB, interpolate_drag_points,
};
use crate::input_platform::PointerAction;

/// Return whether native input should go through `ydotool` instead of X11 XTest.
pub(crate) fn use_wayland_backend() -> bool {
    use_wayland_backend_from(|name| std::env::var(name).ok())
}

fn use_wayland_backend_from(lookup: impl Fn(&str) -> Option<String>) -> bool {
    let has_wayland = lookup("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let forced = lookup("OBK_BDD_WAYLAND").is_some_and(|v| v == "1");
    let no_x11 = lookup("DISPLAY").is_none_or(|v| v.is_empty());
    has_wayland && (forced || no_x11)
}

/// Without its daemon `ydotool` gives an error only at the first click of a scenario.
pub(crate) fn require_daemon() -> Result<(), String> {
    require_daemon_in(std::path::Path::new("/proc"))
}

fn require_daemon_in(proc_dir: &std::path::Path) -> Result<(), String> {
    let running = std::fs::read_dir(proc_dir)
        .map_err(|e| format!("read {}: {e}", proc_dir.display()))?
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("comm")).ok())
        .any(|name| name.trim() == "ydotoold");
    running.then_some(()).ok_or_else(|| {
        "native Wayland input: expected a running ydotoold and a writable /dev/uinput; \
         `cargo xtask bdd run --compositor wayland-weston` needs neither"
            .to_owned()
    })
}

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

fn wayland_move_to(action: &str, pos: [i16; 2]) -> Result<(), String> {
    let (x, y) = (pos[0].to_string(), pos[1].to_string());
    run_ydotool(action, &["mousemove", "--absolute", "-x", &x, "-y", &y])
}

fn record_wayland(ledger: &mut InputProvenanceLedger, label: String) -> Result<(), String> {
    ledger.record(label, InputChannelProvenance::NativeOsWayland)
}

/// Click, double-click, or right-click at `position` through `ydotool`.
pub(crate) fn dispatch_wayland_pointer(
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
    let [x, y] = position;
    record_wayland(ledger, format!("wayland_{}({x},{y})", action.label()))
}

/// Scroll the wheel by `notches` at `position` through `ydotool`.
pub(crate) fn dispatch_wayland_scroll(
    ledger: &mut InputProvenanceLedger,
    position: [i16; 2],
    notches: i32,
) -> Result<(), String> {
    wayland_move_to("scroll", position)?;
    let delta = notches.to_string();
    run_ydotool("scroll", &["mousemove", "--wheel", "--", "0", &delta])?;
    let [x, y] = position;
    record_wayland(ledger, format!("wayland_scroll({x},{y},{notches})"))
}

/// Left-drag from `from` to `to` through `steps` interpolated pointer moves via `ydotool`.
pub(crate) fn dispatch_wayland_drag(
    ledger: &mut InputProvenanceLedger,
    from: [i16; 2],
    to: [i16; 2],
    steps: usize,
) -> Result<(), String> {
    wayland_move_to("drag", from)?;
    run_ydotool("drag", &["click", "0x40"])?;
    for point in interpolate_drag_points(from, to, steps) {
        wayland_move_to("drag", point)?;
    }
    run_ydotool("drag", &["click", "0x80"])?;
    let label = format!(
        "wayland_drag({},{})->({},{})",
        from[0], from[1], to[0], to[1]
    );
    record_wayland(ledger, label)
}

/// Press `modifiers`, tap `keysym`, and release the modifiers through `ydotool key`.
pub(crate) fn dispatch_wayland_key_combo(
    ledger: &mut InputProvenanceLedger,
    modifiers: &[u32],
    keysym: u32,
) -> Result<(), String> {
    let seq = key_combo_sequence(modifiers, keysym)?;
    let mut args = vec!["key"];
    args.extend(seq.iter().map(String::as_str));
    run_ydotool("key_combo", &args)?;
    record_wayland(
        ledger,
        format!("wayland_key_combo({modifiers:?},{keysym:#x})"),
    )
}

fn key_combo_sequence(modifiers: &[u32], keysym: u32) -> Result<Vec<String>, String> {
    let mods = modifiers
        .iter()
        .map(|&m| keysym_to_evdev(m))
        .collect::<Result<Vec<_>, _>>()?;
    let code = keysym_to_evdev(keysym)?;
    let mut seq: Vec<String> = mods.iter().map(|m| format!("{m}:1")).collect();
    seq.push(format!("{code}:1"));
    seq.push(format!("{code}:0"));
    seq.extend(mods.iter().rev().map(|m| format!("{m}:0")));
    Ok(seq)
}

/// Type printable text through `ydotool type`.
pub(crate) fn dispatch_wayland_type_text(
    ledger: &mut InputProvenanceLedger,
    text: &str,
) -> Result<(), String> {
    run_ydotool("type_text", &["type", "--", text])?;
    record_wayland(ledger, format!("wayland_type_text({text:?})"))
}

/// Control and navigation keysyms → Linux evdev keycodes (`input-event-codes.h`).
const CONTROL_KEYCODES: &[(u32, u16)] = &[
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
/// evdev keycodes for `a..=z` in alphabetical order (QWERTY scan positions).
const LETTER_KEYCODES: [u16; 26] = [
    30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45,
    21, 44,
];
/// evdev keycodes for `0..=9`; `0` sits after `9` on the number row.
const DIGIT_KEYCODES: [u16; 10] = [11, 2, 3, 4, 5, 6, 7, 8, 9, 10];
/// evdev keycodes for F1..=F12; F11/F12 are not contiguous with F1..F10.
const FUNCTION_KEYCODES: [u16; 12] = [59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 87, 88];
const KEYSYM_F1: u32 = 0xFFBE;

/// Map an X11 keysym to the Linux evdev keycode `ydotool key` expects.
pub(crate) fn keysym_to_evdev(keysym: u32) -> Result<u16, String> {
    control_keycode(keysym)
        .or_else(|| ascii_keycode(keysym))
        .or_else(|| function_keycode(keysym))
        .ok_or_else(|| {
            format!(
                "wayland evdev keycode not mapped for keysym {keysym:#x}: expected a control key, ASCII letter/digit, or F1-F12"
            )
        })
}

fn control_keycode(keysym: u32) -> Option<u16> {
    CONTROL_KEYCODES
        .iter()
        .find(|&&(k, _)| k == keysym)
        .map(|&(_, code)| code)
}

fn ascii_keycode(keysym: u32) -> Option<u16> {
    let ch = char::from_u32(keysym).filter(char::is_ascii)?;
    if ch.is_ascii_alphabetic() {
        let index = ch.to_ascii_lowercase() as usize - 'a' as usize;
        return LETTER_KEYCODES.get(index).copied();
    }
    ch.to_digit(10)
        .and_then(|d| DIGIT_KEYCODES.get(d as usize).copied())
}

fn function_keycode(keysym: u32) -> Option<u16> {
    let index = keysym.checked_sub(KEYSYM_F1)?;
    FUNCTION_KEYCODES.get(index as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_letters_digits_and_function_keys() {
        assert_eq!(keysym_to_evdev(u32::from(b'a')), Ok(30));
        assert_eq!(keysym_to_evdev(u32::from(b'Z')), Ok(44));
        assert_eq!(keysym_to_evdev(u32::from(b'q')), Ok(16));
        assert_eq!(keysym_to_evdev(u32::from(b'0')), Ok(11));
        assert_eq!(keysym_to_evdev(u32::from(b'1')), Ok(2));
        assert_eq!(keysym_to_evdev(KEYSYM_F1), Ok(59));
        assert_eq!(keysym_to_evdev(KEYSYM_F1 + 3), Ok(62));
        assert_eq!(keysym_to_evdev(KEYSYM_F1 + 11), Ok(88));
    }

    #[test]
    fn keeps_control_keys_and_rejects_unmapped() {
        assert_eq!(keysym_to_evdev(KEYSYM_CONTROL_L), Ok(29));
        assert_eq!(keysym_to_evdev(KEYSYM_ESCAPE), Ok(1));
        let err = keysym_to_evdev(u32::from(b'!')).unwrap_err();
        assert!(err.contains("0x21"), "{err}");
        assert!(keysym_to_evdev(KEYSYM_F1 + 12).is_err());
    }

    #[test]
    fn key_combo_presses_modifiers_around_the_key() {
        let seq = key_combo_sequence(&[KEYSYM_CONTROL_L], u32::from(b'z')).unwrap();
        assert_eq!(seq, ["29:1", "44:1", "44:0", "29:0"]);
    }

    #[test]
    fn wayland_backend_selection_respects_display_and_opt_in_flag() {
        let selected = |pairs: &[(&str, &str)]| {
            use_wayland_backend_from(|name| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| (*v).to_owned())
            })
        };
        assert!(!selected(&[("DISPLAY", ":1")]));
        assert!(!selected(&[
            ("WAYLAND_DISPLAY", "wayland-0"),
            ("DISPLAY", ":1"),
        ]));
        assert!(selected(&[("WAYLAND_DISPLAY", "wayland-0")]));
        assert!(selected(&[
            ("WAYLAND_DISPLAY", "wayland-0"),
            ("DISPLAY", ":1"),
            ("OBK_BDD_WAYLAND", "1"),
        ]));
        assert!(!selected(&[
            ("WAYLAND_DISPLAY", ""),
            ("OBK_BDD_WAYLAND", "1"),
        ]));
    }

    #[test]
    fn require_daemon_detects_ydotoold_in_proc_tree() {
        let dir = tempfile::tempdir().unwrap();
        let other = dir.path().join("1234");
        std::fs::create_dir(&other).unwrap();
        std::fs::write(other.join("comm"), "weston\n").unwrap();

        let err = require_daemon_in(dir.path()).unwrap_err();
        assert!(err.contains("ydotoold"), "{err}");
        assert!(err.contains("wayland-weston"), "{err}");

        let daemon = dir.path().join("5678");
        std::fs::create_dir(&daemon).unwrap();
        std::fs::write(daemon.join("comm"), "ydotoold\n").unwrap();
        assert_eq!(require_daemon_in(dir.path()), Ok(()));
    }
}
