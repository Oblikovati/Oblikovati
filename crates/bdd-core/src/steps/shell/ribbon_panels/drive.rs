// SPDX-License-Identifier: GPL-2.0-only
//! Mouse work on the ribbon, its lists, and its additional commands.

use crate::world::BddWorld;

/// A click in the free part of the view, away from the model and from each open list.
pub fn click_free_space(world: &mut BddWorld) {
    let [x, y, width, height] = world
        .window_bounds()
        .unwrap_or_else(|_| world.shell.os_window.as_ref().expect("main window").bounds);
    let free = [x + width * 9 / 10, y + height * 8 / 10];
    world
        .click_at(free)
        .expect("click the free part of the view");
}
