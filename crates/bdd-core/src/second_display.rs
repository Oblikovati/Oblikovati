// SPDX-License-Identifier: GPL-2.0-only
//! A second monitor of the private screen, for the settings that belong to one display.

use crate::world::BddWorld;

impl BddWorld {
    /// Divide the screen into two monitors, move the main window to the right one, and run
    /// `action`. The screen has one monitor again after it, because the next scenario uses the same
    /// screen.
    ///
    /// # Example
    /// ```
    /// let mut world = oblikovati_bdd_core::BddWorld::new();
    /// let refused = world.with_window_on_second_display(|_| ());
    /// assert!(refused.unwrap_err().contains("expected an open window"));
    /// ```
    pub fn with_window_on_second_display(
        &mut self,
        action: impl FnOnce(&mut Self),
    ) -> Result<(), String> {
        let window = self.shell.os_window.as_ref();
        let window = window
            .ok_or("second display: expected an open window, got none")?
            .window_id;
        self.shell.isolated_profile = true;
        let _monitors = platform::TwoMonitors::divide(window)?;
        action(self);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::fmt::Display;
    use x11rb::{
        connection::Connection as _,
        protocol::{
            randr::{ConnectionExt as _, MonitorInfo},
            xproto::{ConfigureWindowAux, ConnectionExt as _},
        },
        rust_connection::RustConnection,
    };

    /// The two monitors exist until the end of this value, also after a failed step.
    pub(super) struct TwoMonitors {
        connection: RustConnection,
        root: u32,
        names: Vec<u32>,
    }

    impl TwoMonitors {
        pub(super) fn divide(window: u32) -> Result<Self, String> {
            if crate::nested_weston::is_active() {
                return Err("second display: expected an X11 session, got a nested Weston".into());
            }
            let (connection, screen) = crate::input::x11_connect()?;
            let root = &connection.setup().roots[screen];
            let (root, size) = (root.root, [root.width_in_pixels, root.height_in_pixels]);
            let mut monitors = Self {
                connection,
                root,
                names: Vec::new(),
            };
            monitors.add("left-display", [0, size[0] / 2, size[1]], 300)?;
            monitors.add("right-display", [size[0] / 2, size[0] / 2, size[1]], 400)?;
            monitors.move_window(window, i32::from(size[0] / 2))?;
            Ok(monitors)
        }

        /// `place` is the left edge, the width, and the height in pixels.
        fn add(&mut self, name: &str, place: [u16; 3], millimeters: u32) -> Result<(), String> {
            let atom = self.connection.intern_atom(false, name.as_bytes());
            let atom = atom.map_err(|e| refused(name, &e))?.reply();
            let atom = atom.map_err(|e| refused(name, &e))?.atom;
            let [x, width, height] = place;
            let monitor = MonitorInfo {
                name: atom,
                x: x as i16,
                width,
                height,
                width_in_millimeters: millimeters,
                height_in_millimeters: millimeters,
                ..MonitorInfo::default()
            };
            let set = self.connection.randr_set_monitor(self.root, monitor);
            let checked = set.map_err(|e| refused(name, &e))?.check();
            checked.map_err(|e| refused(name, &e))?;
            self.names.push(atom);
            Ok(())
        }

        fn move_window(&self, window: u32, x: i32) -> Result<(), String> {
            let place = ConfigureWindowAux::new().x(x).y(0);
            let moved = self.connection.configure_window(window, &place);
            let checked = moved.map_err(|e| refused("window", &e))?.check();
            checked.map_err(|e| refused("window", &e))
        }
    }

    impl Drop for TwoMonitors {
        fn drop(&mut self) {
            for name in &self.names {
                let _ = self.connection.randr_delete_monitor(self.root, *name);
            }
            let _ = self.connection.flush();
        }
    }

    fn refused(what: &str, cause: &dyn Display) -> String {
        format!("second display: {what} refused: {cause}")
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    pub(super) struct TwoMonitors;

    impl TwoMonitors {
        pub(super) fn divide(window: u32) -> Result<Self, String> {
            Err(format!(
                "window {window}: expected an X11 session for two displays"
            ))
        }
    }
}
