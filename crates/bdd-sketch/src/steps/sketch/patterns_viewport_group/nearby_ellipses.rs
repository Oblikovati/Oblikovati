// SPDX-License-Identifier: GPL-2.0-only
//! A source ellipse and its offset, which are so near that one click finds both (#4430).

use super::ops;
use crate::steps::{
    expect,
    sketch::{
        dimensions_group::annotation,
        pick::{self, Target},
        saved_ellipse,
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
};
use crate::world::BddWorld;

type Place = [f64; 2];

/// The distance of the offset, in centimeters.
const GAP: f64 = 0.1;
/// The place of the clicks and the place of the color checks, as angles on the ellipse.
const CLICKED: f64 = 0.6;
const CHECKED: f64 = 3.7;
/// The width of the view, in large radii of the ellipse.
const WHOLE: f64 = 4.0;
const NEAR: f64 = 6.5;
/// One click finds both curves when they are not farther apart than this, in pixels.
const NEAR_PIXELS: f64 = 12.0;
/// The color of one curve is not in the picture of the other one from this distance, in pixels.
const APART_PIXELS: f64 = 6.0;

/// The place at `angle` on the source ellipse, moved outward by `out` centimeters.
fn place(world: &BddWorld, angle: f64, out: f64) -> Place {
    let [large, small] = saved_ellipse::radii(world);
    let (sin, cos) = angle.sin_cos();
    let normal = [cos / large, sin / small];
    let length = normal[0].hypot(normal[1]);
    let along = large * cos + out * normal[0] / length;
    let across = small * sin + out * normal[1] / length;
    let [x, y] = saved_ellipse::major_axis(world);
    let [middle_x, middle_y] = center(world);
    [
        middle_x + along * x - across * y,
        middle_y + along * y + across * x,
    ]
}

fn center(world: &BddWorld) -> Place {
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| row.kind == "ellipse");
    entity_points_cm(row.expect("sketch: expected an ellipse"))[0]
}

/// Offset the only ellipse outward with the pointer and the keys, and leave the command.
///
/// # Example
/// `nearby_ellipses::offset_outward(world)`
pub(super) fn offset_outward(world: &mut BddWorld) {
    let [large, _] = saved_ellipse::radii(world);
    pick::look_at_area(world, center(world), WHOLE * large);
    ops::invoke_command(world, "Sketch.Offset");
    let source = place(world, CLICKED, 0.0);
    pick::click(world, Target::At(source));
    expect::status(world, &["Select the offset position"]);
    let outside = place(world, CLICKED, 2.0 * GAP);
    pick::hover(world, Target::At(outside));
    world.type_text("1 mm").expect("type the distance");
    ops::tap_key(world, "Return");
    expect::sketch_has(world, "ellipse", 2);
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
    annotation::note_shape(world);
}

/// Look from so far away that the two curves are almost one curve.
///
/// # Example
/// `nearby_ellipses::look_from_far(world)`
pub(super) fn look_from_far(world: &BddWorld) {
    let [large, _] = saved_ellipse::radii(world);
    pick::look_at_area(world, center(world), NEAR * large);
    let places = [0.0, GAP].map(|out| place(world, CLICKED, out));
    let pixels = pick::pixels_at(world, &places);
    let [x, y] = [0, 1].map(|axis| f64::from(pixels[1][axis] - pixels[0][axis]));
    let gap = x.hypot(y);
    assert!(
        (APART_PIXELS..NEAR_PIXELS).contains(&gap),
        "ellipses: expected two near curves, got {gap:.1} pixels between them"
    );
}

/// Click in the middle between the two curves, and open the list of candidates.
///
/// # Example
/// `nearby_ellipses::click_between(world)`
pub(super) fn click_between(world: &mut BddWorld) {
    let between = place(world, CLICKED, GAP / 2.0);
    pick::click(world, Target::At(between));
    pick::chooser_open(world);
}

/// The outer (`outer`) or the inner ellipse has the color of the selection, or it has not.
///
/// # Example
/// `nearby_ellipses::is_blue(world, true, false)`
pub(super) fn is_blue(world: &mut BddWorld, outer: bool, blue: bool) {
    let at = place(world, CHECKED, if outer { GAP } else { 0.0 });
    pick::has_selection_color(world, at, blue);
}
