// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows for a chosen row: colored edges, a blue plane, or a blue axis.

use crate::{
    steps::{drawing::frame_probe::pictures_at, shell::live_controls::eventually},
    world::BddWorld,
};

const PROBES: usize = 220;
const ENOUGH: usize = 12;

/// The part of the view around the model, away from the view cube and the navigation bar.
fn model_area(world: &BddWorld) -> [i16; 4] {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    [x - 330, y - 230, 660, 460]
}

fn count(world: &mut BddWorld, is_marked: fn(&[u8; 3]) -> bool) -> usize {
    let area = model_area(world);
    let picture = pictures_at(world, &[area], PROBES).remove(0);
    picture.iter().filter(|it| is_marked(it)).count()
}

fn expect(world: &mut BddWorld, what: &str, is_marked: fn(&[u8; 3]) -> bool, shown: bool) {
    eventually(what, || {
        let found = count(world, is_marked);
        let message = || format!("expected shown = {shown}, got {found} colored points");
        ((found >= ENOUGH) == shown)
            .then_some(())
            .ok_or_else(message)
    });
}

/// The edges of a chosen feature or body have the selection color.
pub(super) fn expect_edges(world: &mut BddWorld, shown: bool) {
    let is_edge = |[red, green, blue]: &[u8; 3]| {
        *green > red.saturating_add(60) && *blue > red.saturating_add(60)
    };
    expect(world, "colored edges", is_edge, shown);
}

/// The view shows a blue area or line for a plane or an axis of the origin.
pub(super) fn expect_blue(world: &mut BddWorld, shown: bool) {
    let is_blue = |[red, green, blue]: &[u8; 3]| {
        *blue > red.saturating_add(35) && *blue > green.saturating_add(12)
    };
    expect(world, "blue origin item", is_blue, shown);
}
