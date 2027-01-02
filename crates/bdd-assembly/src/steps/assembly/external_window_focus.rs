// SPDX-License-Identifier: GPL-2.0-only
//! Fail-closed foreground-window probe used before closing an external file browser (#4302).
//!
//! A close shortcut is only sent once a window that is positively identified as *not*
//! Oblikovati owns the keyboard focus; an unknown, empty, or Oblikovati-owned foreground
//! window is never treated as the file browser.

use std::{process::Command, time::Duration};

/// Wait until a non-Oblikovati window is focused and return its title.
///
/// Fails with the last probe diagnostic when no external window gains focus before `timeout`.
pub(crate) fn wait_for_external_window_focus(timeout: Duration) -> Result<String, String> {
    wait_for_external_title(timeout, focused_window_title)
}

/// The wait with a given probe, thus a test does not depend on the windows of its computer (#4430).
fn wait_for_external_title(
    timeout: Duration,
    probe: impl Fn() -> Result<String, String>,
) -> Result<String, String> {
    let mut last = String::from("no foreground-window probe completed");
    crate::wait::wait_for(timeout, || match probe().and_then(require_external) {
        Ok(title) => Some(title),
        Err(err) => {
            last = err;
            None
        }
    })
    .ok_or_else(|| {
        format!(
            "expected an external file browser window to gain focus within {timeout:?}; \
             last probe: {last}"
        )
    })
}

/// Accept `title` only when it names a window that is positively not Oblikovati.
pub(crate) fn require_external(title: String) -> Result<String, String> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err("expected a non-empty foreground window title, got \"\"".into());
    }
    if trimmed.to_ascii_lowercase().contains("oblikovati") {
        return Err(format!(
            "expected a non-Oblikovati foreground window, got {trimmed:?}"
        ));
    }
    Ok(trimmed.to_owned())
}

/// Run `program args` and return stdout, failing on spawn errors or a non-zero exit.
fn run_probe(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("spawn {program} {args:?}: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "{program} {args:?} exited with {}: {}",
            out.status,
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Parse `_NET_ACTIVE_WINDOW(WINDOW): window id # 0x1a00007` into a non-null window id.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn parse_active_window_id(out: &str) -> Result<String, String> {
    let id = out.split_whitespace().last().unwrap_or_default();
    let value = id
        .strip_prefix("0x")
        .and_then(|hex| u64::from_str_radix(hex, 16).ok());
    match value {
        Some(v) if v != 0 => Ok(id.to_owned()),
        _ => Err(format!(
            "expected `_NET_ACTIVE_WINDOW(WINDOW): window id # 0x<non-zero hex>`, got {:?}",
            out.trim()
        )),
    }
}

/// Parse `WM_NAME(STRING) = "Files"` into its non-empty quoted title.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn parse_wm_name(out: &str) -> Result<String, String> {
    let title = out
        .split_once('=')
        .map(|(_, value)| value.trim().trim_matches('"'))
        .unwrap_or_default();
    if title.is_empty() {
        return Err(format!(
            "expected `WM_NAME(STRING) = \"<title>\"`, got {:?}",
            out.trim()
        ));
    }
    Ok(title.to_owned())
}

#[cfg(target_os = "linux")]
fn focused_window_title() -> Result<String, String> {
    let active = run_probe("xprop", &["-root", "_NET_ACTIVE_WINDOW"])?;
    let id = parse_active_window_id(&active)?;
    let name = run_probe("xprop", &["-id", &id, "WM_NAME"])?;
    parse_wm_name(&name)
}

/// Send `modifiers + keysym` to whichever X11 window currently owns keyboard focus, without
/// refocusing Oblikovati first. Used to close an external file browser with `Alt+F4`.
#[cfg(target_os = "linux")]
pub(crate) fn send_focused_key_combo(modifiers: &[u32], keysym: u32) -> Result<(), String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
    use x11rb::protocol::xtest::ConnectionExt as _;

    let (conn, screen) = crate::input::x11_connect()?;
    let root = conn.setup().roots[screen].root;
    let setup = conn.setup();
    let min = setup.min_keycode;
    let count = setup.max_keycode.saturating_sub(min).saturating_add(1);
    let reply = conn
        .get_keyboard_mapping(min, count)
        .map_err(|e| format!("X11 get_keyboard_mapping: {e}"))?
        .reply()
        .map_err(|e| format!("X11 keyboard_mapping reply: {e}"))?;
    let per = usize::from(reply.keysyms_per_keycode);
    let lookup = |sym: u32| -> Result<u8, String> {
        let idx = reply
            .keysyms
            .chunks(per.max(1))
            .position(|chunk| chunk.contains(&sym))
            .ok_or_else(|| format!("X11 keycode not found for keysym {sym:#x}"))?;
        Ok(min.saturating_add(idx as u8))
    };
    let mods: Vec<u8> = modifiers
        .iter()
        .map(|&m| lookup(m))
        .collect::<Result<_, _>>()?;
    let main = lookup(keysym)?;
    let fake = |ev: u8, code: u8| -> Result<(), String> {
        conn.xtest_fake_input(ev, code, 0, root, 0, 0, 0)
            .map_err(|e| format!("XTest {code}: {e}"))?
            .check()
            .map_err(|e| format!("XTest check {code}: {e}"))
    };
    for &m in &mods {
        fake(KEY_PRESS_EVENT, m)?;
    }
    conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
    std::thread::sleep(Duration::from_millis(60));
    fake(KEY_PRESS_EVENT, main)?;
    conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
    std::thread::sleep(Duration::from_millis(80));
    fake(KEY_RELEASE_EVENT, main)?;
    for &m in mods.iter().rev() {
        fake(KEY_RELEASE_EVENT, m)?;
    }
    conn.flush().map_err(|e| format!("X11 flush: {e}"))
}

#[cfg(target_os = "windows")]
const WIN32_FOREGROUND_TITLE: &str = "Add-Type @\"\nusing System; using System.Runtime.InteropServices; using System.Text;\npublic static class ObkForeground {\n  [DllImport(\"user32.dll\")] public static extern IntPtr GetForegroundWindow();\n  [DllImport(\"user32.dll\", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);\n}\n\"@\n$h = [ObkForeground]::GetForegroundWindow(); if ($h -eq [IntPtr]::Zero) { exit 2 }\n$sb = New-Object System.Text.StringBuilder 512; [void][ObkForeground]::GetWindowText($h, $sb, 512); $sb.ToString()";

#[cfg(target_os = "windows")]
fn focused_window_title() -> Result<String, String> {
    let args = [
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        WIN32_FOREGROUND_TITLE,
    ];
    run_probe("powershell", &args).map(|out| out.trim().to_owned())
}

#[cfg(target_os = "macos")]
const MACOS_FRONTMOST_APP: &str = "tell application \"System Events\" to get name of first application process whose frontmost is true";

#[cfg(target_os = "macos")]
fn focused_window_title() -> Result<String, String> {
    run_probe("osascript", &["-e", MACOS_FRONTMOST_APP]).map(|out| out.trim().to_owned())
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn focused_window_title() -> Result<String, String> {
    Err(format!(
        "foreground-window probe unsupported on {}",
        std::env::consts::OS
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_window_id_rejects_null_and_malformed_ids() {
        let ok = parse_active_window_id("_NET_ACTIVE_WINDOW(WINDOW): window id # 0x1a00007\n");
        assert_eq!(ok.as_deref(), Ok("0x1a00007"));
        assert!(parse_active_window_id("_NET_ACTIVE_WINDOW(WINDOW): window id # 0x0").is_err());
        assert!(parse_active_window_id("_NET_ACTIVE_WINDOW:  not found.").is_err());
        assert!(parse_active_window_id("").is_err());
    }

    #[test]
    fn wm_name_rejects_missing_and_empty_titles() {
        assert_eq!(
            parse_wm_name("WM_NAME(STRING) = \"cad\"\n").as_deref(),
            Ok("cad")
        );
        assert!(parse_wm_name("WM_NAME:  not found.").is_err());
        assert!(parse_wm_name("WM_NAME(STRING) = \"\"").is_err());
        assert!(parse_wm_name("").is_err());
    }

    #[test]
    fn require_external_rejects_empty_and_oblikovati_windows() {
        assert_eq!(require_external(" Files ".into()).as_deref(), Ok("Files"));
        assert!(require_external(String::new()).is_err());
        assert!(require_external("Oblikovati - asm.oad".into()).is_err());
        assert!(require_external("oblikovati-head".into()).is_err());
    }

    #[test]
    fn wait_fails_closed_with_a_diagnostic_when_nothing_qualifies() {
        let own_window = || Ok("Oblikovati - asm.oad".to_owned());
        let err = wait_for_external_title(Duration::ZERO, own_window).unwrap_err();
        assert!(
            err.contains("expected an external file browser window"),
            "{err}"
        );
        assert!(err.contains("asm.oad"), "{err}");
    }
}
