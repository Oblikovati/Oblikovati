// SPDX-License-Identifier: GPL-2.0-only
//! A drag with another button than the left one, while the user holds keys (#4405).

use crate::world::BddWorld;

/// Number of places between the two ends of a straight drag.
const STEPS: usize = 8;

/// The button and the held keys of a drag.
#[derive(Clone, Copy, Debug)]
pub struct HeldDrag<'a> {
    /// The X11 number of the button: 1 is the left one, 2 the middle one, and 3 the right one.
    pub button: u8,
    /// The key symbols that are down from before the press until after the release.
    pub keys: &'a [u32],
}

impl BddWorld {
    /// Drag the pointer with `held` through X11.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{BddWorld, HeldDrag, KEYSYM_ALT_L};
    /// let held = HeldDrag { button: 2, keys: &[KEYSYM_ALT_L] };
    /// let _ = BddWorld::new().drag_with(held, [100, 100], [160, 120]);
    /// ```
    pub fn drag_with(
        &mut self,
        held: HeldDrag<'_>,
        from: [i16; 2],
        to: [i16; 2],
    ) -> Result<(), String> {
        let way = crate::input_actions::interpolate_drag_points(from, to, STEPS);
        self.drag_along(held, from, &way)
    }

    /// Press at `from`, go through each pixel of `way`, and release at the last one.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd_core::{BddWorld, HeldDrag};
    /// let pen = HeldDrag { button: 1, keys: &[] };
    /// let _ = BddWorld::new().drag_along(pen, [100, 100], &[[110, 105], [120, 102]]);
    /// ```
    pub fn drag_along(
        &mut self,
        held: HeldDrag<'_>,
        from: [i16; 2],
        way: &[[i16; 2]],
    ) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        x11::drag(&mut self.provenance, held, from, way)?;
        #[cfg(not(target_os = "linux"))]
        return Err(format!(
            "{held:?} from {from:?} along {way:?}: expected Linux"
        ));
        #[cfg(target_os = "linux")]
        {
            self.settle_input();
            Ok(())
        }
    }
}

#[cfg(target_os = "linux")]
mod x11 {
    use super::super::{DRAG_PACE, focus_x11_oblikovati, resolve_keycodes, send_xtest_key};
    use super::HeldDrag;
    use crate::input::{InputChannelProvenance, InputProvenanceLedger, x11_connect, xtest_move};
    use x11rb::{
        connection::Connection,
        protocol::xproto::{
            BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, KEY_PRESS_EVENT, KEY_RELEASE_EVENT,
        },
        rust_connection::RustConnection,
    };

    pub(super) fn drag(
        ledger: &mut InputProvenanceLedger,
        held: HeldDrag<'_>,
        from: [i16; 2],
        way: &[[i16; 2]],
    ) -> Result<(), String> {
        let (conn, screen) = x11_connect()?;
        let root = conn.setup().roots[screen].root;
        focus_x11_oblikovati(&conn, root)?;
        let keys = resolve_keycodes(&conn, held.keys)?;
        xtest_move(&conn, root, from)?;
        for key in &keys {
            send_xtest_key(&conn, root, KEY_PRESS_EVENT, *key, "held key press")?;
        }
        let moved = move_with(&conn, root, held.button, way);
        // A key that stays down would change all later input.
        for key in keys.iter().rev() {
            send_xtest_key(&conn, root, KEY_RELEASE_EVENT, *key, "held key release")?;
        }
        moved?;
        conn.flush().map_err(|e| format!("X11 flush: {e}"))?;
        let label = format!("x11_drag({held:?}, {from:?}, {:?})", way.last());
        ledger.record(label, InputChannelProvenance::NativeOsX11XTest)
    }

    fn move_with(
        conn: &RustConnection,
        root: u32,
        button: u8,
        way: &[[i16; 2]],
    ) -> Result<(), String> {
        // XTest has one request for keys and buttons.
        send_xtest_key(conn, root, BUTTON_PRESS_EVENT, button, "held drag press")?;
        for at in way {
            xtest_move(conn, root, *at)?;
            std::thread::sleep(DRAG_PACE);
        }
        send_xtest_key(
            conn,
            root,
            BUTTON_RELEASE_EVENT,
            button,
            "held drag release",
        )
    }
}
