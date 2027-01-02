// SPDX-License-Identifier: GPL-2.0-only
//! Windows Win32 (`user32.dll`) and macOS CoreGraphics (`CGEvent`) native input script builders
//! for cross-platform `crates/bdd` dispatch (#4301).

#[cfg(any(target_os = "windows", target_os = "macos", test))]
fn keysym_requires_shift(keysym: u32) -> bool {
    char::from_u32(keysym)
        .and_then(|c| crate::input_actions::ascii_to_keysym(c).ok())
        .is_some_and(|(_, shifted)| shifted)
}

#[cfg(any(target_os = "windows", test))]
pub mod win32_scripts {
    use super::keysym_requires_shift;
    use crate::{
        input_actions::{
            KEYSYM_ALT_L, KEYSYM_BACKSPACE, KEYSYM_CONTROL_L, KEYSYM_DELETE, KEYSYM_ESCAPE,
            KEYSYM_RETURN, KEYSYM_SHIFT_L, KEYSYM_TAB, interpolate_drag_points,
        },
        input_platform::PointerAction,
    };

    const WIN32_USER32_PREAMBLE: &str = r#"$obkDll = Join-Path ([IO.Path]::GetTempPath()) 'ObkWin32Input_v1.dll'; if (-not ('ObkWin32Input' -as [type])) { if (-not (Test-Path $obkDll)) { $tmp = "$obkDll.$PID.dll"; try { Add-Type -OutputAssembly $tmp -TypeDefinition '
using System;
using System.Runtime.InteropServices;
public static class ObkWin32Input {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, int d, UIntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint f, UIntPtr e);
}'; Move-Item -Force $tmp $obkDll -ErrorAction SilentlyContinue } catch { Remove-Item -Force $tmp -ErrorAction SilentlyContinue } }; if (Test-Path $obkDll) { Add-Type -Path $obkDll } else { Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class ObkWin32Input { [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y); [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, int d, UIntPtr e); [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint f, UIntPtr e); }' } }; "#;

    pub fn win32_pointer_script(action: PointerAction, pos: [i16; 2]) -> String {
        let (x, y) = (pos[0], pos[1]);
        let body = match action {
            PointerAction::Hover => "Start-Sleep -Milliseconds 10",
            PointerAction::Click => {
                "[ObkWin32Input]::mouse_event(2,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 35; [ObkWin32Input]::mouse_event(4,0,0,0,[UIntPtr]::Zero)"
            }
            PointerAction::DoubleClick => {
                "[ObkWin32Input]::mouse_event(2,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 35; [ObkWin32Input]::mouse_event(4,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 40; [ObkWin32Input]::mouse_event(2,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 35; [ObkWin32Input]::mouse_event(4,0,0,0,[UIntPtr]::Zero)"
            }
            PointerAction::RightClick => {
                "[ObkWin32Input]::mouse_event(8,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 35; [ObkWin32Input]::mouse_event(16,0,0,0,[UIntPtr]::Zero)"
            }
        };
        format!(
            "{WIN32_USER32_PREAMBLE}[ObkWin32Input]::SetCursorPos({x},{y}) | Out-Null; Start-Sleep -Milliseconds 25; {body}"
        )
    }

    pub fn win32_scroll_script(pos: [i16; 2], notches: i32) -> String {
        let wheel_delta = notches.saturating_mul(120);
        format!(
            "{WIN32_USER32_PREAMBLE}[ObkWin32Input]::SetCursorPos({},{}) | Out-Null; [ObkWin32Input]::mouse_event(2048,0,0,{wheel_delta},[UIntPtr]::Zero)",
            pos[0], pos[1]
        )
    }

    pub fn win32_drag_script(from: [i16; 2], to: [i16; 2], steps: usize) -> String {
        let mut cmds = vec![
            format!(
                "[ObkWin32Input]::SetCursorPos({},{}) | Out-Null",
                from[0], from[1]
            ),
            "[ObkWin32Input]::mouse_event(2,0,0,0,[UIntPtr]::Zero)".into(),
        ];
        for pt in interpolate_drag_points(from, to, steps) {
            cmds.push(format!(
                "[ObkWin32Input]::SetCursorPos({},{}) | Out-Null; Start-Sleep -Milliseconds 5",
                pt[0], pt[1]
            ));
        }
        cmds.push("[ObkWin32Input]::mouse_event(4,0,0,0,[UIntPtr]::Zero)".into());
        format!("{WIN32_USER32_PREAMBLE}{}", cmds.join("; "))
    }

    pub fn win32_key_combo_script(modifiers: &[u32], keysym: u32) -> Result<String, String> {
        let mut mod_vks = resolve_win32_modifiers(modifiers, keysym)?;
        let main_vk = win32_vk_code(keysym)?;
        let mut cmds = Vec::new();
        for &vk in &mod_vks {
            cmds.push(win32_keybd_cmd(vk, 0));
        }
        cmds.push(win32_keybd_cmd(main_vk, 0));
        cmds.push(win32_keybd_cmd(main_vk, 2));
        mod_vks.reverse();
        for vk in mod_vks {
            cmds.push(win32_keybd_cmd(vk, 2));
        }
        Ok(format!("{WIN32_USER32_PREAMBLE}{}", cmds.join("; ")))
    }

    pub fn win32_type_text_script(text: &str) -> Result<String, String> {
        let mut cmds = Vec::with_capacity(text.len() * 2);
        for ch in text.chars() {
            let (sym, shifted) = crate::input_actions::ascii_to_keysym(ch)?;
            let vk = win32_vk_code(sym)?;
            if shifted {
                cmds.push(win32_keybd_cmd(0x10, 0));
            }
            cmds.push(win32_keybd_cmd(vk, 0));
            cmds.push(win32_keybd_cmd(vk, 2));
            if shifted {
                cmds.push(win32_keybd_cmd(0x10, 2));
            }
        }
        Ok(format!("{WIN32_USER32_PREAMBLE}{}", cmds.join("; ")))
    }

    fn resolve_win32_modifiers(modifiers: &[u32], keysym: u32) -> Result<Vec<u8>, String> {
        let mut vks: Vec<u8> = modifiers
            .iter()
            .map(|&s| win32_vk_code(s))
            .collect::<Result<_, _>>()?;
        if keysym_requires_shift(keysym) && !vks.contains(&0x10) {
            vks.push(0x10);
        }
        Ok(vks)
    }

    fn win32_keybd_cmd(vk: u8, flags: u8) -> String {
        format!("[ObkWin32Input]::keybd_event({vk},0,{flags},[UIntPtr]::Zero)")
    }

    const WIN32_SPECIAL_VKS: &[(u32, u8)] = &[
        (KEYSYM_RETURN, 0x0D),
        (KEYSYM_ESCAPE, 0x1B),
        (KEYSYM_TAB, 0x09),
        (KEYSYM_BACKSPACE, 0x08),
        (KEYSYM_DELETE, 0x2E),
        (KEYSYM_SHIFT_L, 0x10),
        (KEYSYM_CONTROL_L, 0x11),
        (KEYSYM_ALT_L, 0x12),
        (0xFF50, 0x24), // Home
        (0xFF51, 0x25), // Left
        (0xFF52, 0x26), // Up
        (0xFF53, 0x27), // Right
        (0xFF54, 0x28), // Down
        (0xFF55, 0x21), // PageUp
        (0xFF56, 0x22), // PageDown
        (0xFF57, 0x23), // End
        (0xFF63, 0x2D), // Insert
        (0xFFBE, 0x70), // F1
        (0xFFBF, 0x71), // F2
        (0xFFC0, 0x72), // F3
        (0xFFC1, 0x73), // F4
        (0xFFC2, 0x74), // F5
        (0xFFC3, 0x75), // F6
        (0xFFC4, 0x76), // F7
        (0xFFC5, 0x77), // F8
        (0xFFC6, 0x78), // F9
        (0xFFC7, 0x79), // F10
        (0xFFC8, 0x7A), // F11
        (0xFFC9, 0x7B), // F12
        (b' ' as u32, 0x20),
        (b'\'' as u32, 0xDE),
        (b'"' as u32, 0xDE),
        (b',' as u32, 0xBC),
        (b'<' as u32, 0xBC),
        (b'-' as u32, 0xBD),
        (b'_' as u32, 0xBD),
        (b'.' as u32, 0xBE),
        (b'>' as u32, 0xBE),
        (b'/' as u32, 0xBF),
        (b'?' as u32, 0xBF),
        (b';' as u32, 0xBA),
        (b':' as u32, 0xBA),
        (b'=' as u32, 0xBB),
        (b'+' as u32, 0xBB),
        (b'[' as u32, 0xDB),
        (b'{' as u32, 0xDB),
        (b'\\' as u32, 0xDC),
        (b'|' as u32, 0xDC),
        (b']' as u32, 0xDD),
        (b'}' as u32, 0xDD),
        (b'`' as u32, 0xC0),
        (b'~' as u32, 0xC0),
        (b'!' as u32, 0x31),
        (b'@' as u32, 0x32),
        (b'#' as u32, 0x33),
        (b'$' as u32, 0x34),
        (b'%' as u32, 0x35),
        (b'^' as u32, 0x36),
        (b'&' as u32, 0x37),
        (b'*' as u32, 0x38),
        (b'(' as u32, 0x39),
        (b')' as u32, 0x30),
    ];

    pub fn win32_vk_code(keysym: u32) -> Result<u8, String> {
        if let Some(&(_, vk)) = WIN32_SPECIAL_VKS.iter().find(|&&(k, _)| k == keysym) {
            return Ok(vk);
        }
        match keysym {
            0x30..=0x39 | 0x41..=0x5A => Ok(keysym as u8),
            0x61..=0x7A => Ok((keysym - 0x20) as u8),
            0xFFBE..=0xFFC9 => Ok(0x70 + (keysym - 0xFFBE) as u8),
            other => Err(format!(
                "Win32 virtual-key code not mapped for keysym {other:#x}"
            )),
        }
    }
}

#[cfg(any(target_os = "macos", test))]
pub mod macos_scripts {
    use super::keysym_requires_shift;
    use crate::{
        input_actions::{
            KEYSYM_ALT_L, KEYSYM_BACKSPACE, KEYSYM_CONTROL_L, KEYSYM_DELETE, KEYSYM_ESCAPE,
            KEYSYM_RETURN, KEYSYM_SHIFT_L, KEYSYM_SUPER_L, KEYSYM_TAB, interpolate_drag_points,
        },
        input_platform::PointerAction,
    };

    const MACOS_CG_PREAMBLE: &str = "ObjC.import('CoreGraphics'); ";

    pub fn macos_pointer_script(action: PointerAction, pos: [i16; 2]) -> String {
        let (x, y) = (pos[0], pos[1]);
        let (down, up, btn, clicks) = macos_pointer_spec(action);
        format!(
            "{MACOS_CG_PREAMBLE}var pt={{x:{x},y:{y}}}; $.CGEventPost($.kCGHIDEventTap,$.CGEventCreateMouseEvent(null,$.kCGEventMouseMoved,pt,$.kCGMouseButtonLeft)); delay(0.025); for(var i=1;i<={clicks};i++){{if(i>1){{delay(0.04);}} var d=$.CGEventCreateMouseEvent(null,{down},pt,{btn}); $.CGEventSetIntegerValueField(d,$.kCGMouseEventClickState,i); $.CGEventPost($.kCGHIDEventTap,d); delay(0.035); var u=$.CGEventCreateMouseEvent(null,{up},pt,{btn}); $.CGEventSetIntegerValueField(u,$.kCGMouseEventClickState,i); $.CGEventPost($.kCGHIDEventTap,u);}}"
        )
    }

    fn macos_pointer_spec(action: PointerAction) -> (&'static str, &'static str, &'static str, u8) {
        const LEFT: (&str, &str, &str) = (
            "$.kCGEventLeftMouseDown",
            "$.kCGEventLeftMouseUp",
            "$.kCGMouseButtonLeft",
        );
        match action {
            PointerAction::Hover => (LEFT.0, LEFT.1, LEFT.2, 0),
            PointerAction::Click => (LEFT.0, LEFT.1, LEFT.2, 1),
            PointerAction::DoubleClick => (LEFT.0, LEFT.1, LEFT.2, 2),
            PointerAction::RightClick => (
                "$.kCGEventRightMouseDown",
                "$.kCGEventRightMouseUp",
                "$.kCGMouseButtonRight",
                1,
            ),
        }
    }

    pub fn macos_scroll_script(pos: [i16; 2], notches: i32) -> String {
        format!(
            "{MACOS_CG_PREAMBLE}var mv=$.CGEventCreateMouseEvent(null,$.kCGEventMouseMoved,{{x:{},y:{}}},$.kCGMouseButtonLeft); $.CGEventPost($.kCGHIDEventTap,mv); var ev=$.CGEventCreateScrollWheelEvent(null,$.kCGScrollEventUnitLine,1,{notches}); $.CGEventPost($.kCGHIDEventTap,ev);",
            pos[0], pos[1]
        )
    }

    pub fn macos_drag_script(from: [i16; 2], to: [i16; 2], steps: usize) -> String {
        let pts: Vec<String> = interpolate_drag_points(from, to, steps)
            .into_iter()
            .map(|p| format!("{{x:{},y:{}}}", p[0], p[1]))
            .collect();
        format!(
            "{MACOS_CG_PREAMBLE}var s={{x:{},y:{}}}; $.CGEventPost($.kCGHIDEventTap,$.CGEventCreateMouseEvent(null,$.kCGEventLeftMouseDown,s,$.kCGMouseButtonLeft)); [{}].forEach(function(p){{$.CGEventPost($.kCGHIDEventTap,$.CGEventCreateMouseEvent(null,$.kCGEventLeftMouseDragged,p,$.kCGMouseButtonLeft)); delay(0.005);}}); $.CGEventPost($.kCGHIDEventTap,$.CGEventCreateMouseEvent(null,$.kCGEventLeftMouseUp,{{x:{},y:{}}},$.kCGMouseButtonLeft));",
            from[0],
            from[1],
            pts.join(","),
            to[0],
            to[1]
        )
    }

    pub fn macos_key_combo_script(modifiers: &[u32], keysym: u32) -> Result<String, String> {
        let code = macos_keycode(keysym)?;
        let mut flags = macos_modifier_flags(modifiers)?;
        if keysym_requires_shift(keysym) {
            flags |= 0x0002_0000;
        }
        // While a modifier is down, its own flag is set, or the application does not see it (#4430).
        let down = flags | macos_modifier_flag(keysym).unwrap_or(0);
        Ok(format!(
            "{MACOS_CG_PREAMBLE}var d=$.CGEventCreateKeyboardEvent(null,{code},true); $.CGEventSetFlags(d,{down}); $.CGEventPost($.kCGHIDEventTap,d); var u=$.CGEventCreateKeyboardEvent(null,{code},false); $.CGEventSetFlags(u,{flags}); $.CGEventPost($.kCGHIDEventTap,u);"
        ))
    }

    pub fn macos_type_text_script(text: &str) -> Result<String, String> {
        let mut cmds = vec![MACOS_CG_PREAMBLE.to_owned()];
        for ch in text.chars() {
            let (sym, shifted) = crate::input_actions::ascii_to_keysym(ch)?;
            let code = macos_keycode(sym)?;
            let flags = if shifted { 0x0002_0000_u64 } else { 0 };
            cmds.push(format!(
                "var d=$.CGEventCreateKeyboardEvent(null,{code},true); $.CGEventSetFlags(d,{flags}); $.CGEventPost($.kCGHIDEventTap,d); var u=$.CGEventCreateKeyboardEvent(null,{code},false); $.CGEventSetFlags(u,{flags}); $.CGEventPost($.kCGHIDEventTap,u); delay(0.005);"
            ));
        }
        Ok(cmds.join(" "))
    }

    fn macos_modifier_flags(modifiers: &[u32]) -> Result<u64, String> {
        modifiers
            .iter()
            .try_fold(0u64, |flags, &sym| Ok(flags | macos_modifier_flag(sym)?))
    }

    fn macos_modifier_flag(sym: u32) -> Result<u64, String> {
        match sym {
            KEYSYM_SHIFT_L => Ok(0x0002_0000),
            KEYSYM_CONTROL_L => Ok(0x0004_0000),
            KEYSYM_ALT_L => Ok(0x0008_0000),
            KEYSYM_SUPER_L => Ok(0x0010_0000),
            other => Err(format!(
                "macOS modifier flag not mapped for keysym {other:#x}: expected Shift_L, Control_L, Alt_L, or Super_L"
            )),
        }
    }

    const MACOS_KEYCODES: &[(u32, u16)] = &[
        (KEYSYM_RETURN, 36),
        (KEYSYM_TAB, 48),
        (0x20, 49),
        (KEYSYM_BACKSPACE, 51),
        (KEYSYM_ESCAPE, 53),
        (KEYSYM_DELETE, 117),
        (KEYSYM_SUPER_L, 55),
        (KEYSYM_SHIFT_L, 56),
        (KEYSYM_ALT_L, 58),
        (KEYSYM_CONTROL_L, 59),
        (0xFF50, 115), // Home
        (0xFF51, 123), // Left
        (0xFF52, 126), // Up
        (0xFF53, 124), // Right
        (0xFF54, 125), // Down
        (0xFF55, 116), // PageUp
        (0xFF56, 121), // PageDown
        (0xFF57, 119), // End
        (0xFFBE, 122), // F1
        (0xFFBF, 120), // F2
        (0xFFC0, 99),  // F3
        (0xFFC1, 118), // F4
        (0xFFC2, 96),  // F5
        (0xFFC3, 97),  // F6
        (0xFFC4, 98),  // F7
        (0xFFC5, 100), // F8
        (0xFFC6, 101), // F9
        (0xFFC7, 109), // F10
        (0xFFC8, 103), // F11
        (0xFFC9, 111), // F12
        (b'/' as u32, 44),
        (b'?' as u32, 44),
        (b';' as u32, 41),
        (b':' as u32, 41),
        (b'=' as u32, 24),
        (b'+' as u32, 24),
        (b'\'' as u32, 39),
        (b'"' as u32, 39),
        (b'[' as u32, 33),
        (b'{' as u32, 33),
        (b'\\' as u32, 42),
        (b'|' as u32, 42),
        (b']' as u32, 30),
        (b'}' as u32, 30),
        (b'`' as u32, 50),
        (b'~' as u32, 50),
        (b'_' as u32, 27),
        (b'<' as u32, 43),
        (b'>' as u32, 47),
        (b'!' as u32, 18),
        (b'@' as u32, 19),
        (b'#' as u32, 20),
        (b'$' as u32, 21),
        (b'%' as u32, 23),
        (b'^' as u32, 22),
        (b'&' as u32, 26),
        (b'*' as u32, 28),
        (b'(' as u32, 25),
        (b')' as u32, 29),
        (b'a' as u32, 0),
        (b's' as u32, 1),
        (b'd' as u32, 2),
        (b'f' as u32, 3),
        (b'h' as u32, 4),
        (b'g' as u32, 5),
        (b'z' as u32, 6),
        (b'x' as u32, 7),
        (b'c' as u32, 8),
        (b'v' as u32, 9),
        (b'b' as u32, 11),
        (b'q' as u32, 12),
        (b'w' as u32, 13),
        (b'e' as u32, 14),
        (b'r' as u32, 15),
        (b'y' as u32, 16),
        (b't' as u32, 17),
        (b'1' as u32, 18),
        (b'2' as u32, 19),
        (b'3' as u32, 20),
        (b'4' as u32, 21),
        (b'6' as u32, 22),
        (b'5' as u32, 23),
        (b'9' as u32, 25),
        (b'7' as u32, 26),
        (b'-' as u32, 27),
        (b'8' as u32, 28),
        (b'0' as u32, 29),
        (b'o' as u32, 31),
        (b'u' as u32, 32),
        (b'i' as u32, 34),
        (b'p' as u32, 35),
        (b'l' as u32, 37),
        (b'j' as u32, 38),
        (b'k' as u32, 40),
        (b',' as u32, 43),
        (b'n' as u32, 45),
        (b'm' as u32, 46),
        (b'.' as u32, 47),
    ];

    pub fn macos_keycode(keysym: u32) -> Result<u16, String> {
        let normalized = if (0x41..=0x5A).contains(&keysym) {
            keysym + 0x20
        } else {
            keysym
        };
        MACOS_KEYCODES
            .iter()
            .find(|&&(k, _)| k == normalized)
            .map(|&(_, code)| code)
            .ok_or_else(|| format!("macOS CGKeyCode not mapped for keysym {keysym:#x}"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        macos_scripts::{macos_key_combo_script, macos_type_text_script},
        win32_scripts::win32_type_text_script,
    };

    #[test]
    fn batched_type_text_scripts_encode_shifted_and_unshifted_characters() {
        let win = win32_type_text_script("A1").expect("Win32 type_text script");
        assert!(win.contains("keybd_event(16,0,0"));
        assert!(win.contains("keybd_event(65,0,0"));
        assert!(win.contains("keybd_event(49,0,0"));
        let mac = macos_type_text_script("A1").expect("macOS type_text script");
        assert!(mac.contains("CGEventCreateKeyboardEvent(null,0,true)"));
        assert!(mac.contains("CGEventCreateKeyboardEvent(null,18,true)"));
        assert!(mac.contains("delay(0.005);"));
    }

    #[test]
    fn macos_command_w_maps_super_to_the_command_flag() {
        let script = macos_key_combo_script(&[crate::KEYSYM_SUPER_L], u32::from(b'w'))
            .expect("macOS Cmd+W script");
        assert!(script.contains("CGEventCreateKeyboardEvent(null,13,true)"));
        assert!(script.contains(&format!("CGEventSetFlags(d,{})", 0x0010_0000_u64)));
    }

    #[test]
    fn macos_tap_of_a_modifier_sets_its_flag_only_while_it_is_down() {
        let script = macos_key_combo_script(&[], crate::input_actions::KEYSYM_ALT_L)
            .expect("macOS Option tap script");
        assert!(script.contains("CGEventCreateKeyboardEvent(null,58,true)"));
        assert!(script.contains("CGEventSetFlags(d,524288)"), "{script}");
        assert!(script.contains("CGEventSetFlags(u,0)"), "{script}");
    }

    #[test]
    fn macos_key_combo_ors_modifier_flags_and_names_unmapped_keysym() {
        use super::macos_scripts::macos_key_combo_script;
        use crate::input_actions::{KEYSYM_ALT_L, KEYSYM_CONTROL_L, KEYSYM_SHIFT_L};
        let mods = [KEYSYM_CONTROL_L, KEYSYM_SHIFT_L, KEYSYM_ALT_L];
        let script = macos_key_combo_script(&mods, u32::from(b'z')).expect("mapped modifiers");
        assert!(script.contains("CGEventSetFlags(d,917504)"), "{script}");
        let err = macos_key_combo_script(&[0xFFEC], u32::from(b'z')).expect_err("Super_R unmapped");
        assert!(
            err.contains("0xffec") && err.contains("expected Shift_L"),
            "{err}"
        );
    }
}
