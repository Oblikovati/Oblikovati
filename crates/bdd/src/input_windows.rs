// SPDX-License-Identifier: GPL-2.0-only
//! All windows of one application process: a drawing can have a window of its own (#4421).

use crate::input::{
    OsWindowInfo, X11Atoms, query_child_windows, read_window_bounds, read_window_title, x11_connect,
};
use x11rb::{
    connection::Connection,
    protocol::{
        res::{ClientIdMask, ClientIdSpec, ConnectionExt as _},
        xproto::{ConnectionExt as _, ImageFormat, InputFocus},
    },
    rust_connection::RustConnection,
};

/// Each window that has a title and that the process `pid` made.
///
/// The application gives no process number to its windows, and each window has its own connection,
/// thus only the X server knows which windows belong together.
///
/// # Example
/// `let windows = windows_of_process(app.pid())?;`
pub(crate) fn windows_of_process(pid: u32) -> Result<Vec<OsWindowInfo>, String> {
    let (conn, screen) = x11_connect()?;
    let atoms = X11Atoms::intern(&conn)?;
    let mut waiting = vec![conn.setup().roots[screen].root];
    let mut found = Vec::new();
    while let Some(window) = waiting.pop() {
        waiting.extend(query_child_windows(&conn, window)?);
        if process_of_window(&conn, window)? == Some(pid) {
            found.extend(describe_window(&conn, window, &atoms)?);
        }
    }
    Ok(found)
}

fn process_of_window(conn: &RustConnection, window: u32) -> Result<Option<u32>, String> {
    let asked = ClientIdSpec {
        client: window,
        mask: ClientIdMask::LOCAL_CLIENT_PID,
    };
    let reply = conn
        .res_query_client_ids(&[asked])
        .map_err(|e| format!("X11 process of window {window}: {e}"))?
        .reply()
        .map_err(|e| format!("X11 process of window {window} reply: {e}"))?;
    Ok(reply.ids.first().and_then(|id| id.value.first().copied()))
}

fn describe_window(
    conn: &RustConnection,
    window_id: u32,
    atoms: &X11Atoms,
) -> Result<Option<OsWindowInfo>, String> {
    let Some(title) = read_window_title(conn, window_id, atoms)? else {
        return Ok(None);
    };
    let bounds = read_window_bounds(conn, window_id)?;
    Ok(Some(OsWindowInfo {
        window_id,
        title,
        bounds,
    }))
}

/// The red, green, and blue of each pixel that the display shows in `window`.
///
/// # Example
/// `let white = window_pixels(&window)?.iter().filter(|it| **it == [255; 3]).count();`
pub(crate) fn window_pixels(window: &OsWindowInfo) -> Result<Vec<[u8; 3]>, String> {
    let (conn, _) = x11_connect()?;
    let [_, _, width, height] = window.bounds.map(|value| value.unsigned_abs());
    let picture = conn
        .get_image(
            ImageFormat::Z_PIXMAP,
            window.window_id,
            0,
            0,
            width,
            height,
            !0,
        )
        .map_err(|e| format!("X11 get_image: {e}"))?
        .reply()
        .map_err(|e| format!("X11 get_image of {window:?}: {e}"))?;
    let (pixels, _) = picture.data.as_chunks::<4>();
    let colors = pixels
        .iter()
        .map(|[blue, green, red, _]| [*red, *green, *blue]);
    Ok(colors.collect())
}

/// The windows below the point `[x, y]` of the screen, from the root window to the one on top.
///
/// # Example
/// `let on_top = windows_at(tab_center)?.contains(&main.window_id);`
pub(crate) fn windows_at([x, y]: [i16; 2]) -> Result<Vec<u32>, String> {
    let (conn, screen) = x11_connect()?;
    let root = conn.setup().roots[screen].root;
    let mut path = vec![root];
    loop {
        let parent = path[path.len() - 1];
        let reply = conn.translate_coordinates(root, parent, x, y);
        let reply = reply.map_err(|e| format!("X11 window at {x},{y}: {e}"))?;
        let below = reply.reply();
        let below = below.map_err(|e| format!("X11 window at {x},{y} reply: {e}"))?;
        if below.child == 0 {
            return Ok(path);
        }
        path.push(below.child);
    }
}

/// Give the keys to `main`, but not when another window of the same application has them: a click in
/// a drawing window gives it the keys, as for a person.
pub(crate) fn focus_application(conn: &RustConnection, main: u32) -> Result<(), String> {
    let reply = conn.get_input_focus();
    let reply = reply.map_err(|e| format!("X11 get_input_focus: {e}"))?;
    let focused = reply.reply();
    let focused = focused.map_err(|e| format!("X11 get_input_focus reply: {e}"))?;
    // The numbers 0 and 1 are no window: nothing has the keys, or the root window has them.
    let has_window = focused.focus > 1;
    if has_window && process_of_window(conn, focused.focus)? == process_of_window(conn, main)? {
        return Ok(());
    }
    let request = conn.set_input_focus(InputFocus::PARENT, main, 0_u32);
    request.map_err(|e| format!("X11 set_input_focus {main}: {e}"))?;
    Ok(())
}
