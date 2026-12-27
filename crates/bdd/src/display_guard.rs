// SPDX-License-Identifier: GPL-2.0-only
//! Refuses to open windows and to send input on the desktop of the user (#4406).

/// The option of a developer who gives the desktop to the tests.
pub(crate) const USE_DESKTOP: &str = "OBK_BDD_USE_DESKTOP";
/// `tools/with-xvfb.sh` sets this variable for each private display.
const PRIVATE_DISPLAY: &str = "OBK_XVFB_SLOTS";

/// Check once in each test process that the display is private, and that it can manage windows.
pub(crate) fn require_usable_display() -> Result<(), String> {
    static CHECKED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
    CHECKED
        .get_or_init(|| {
            let lookup = |name: &str| std::env::var(name).ok();
            refuse_user_desktop(lookup)?;
            #[cfg(target_os = "linux")]
            linux::require_input_and_window_manager(lookup)?;
            Ok(())
        })
        .clone()
}

/// A CI machine has no user at its desktop; Windows and macOS have no private display there.
pub(crate) fn refuse_user_desktop(lookup: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    let has = |name: &str| lookup(name).is_some_and(|value| !value.is_empty());
    if has(PRIVATE_DISPLAY) || has("CI") || lookup(USE_DESKTOP).as_deref() == Some("1") {
        return Ok(());
    }
    let display = lookup("WAYLAND_DISPLAY").or_else(|| lookup("DISPLAY"));
    Err(format!(
        "display {display:?} is the desktop of the user: expected a private display. Run the test \
         with `cargo xtask bdd run --test <name>`, or set {USE_DESKTOP}=1 to give the desktop to \
         the test"
    ))
}

/// Validate the EWMH `_NET_SUPPORTING_WM_CHECK` self-referential window check.
///
/// A root property pointing to a window that no longer points back to itself indicates a
/// crashed or stopped window manager.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn verify_wm_check_window(
    root: u32,
    read_property: impl Fn(u32) -> Option<u32>,
) -> Option<u32> {
    read_property(root).filter(|window| read_property(*window) == Some(*window))
}

/// Fail fast when X11 has no active window manager, unless a nested Wayland session owns windows.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn check_x11_window_manager(
    lookup: impl Fn(&str) -> Option<String>,
    probe_wm: impl FnOnce() -> Result<Option<u32>, String>,
) -> Result<(), String> {
    // The nested Labwc session manages the windows; its outer X11 display has one window.
    if lookup("OBK_BDD_LABWC_NESTED_X11").is_some() {
        return Ok(());
    }
    probe_wm()?.map(|_| ()).ok_or_else(|| {
        format!(
            "display {:?} has no window manager: expected one that sets \
             _NET_SUPPORTING_WM_CHECK, such as Openbox (tools/with-xvfb.sh --window-manager)",
            lookup("DISPLAY")
        )
    })
}

#[cfg(target_os = "linux")]
mod linux {
    use crate::input::x11_connect;
    use x11rb::{
        connection::Connection as _,
        protocol::xproto::{AtomEnum, ConnectionExt as _},
    };

    pub(super) fn require_input_and_window_manager(
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<(), String> {
        if crate::input_wayland::use_wayland_backend() {
            return crate::input_wayland::require_daemon();
        }
        super::check_x11_window_manager(lookup, window_manager)
    }

    /// The check window of the running window manager; a window that is gone is a stopped manager.
    fn window_manager() -> Result<Option<u32>, String> {
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        let atom = crate::input::intern_atom(&conn, b"_NET_SUPPORTING_WM_CHECK")?;
        Ok(super::verify_wm_check_window(root, |window| {
            let reply = conn
                .get_property(false, window, atom, AtomEnum::WINDOW, 0, 1)
                .ok()?
                .reply()
                .ok()?;
            reply.value32()?.next()
        }))
    }
}
