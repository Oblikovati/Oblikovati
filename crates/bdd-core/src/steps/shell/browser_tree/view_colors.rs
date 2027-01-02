// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows for a chosen row: colored edges, a blue plane, or a blue axis.

use crate::steps::drawing::frame_probe::pictures_at;
use crate::steps::shell::live_controls::eventually;
use crate::world::BddWorld;

pub const PROBES: usize = 220;

/// The sheet of a drawing is a light area in the view.
pub fn expect_paper(world: &mut BddWorld, view: [i16; 4]) {
    eventually("sheet in the view", || {
        let picture = pictures_at(world, &[view], PROBES).remove(0);
        let light = |it: &&[u8; 3]| it.iter().all(|part| *part > 200);
        let found = picture.iter().filter(light).count();
        let message = || format!("expected a sheet, got {found} of {} points", picture.len());
        (found * 10 > picture.len())
            .then_some(())
            .ok_or_else(message)
    });
}
