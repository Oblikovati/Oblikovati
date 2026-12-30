// SPDX-License-Identifier: GPL-2.0-only
//! Change the size of the main window through the window system.

use crate::{driver::AppProcess, input::OsWindowInfo, world::BddWorld};

impl BddWorld {
    /// Ask the window manager for a new size of the main window, in points of the screen.
    /// The process then does not go back to the pool, because the next scenario expects a window
    /// with the first size.
    ///
    /// # Example
    /// ```
    /// let refused = oblikovati_bdd_core::BddWorld::new().resize_window([800, 600]);
    /// assert!(refused.unwrap_err().contains("expected an open window"));
    /// ```
    pub fn resize_window(&mut self, size: [u32; 2]) -> Result<(), String> {
        let window = self.shell.os_window.as_ref();
        let window = window
            .ok_or_else(|| format!("size {size:?}: expected an open window, got none"))?
            .window_id;
        self.shell.isolated_profile = true;
        configure_size(window, size)
    }

    /// The left, top, width, and height of the main window as the window system knows them. The
    /// accessible window gives its right edge in place of its width.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_bdd_core::BddWorld::new().window_bounds().is_err());
    /// ```
    pub fn window_bounds(&self) -> Result<[i16; 4], String> {
        Ok(main_window(self.app()?)?.bounds)
    }
}

#[cfg(target_os = "linux")]
fn main_window(app: &AppProcess) -> Result<OsWindowInfo, String> {
    let pid = app.pid();
    let found = crate::input::NativeOsInput::find_window_by_pid(pid)?;
    found.ok_or_else(|| format!("process {pid}: expected its main window"))
}

#[cfg(not(target_os = "linux"))]
fn main_window(app: &AppProcess) -> Result<OsWindowInfo, String> {
    crate::world_widgets::probe_non_linux_window(app, 1)
}

#[cfg(target_os = "linux")]
fn configure_size(window: u32, [width, height]: [u32; 2]) -> Result<(), String> {
    use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _};
    if crate::nested_weston::is_active() {
        return Err("size of the window: expected an X11 session, got a nested Weston".into());
    }
    let (conn, _) = crate::input::x11_connect()?;
    let size = ConfigureWindowAux::new().width(width).height(height);
    let refused = |cause: &dyn std::fmt::Display| {
        format!("window {window}: size {width} x {height} refused: {cause}")
    };
    conn.configure_window(window, &size)
        .map_err(|e| refused(&e))?
        .check()
        .map_err(|e| refused(&e))
}

#[cfg(not(target_os = "linux"))]
fn configure_size(window: u32, size: [u32; 2]) -> Result<(), String> {
    Err(format!(
        "window {window}: size {size:?}: expected an X11 session"
    ))
}
