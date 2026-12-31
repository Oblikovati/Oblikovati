// SPDX-License-Identifier: GPL-2.0-only
//! Waits until the X server gave a click to the application (#4430).
//!
//! The window manager takes each press first, and the server holds all later events until the
//! manager lets them go. A second press in that time did not come to the application, and the
//! double-click became one click. The server tells that a button is down until it handled the
//! release, thus this state is the end of the wait.

use crate::wait::wait_for;
use std::time::Duration;
use x11rb::{protocol::xproto::ConnectionExt as _, rust_connection::RustConnection};

/// The window manager has this time to let a click go.
const RELEASE_TIME: Duration = Duration::from_secs(2);

/// Return after the server handled the release of `button`.
///
/// Example: `wait_for_release(&conn, root, 1)` between the two clicks of a double-click.
pub(crate) fn wait_for_release(conn: &RustConnection, root: u32, button: u8) -> Result<(), String> {
    let released = wait_for(RELEASE_TIME, || match held_buttons(conn, root) {
        Ok(mask) if is_down(mask, button) => None,
        read => Some(read.map(|_| ())),
    });
    released.unwrap_or_else(|| {
        Err(format!(
            "X11 button {button}: expected it released after {RELEASE_TIME:?}, but it is down"
        ))
    })
}

fn held_buttons(conn: &RustConnection, root: u32) -> Result<u16, String> {
    let asked = conn.query_pointer(root);
    let asked = asked.map_err(|cause| format!("X11 pointer: {cause}"))?;
    let state = asked.reply();
    let state = state.map_err(|cause| format!("X11 pointer reply: {cause}"))?;
    Ok(state.mask.into())
}

/// The protocol has one bit for each of the buttons 1 to 5, after the eight bits of the keys.
fn is_down(mask: u16, button: u8) -> bool {
    (1..=5).contains(&button) && mask & (0x80 << button) != 0
}

#[cfg(test)]
mod tests {
    use super::is_down;
    use x11rb::protocol::xproto::KeyButMask;

    #[test]
    fn the_state_tells_which_button_is_down() {
        let left = u16::from(KeyButMask::BUTTON1);
        let right_and_shift = u16::from(KeyButMask::BUTTON3 | KeyButMask::SHIFT);
        assert!(is_down(left, 1) && !is_down(left, 3));
        assert!(is_down(right_and_shift, 3) && !is_down(right_and_shift, 1));
        assert!(!is_down(u16::MAX, 8), "a side button has no bit");
    }
}
