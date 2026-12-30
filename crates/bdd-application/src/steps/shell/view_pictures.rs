// SPDX-License-Identifier: GPL-2.0-only
//! Pictures of the model view that a later step compares (#4429).

use crate::steps::shell::appearance::Picture;
use crate::steps::shell::live_controls::eventually;
use crate::world::BddWorld;

/// Two pictures with a smaller mean difference are equal.
const SAME: f64 = 0.4;
/// The part of the window below the toolbar of a section and beside the navigation bar.
const HALF_VIEW: [i16; 2] = [280, 215];

pub(crate) fn view_area(world: &BddWorld) -> [i16; 4] {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let [width, height] = HALF_VIEW;
    [x - width, y - height, 2 * width, 2 * height]
}

/// The pointer goes away first, because the view marks the face below it.
pub(crate) fn view_picture(world: &mut BddWorld) -> Picture {
    let place = view_area(world);
    let free = [place[0] + place[2] - 8, place[1] + place[3] - 8];
    world
        .hover_at(free)
        .expect("move the pointer off the model");
    Picture::of(world, place)
}

pub(crate) fn keep(world: &mut BddWorld, name: &str) {
    let picture = view_picture(world);
    world.shell.appearance.keep(name, picture);
}

/// Wait until the picture of the view is the kept one, or is a different one.
pub(crate) fn expect_as_kept(world: &mut BddWorld, name: &str, same: bool) {
    let kept = world.shell.appearance.kept(name);
    eventually("picture of the view", || {
        let apart = view_picture(world).difference(&kept);
        let message =
            || format!("expected equal to the {name} = {same}, got difference {apart:.3}");
        ((apart < SAME) == same).then_some(()).ok_or_else(message)
    });
}
