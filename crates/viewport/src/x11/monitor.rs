// SPDX-License-Identifier: GPL-2.0-only
//! The display that has the window (#4405).
use super::NativeWindow;
use crate::display_identity::{display_below, display_identity};
use martensite_tkservice::aspect::AspectWindow;
use x11rb::protocol::{randr::ConnectionExt as _, xproto::ConnectionExt as _};

impl NativeWindow {
    /// `None` when the server does not tell its monitors, or when no monitor shows the window.
    pub(crate) fn display_name(&self) -> Option<String> {
        let bounds = self.window_screen_bounds().ok()?;
        let (connection, _) = self.frame_connection().ok()?;
        let window = self.window.native_handle() as u32;
        let asked = connection.randr_get_monitors(window, true).ok()?;
        let monitors = asked.reply().ok()?.monitors;
        let places = monitors.iter().map(|it| {
            let [x, y] = [it.x, it.y].map(i32::from);
            [x, y, i32::from(it.width), i32::from(it.height)]
        });
        let monitor = &monitors[display_below(places, bounds)?];
        let name = connection.get_atom_name(monitor.name).ok()?.reply().ok()?;
        let size = [monitor.width_in_millimeters, monitor.height_in_millimeters];
        let output = String::from_utf8_lossy(&name.name);
        Some(display_identity(&output, size.map(i64::from)))
    }
}
