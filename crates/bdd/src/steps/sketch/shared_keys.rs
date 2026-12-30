// SPDX-License-Identifier: GPL-2.0-only
//! The shortcuts of the live window that the 2D Sketch steps press (#4306).

use super::trace;
use crate::{KEYSYM_CONTROL_L, KEYSYM_SHIFT_L, world::BddWorld};
use std::time::Duration;

/// Time for the window to use one shortcut before the next key.
const KEY_TIME: Duration = Duration::from_millis(150);

/// Press Ctrl+Z in the live window.
///
/// # Example
/// `undo(world)`
pub(super) fn undo(world: &mut BddWorld) {
    trace::note_undo(world);
    press_ctrl(world, 'z');
}

/// Press Shift+F10 in the live window.
///
/// # Example
/// `press_shift_f10(world)`
pub(super) fn press_shift_f10(world: &mut BddWorld) {
    let f10 = crate::named_key_keysym("F10").expect("F10");
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], f10);
    pressed.expect("press Shift+F10");
}

/// Press Ctrl and the letter `key`.
///
/// # Example
/// `press_ctrl(world, 'a')`
pub(super) fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|cause| panic!("press Ctrl+{key}: {cause}"));
    std::thread::sleep(KEY_TIME);
}

pub(super) fn undo_step(world: &mut BddWorld) {
    undo(world);
}

/// Press Ctrl+Y in the live window.
///
/// # Example
/// `redo(world)`
pub(super) fn redo(world: &mut BddWorld) {
    trace::note_redo(world);
    press_ctrl(world, 'y');
}

pub(super) fn redo_step(world: &mut BddWorld) {
    redo(world);
}
