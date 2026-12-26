// SPDX-License-Identifier: GPL-2.0-only
//! The state that the window system keeps for the main window, as a taskbar and a user see it.

use crate::world::BddWorld;

impl BddWorld {
    /// The width and the height of the screen, in points.
    ///
    /// # Example
    /// ```no_run
    /// let [width, height] = oblikovati_bdd::BddWorld::new().screen_size().unwrap();
    /// assert!(width > 0 && height > 0);
    /// ```
    pub fn screen_size(&self) -> Result<[i16; 2], String> {
        platform::screen_size()
    }

    /// True while the main window is only an entry of the taskbar.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_bdd::BddWorld::new().window_is_minimized().is_err());
    /// ```
    pub fn window_is_minimized(&self) -> Result<bool, String> {
        platform::is_minimized(self.main_window()?)
    }

    /// Ask the window manager for the main window, as a click on its taskbar entry does.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_bdd::BddWorld::new().activate_from_taskbar().is_err());
    /// ```
    pub fn activate_from_taskbar(&self) -> Result<(), String> {
        platform::activate(self.main_window()?)
    }

    /// Ask the window manager for one window of the application, as a click on its taskbar entry does.
    ///
    /// # Example
    /// `world.activate_window(&drawing_window)?;`
    pub(crate) fn activate_window(
        &self,
        window: &crate::input::OsWindowInfo,
    ) -> Result<(), String> {
        platform::activate(window.window_id)
    }

    /// Two equal numbers are the same picture of the pointer. The number changes with the shape.
    ///
    /// # Example
    /// ```no_run
    /// let world = oblikovati_bdd::BddWorld::new();
    /// assert_eq!(world.pointer_shape(), world.pointer_shape());
    /// ```
    pub fn pointer_shape(&self) -> Result<u32, String> {
        platform::pointer_shape()
    }

    fn main_window(&self) -> Result<u32, String> {
        let window = self.shell.os_window.as_ref();
        let window = window.ok_or("main window: expected an open window, got none")?;
        Ok(window.window_id)
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use crate::input::{intern_atom, x11_connect};
    use x11rb::{
        connection::Connection,
        protocol::{
            xfixes::ConnectionExt as _,
            xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask},
        },
    };

    /// The value of `WM_STATE` for a window that is only an icon (ICCCM 4.1.3.1).
    const ICONIC: u32 = 3;
    /// The request comes from a taskbar, not from the application (EWMH `_NET_ACTIVE_WINDOW`).
    const FROM_TASKBAR: u32 = 2;

    fn failed(what: &str, cause: &dyn std::fmt::Display) -> String {
        format!("X11 {what}: {cause}")
    }

    pub(super) fn screen_size() -> Result<[i16; 2], String> {
        let (conn, screen) = x11_connect()?;
        let screen = &conn.setup().roots[screen];
        Ok([screen.width_in_pixels, screen.height_in_pixels].map(|side| side as i16))
    }

    pub(super) fn is_minimized(window: u32) -> Result<bool, String> {
        let (conn, _) = x11_connect()?;
        let state = intern_atom(&conn, b"WM_STATE")?;
        let reply = conn
            .get_property(false, window, state, AtomEnum::ANY, 0, 2)
            .map_err(|cause| failed("WM_STATE", &cause))?
            .reply()
            .map_err(|cause| failed("WM_STATE", &cause))?;
        let value = reply.value32().and_then(|mut values| values.next());
        Ok(value == Some(ICONIC))
    }

    pub(super) fn activate(window: u32) -> Result<(), String> {
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        let kind = intern_atom(&conn, b"_NET_ACTIVE_WINDOW")?;
        let message = ClientMessageEvent::new(32, window, kind, [FROM_TASKBAR, 0, 0, 0, 0]);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        conn.send_event(false, root, mask, message)
            .map_err(|cause| failed("_NET_ACTIVE_WINDOW", &cause))?
            .check()
            .map_err(|cause| failed("_NET_ACTIVE_WINDOW", &cause))
    }

    pub(super) fn pointer_shape() -> Result<u32, String> {
        let (conn, _) = x11_connect()?;
        conn.xfixes_query_version(5, 0)
            .map_err(|cause| failed("XFixes", &cause))?
            .reply()
            .map_err(|cause| failed("XFixes", &cause))?;
        let image = conn
            .xfixes_get_cursor_image()
            .map_err(|cause| failed("pointer", &cause))?;
        let image = image.reply().map_err(|cause| failed("pointer", &cause))?;
        Ok(image.cursor_serial)
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    const EXPECTED: &str = "state of the main window: expected an X11 session";

    pub(super) fn screen_size() -> Result<[i16; 2], String> {
        Err(EXPECTED.into())
    }

    pub(super) fn is_minimized(_window: u32) -> Result<bool, String> {
        Err(EXPECTED.into())
    }

    pub(super) fn activate(_window: u32) -> Result<(), String> {
        Err(EXPECTED.into())
    }

    pub(super) fn pointer_shape() -> Result<u32, String> {
        Err(EXPECTED.into())
    }
}
