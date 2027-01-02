// SPDX-License-Identifier: GPL-2.0-only
//! ICCCM and EWMH requests for an application-owned window frame.
use super::{
    AspectDisplayConnection, Cell, Handle, NativeWindow, NativeX11, OnceCell, Rc, RefCell,
    TitlePublication, VecDeque, XwWindow, dpi, keyboard, xlib,
};
use crate::ViewportWindowAction;
use martensite_tkservice::aspect::AspectWindow;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, PropMode,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

fn atom(connection: &RustConnection, name: &[u8]) -> Result<Atom, String> {
    connection
        .intern_atom(false, name)
        .map_err(|error| error.to_string())?
        .reply()
        .map(|reply| reply.atom)
        .map_err(|error| error.to_string())
}
fn request(
    connection: &RustConnection,
    root: u32,
    window: u32,
    kind: Atom,
    values: [u32; 5],
) -> Result<(), String> {
    let event = ClientMessageEvent::new(32, window, kind, values);
    connection
        .send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            event,
        )
        .map_err(|error| error.to_string())?
        .check()
        .map_err(|error| error.to_string())?;
    connection.flush().map_err(|error| error.to_string())
}
impl NativeWindow {
    /// The connection for requests to the window manager. Each frame asks for the place of the
    /// window, thus the window keeps one connection (#4429).
    pub(super) fn frame_connection(&self) -> Result<&(RustConnection, usize), String> {
        if let Some(known) = self.frame_link.get() {
            return Ok(known);
        }
        let opened = self.open_frame_connection()?;
        Ok(self.frame_link.get_or_init(|| opened))
    }

    fn open_frame_connection(&self) -> Result<(RustConnection, usize), String> {
        let display_name = self.display.get_display_name();
        let display = std::str::from_utf8(display_name.as_bytes()).map_err(|cause| {
            format!(
                "window manager display {display_name:?}: expected a UTF-8 display name: {cause}"
            )
        })?;
        x11rb::connect(Some(display))
            .map_err(|cause| format!("window manager display {display:?}: {cause}"))
    }

    pub(super) fn set_application_frame(&self) -> Result<(), String> {
        let (connection, _) = self.frame_connection()?;
        let win = self.window.native_handle() as u32;
        let hints = atom(connection, b"_MOTIF_WM_HINTS")?;
        // Motif decorations=0 makes the application bar the sole caption.
        connection
            .change_property32(PropMode::REPLACE, win, hints, hints, &[2, 0, 0, 0, 0])
            .map_err(|e| e.to_string())?
            .check()
            .map_err(|e| e.to_string())?;
        let mut size = x11rb::properties::WmSizeHints::new();
        size.min_size = Some(crate::LEAST_WINDOW_SIZE.map(|points| points as i32).into());
        size.set_normal_hints(connection, win)
            .map_err(|e| e.to_string())?
            .check()
            .map_err(|e| e.to_string())?;
        connection.flush().map_err(|e| e.to_string())
    }
    /// Send an EWMH or ICCCM window-manager request for minimize, maximize, or move.
    pub fn window_action(&self, action: ViewportWindowAction) -> Result<(), String> {
        let (connection, screen) = self.frame_connection()?;
        let root = connection.setup().roots[*screen].root;
        let window = self.window.native_handle() as u32;
        match action {
            ViewportWindowAction::Minimize => request(
                connection,
                root,
                window,
                atom(connection, b"WM_CHANGE_STATE")?,
                [3, 0, 0, 0, 0],
            ),
            ViewportWindowAction::ToggleMaximize => toggle_maximize(connection, root, window),
            ViewportWindowAction::Move => {
                self.release_frame_pointer();
                self.request_drag(connection, root, MOVE)
            }
        }
    }
    /// Query the root-relative `[left, top, right, bottom]` screen bounds of the X11 window.
    pub fn window_screen_bounds(&self) -> Result<[i32; 4], String> {
        let (connection, screen) = self.frame_connection()?;
        let window = self.window.native_handle() as u32;
        let root = connection.setup().roots[*screen].root;
        let [x, y] = query_window_origin(connection, window, root)?;
        let geometry = connection
            .get_geometry(window)
            .map_err(|error| error.to_string())?
            .reply()
            .map_err(|error| error.to_string())?;
        Ok([
            x,
            y,
            x + i32::from(geometry.width),
            y + i32::from(geometry.height),
        ])
    }
    /// Ask the window manager to activate this window via `_NET_ACTIVE_WINDOW`.
    pub fn request_accessible_focus(&self) -> Result<(), String> {
        let (connection, screen) = self.frame_connection()?;
        let root = connection.setup().roots[*screen].root;
        request(
            connection,
            root,
            self.window.native_handle() as u32,
            atom(connection, b"_NET_ACTIVE_WINDOW")?,
            [2, 0, 0, 0, 0],
        )
    }
    /// Return the cached maximized state of the X11 window.
    pub fn window_maximized(&self) -> Result<bool, String> {
        Ok(self.maximized.get())
    }
    pub(super) fn refresh_maximized(&self) -> Result<(), String> {
        let (connection, _) = self.frame_connection()?;
        let state = atom(connection, b"_NET_WM_STATE")?;
        let horizontal = atom(connection, b"_NET_WM_STATE_MAXIMIZED_HORZ")?;
        let vertical = atom(connection, b"_NET_WM_STATE_MAXIMIZED_VERT")?;
        let win = self.window.native_handle() as u32;
        let reply = connection
            .get_property(false, win, state, AtomEnum::ATOM, 0, 64)
            .map_err(|e| e.to_string())?
            .reply()
            .map_err(|e| e.to_string())?;
        let values: Vec<u32> = reply.value32().map_or_else(Vec::new, Iterator::collect);
        self.maximized
            .set(values.contains(&horizontal) && values.contains(&vertical));
        Ok(())
    }
}

fn toggle_maximize(connection: &RustConnection, root: u32, window: u32) -> Result<(), String> {
    let data = [
        2,
        atom(connection, b"_NET_WM_STATE_MAXIMIZED_HORZ")?,
        atom(connection, b"_NET_WM_STATE_MAXIMIZED_VERT")?,
        1,
        0,
    ];
    request(
        connection,
        root,
        window,
        atom(connection, b"_NET_WM_STATE")?,
        data,
    )
}

// EWMH specifies eight edge directions clockwise from the top-left corner.
const RESIZE_BORDER: i32 = 6;
/// `_NET_WM_MOVERESIZE_MOVE`: the drag moves the window and does not change its size.
const MOVE: u32 = 8;
fn query_window_origin(
    connection: &RustConnection,
    window: u32,
    root: u32,
) -> Result<[i32; 2], String> {
    let position = connection
        .translate_coordinates(window, root, 0, 0)
        .map_err(|error| error.to_string())?
        .reply()
        .map_err(|error| error.to_string())?;
    Ok([i32::from(position.dst_x), i32::from(position.dst_y)])
}

fn resize_edge([x, y]: [i32; 2], [width, height]: [i32; 2]) -> Option<(u32, u32)> {
    if x < 0 || y < 0 || x >= width || y >= height {
        return None;
    }
    let (l, r) = (x < RESIZE_BORDER, x >= width - RESIZE_BORDER);
    let (t, b) = (y < RESIZE_BORDER, y >= height - RESIZE_BORDER);
    match (l, r, t, b) {
        (true, _, true, _) => Some((0, 134)),
        (_, true, true, _) => Some((2, 136)),
        (_, true, _, true) => Some((4, 14)),
        (true, _, _, true) => Some((6, 12)),
        (_, _, true, _) => Some((1, 138)),
        (_, true, _, _) => Some((3, 96)),
        (_, _, _, true) => Some((5, 16)),
        (true, _, _, _) => Some((7, 70)),
        _ => None,
    }
}
type X11BaseParts = (
    Rc<NativeX11>,
    Handle<AspectDisplayConnection>,
    Handle<XwWindow>,
    [i32; 2],
);
type X11StateParts = (xlib::Atom, dpi::DisplayScale, keyboard::NativeKeyboard);

fn open_x11_state(
    x11: &Rc<NativeX11>,
    display: &Handle<AspectDisplayConnection>,
    window: &Handle<XwWindow>,
) -> Result<X11StateParts, String> {
    let raw_display = display.get_display_aspect() as *mut xlib::Display;
    // SAFETY: `display` keeps the connection open, and the name is a static, terminated text.
    let state_atom = unsafe { (x11.api.XInternAtom)(raw_display, c"_NET_WM_STATE".as_ptr(), 0) };
    let display_scale = dpi::DisplayScale::watch(&x11.api, display);
    let keyboard =
        keyboard::NativeKeyboard::open(x11.clone(), display.clone(), window.native_handle())?;
    Ok((state_atom, display_scale, keyboard))
}

impl NativeWindow {
    pub(super) fn assemble_window(base: X11BaseParts) -> Result<Self, String> {
        let state = open_x11_state(&base.0, &base.1, &base.2)?;
        Ok(Self::from_parts(base, state))
    }

    fn from_parts(base: X11BaseParts, state: X11StateParts) -> Self {
        Self {
            keyboard: state.2,
            copied_input: RefCell::new(VecDeque::new()),
            capture: RefCell::new(None),
            frame_link: OnceCell::new(),
            maximized: Cell::new(false),
            frame_cursor: Cell::new(0),
            frame_press: Cell::new([0; 2]),
            frame_extent: Cell::new(base.3),
            press_clock: Default::default(),
            state_atom: state.0,
            display_scale: state.1,
            published_title: TitlePublication::default(),
            window: base.2,
            display: base.1,
            x11: base.0,
        }
    }

    pub(super) fn handle_frame_pointer(&self, event: x11_dl::xlib::XEvent) -> Result<bool, String> {
        let Some((position, button)) = self.frame_pointer_event(event) else {
            return Ok(false);
        };
        let edge = (!self.maximized.get())
            .then(|| resize_edge(position, self.frame_extent.get()))
            .flatten();
        self.set_frame_cursor(edge.map_or(0, |(_, cursor)| cursor));
        if button != Some(1) {
            return Ok(false);
        }
        let Some((direction, _)) = edge else {
            return Ok(false);
        };
        self.begin_resize(direction)?;
        Ok(true)
    }
    fn frame_pointer_event(&self, event: x11_dl::xlib::XEvent) -> Option<([i32; 2], Option<u32>)> {
        use x11_dl::xlib;
        match event.get_type() {
            xlib::MotionNotify => {
                // SAFETY: the type of the event is `MotionNotify`, thus Xlib filled `motion`.
                let motion = unsafe { event.motion };
                Some(([motion.x, motion.y], None))
            }
            xlib::ButtonPress => {
                // SAFETY: the type of the event is `ButtonPress`, thus Xlib filled `button`.
                let press = unsafe { event.button };
                self.frame_press.set([press.x_root, press.y_root]);
                Some(([press.x, press.y], Some(press.button)))
            }
            _ => None,
        }
    }
    fn set_frame_cursor(&self, shape: u32) {
        if self.frame_cursor.replace(shape) == shape {
            return;
        }
        // SAFETY: `self` owns the connection and the window. The server keeps a cursor that is in
        // use after `XFreeCursor`.
        unsafe {
            if shape == 0 {
                (self.x11.api.XUndefineCursor)(self.pointer(), self.window.native_handle());
            } else {
                let cursor = (self.x11.api.XCreateFontCursor)(self.pointer(), shape);
                (self.x11.api.XDefineCursor)(self.pointer(), self.window.native_handle(), cursor);
                (self.x11.api.XFreeCursor)(self.pointer(), cursor);
            }
            (self.x11.api.XFlush)(self.pointer());
        }
    }
    fn release_frame_pointer(&self) {
        // The window manager cannot take over an implicit grab held by the application.
        // SAFETY: `self` owns the connection during both calls.
        unsafe {
            (self.x11.api.XUngrabPointer)(self.pointer(), x11_dl::xlib::CurrentTime);
            (self.x11.api.XSync)(self.pointer(), 0);
        }
    }
    fn begin_resize(&self, direction: u32) -> Result<(), String> {
        self.release_frame_pointer();
        let (connection, screen) = self.frame_connection()?;
        let root = connection.setup().roots[*screen].root;
        self.request_drag(connection, root, direction)
    }
    /// The window manager measures the drag from the place of the button press (EWMH). With the
    /// place of the pointer at this moment, the window stays behind by the movement before it.
    fn request_drag(
        &self,
        connection: &RustConnection,
        root: u32,
        direction: u32,
    ) -> Result<(), String> {
        let [x, y] = self.frame_press.get();
        request(
            connection,
            root,
            self.window.native_handle() as u32,
            atom(connection, b"_NET_WM_MOVERESIZE")?,
            [x as u32, y as u32, direction, 1, 1],
        )
    }
}
#[cfg(test)]
mod tests {
    use super::resize_edge;
    #[test]
    fn edges_and_corners_have_distinct_ewmh_directions() {
        for (point, direction) in [
            ([0, 0], 0),
            ([40, 0], 1),
            ([99, 0], 2),
            ([99, 40], 3),
            ([99, 79], 4),
            ([40, 79], 5),
            ([0, 79], 6),
            ([0, 40], 7),
        ] {
            assert_eq!(
                resize_edge(point, [100, 80]).map(|edge| edge.0),
                Some(direction)
            );
        }
        assert_eq!(resize_edge([50, 40], [100, 80]), None);
        assert_eq!(resize_edge([-1, 40], [100, 80]), None);
    }
}
