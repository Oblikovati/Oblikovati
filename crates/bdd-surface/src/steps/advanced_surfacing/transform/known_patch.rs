// SPDX-License-Identifier: GPL-2.0-only
//! A flat patch with known CVs, and how far each CV went after an operation (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::notes::{recall, remember},
            edit_panel::set_open_choice,
            geometry_probe::{Point3, distance, minus},
            shared::{add_named_feature, click_ui_widget},
            surfaces_ext::surface_edit::body_cvs,
            tool_picks::{accept, begin, pick_at},
            tool_windows::fill_field,
        },
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use serde_json::json;

const NOTE: &str = "known-patch-cvs";
/// Largest distance in cm between two positions of one CV that did not move.
const SAME_CV_CM: f64 = 1e-6; // tol:display
const AXIS: &str = "Direction or Rotation Axis";
const TURN: &str = "RotateAboutLine";

/// A CV before an operation, and how far the operation moved it.
#[derive(Clone, Copy, Debug)]
pub(super) struct CvMotion {
    pub(super) start: Point3,
    pub(super) by: Point3,
}

/// Make a flat patch of `count` by `count` points at `step` cm, with its first corner at `corner`,
/// and keep its CVs.
pub(super) fn flat_patch(world: &mut BddWorld, count: u32, step: f64, corner: Point3) {
    shaped_patch(world, count, |x, y| {
        [
            corner[0] + step * f64::from(x),
            corner[1] + step * f64::from(y),
            corner[2],
        ]
    });
}

/// Make a patch through `count` by `count` points, and keep its CVs.
pub(super) fn shaped_patch(world: &mut BddWorld, count: u32, place: impl Fn(u32, u32) -> Point3) {
    let row = |y| (0..count).map(|x| place(x, y)).collect::<Vec<_>>();
    let rows: Vec<_> = (0..count).map(row).collect();
    add_named_feature(
        world,
        "networkSurface",
        json!({ "uCurves": rows }),
        "KnownPatch1",
    );
    keep_cvs(world);
}

/// A square patch of 6 cm with its middle at `middle`.
pub(super) fn patch_around(world: &mut BddWorld, middle: Point3) {
    flat_patch(world, 4, 2.0, [middle[0] - 3.0, middle[1] - 3.0, middle[2]]);
}

/// The CVs of the one body of the part, and the number of CVs in a row.
pub(super) fn cvs(world: &BddWorld) -> (Vec<Point3>, usize) {
    let bodies = live_bodies(world);
    assert_eq!(bodies.len(), 1, "expected one surface, got {bodies:?}");
    body_cvs(world, &bodies[0])
}

/// Keep the CVs for `motions`.
pub(super) fn keep_cvs(world: &mut BddWorld) {
    let places = cvs(world).0;
    remember(world, NOTE, &places.concat());
}

/// How far each CV went since `keep_cvs`.
pub(super) fn motions(world: &BddWorld) -> Vec<CvMotion> {
    let before = recall(world, NOTE);
    let after = cvs(world).0;
    assert_eq!(
        before.len(),
        3 * after.len(),
        "expected the same CVs as before"
    );
    let pairs = before.chunks(3).zip(after);
    let motion = |(start, end): (&[f64], Point3)| {
        let start = [start[0], start[1], start[2]];
        let by = minus(end, start);
        CvMotion { start, by }
    };
    pairs.map(motion).collect()
}

/// Each CV is now at the place that `target` gives for its start.
pub(super) fn assert_each_cv(world: &BddWorld, target: impl Fn(Point3) -> Point3) {
    for CvMotion { start, by } in motions(world) {
        let end = std::array::from_fn(|axis| start[axis] + by[axis]);
        let expected = target(start);
        assert!(
            distance(end, expected) < SAME_CV_CM,
            "CV at {start:?} cm: expected {expected:?}, got {end:?}"
        );
    }
}

/// The middle in cm of the box around the CVs.
pub(super) fn middle(world: &BddWorld) -> Point3 {
    let places = cvs(world).0;
    std::array::from_fn(|axis| {
        let along = || places.iter().map(|place| place[axis]);
        let low = along().fold(f64::INFINITY, f64::min);
        (low + along().fold(f64::NEG_INFINITY, f64::max)) / 2.0
    })
}

fn open_move(world: &mut BddWorld) {
    let at = middle(world);
    begin(world, "Modify.MoveBodies");
    pick_at(world, "Bodies", at);
}

/// Move the surface with the Move Bodies panel.
pub(super) fn move_surface(world: &mut BddWorld, by_mm: Point3) {
    open_move(world);
    for (field, value) in ["X Offset", "Y Offset", "Z Offset"].iter().zip(by_mm) {
        reveal(world, field);
        fill_field(world, field, &format!("{value} mm"));
    }
    accept(world);
}

/// Turn the surface about the Z axis of the part with the Move Bodies panel.
pub(super) fn turn_surface(world: &mut BddWorld, degrees: f64) {
    open_move(world);
    set_open_choice(world, "Move Type", TURN);
    reveal(world, AXIS);
    let pressed = world.click_widget_with_role(AXIS, "button");
    pressed.unwrap_or_else(|e| panic!("press the axis selection: {e}"));
    click_ui_widget(world, "Z Axis");
    reveal(world, "Rotation Angle");
    fill_field(world, "Rotation Angle", &format!("{degrees} deg"));
    accept(world);
}

/// The place that `point` has after a turn about the Z axis of the part.
pub(super) fn turned([x, y, z]: Point3, degrees: f64) -> Point3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [x * cos - y * sin, x * sin + y * cos, z]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quarter_turn_takes_x_to_y() {
        assert!(distance(turned([1.0, 0.0, 2.0], 90.0), [0.0, 1.0, 2.0]) < SAME_CV_CM);
    }
}
