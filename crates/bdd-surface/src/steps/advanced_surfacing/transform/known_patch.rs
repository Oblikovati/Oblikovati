// SPDX-License-Identifier: GPL-2.0-only
//! A flat patch with known CVs, and how far each CV went after an operation (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::notes::{recall, remember},
            edit_panel::set_open_choice,
            geometry_probe::{Point3, distance, eval_keyed_face, live_faces, minus, points},
            shared::{
                add_named_feature, click_ui_widget, list_model_features, start_named_tool,
                submit_line,
            },
            surfaces_ext::surface_edit::{body_cvs, body_spline},
            tool_picks::{accept, begin, pick_at},
            tool_windows::fill_field,
        },
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::BSplineSurfaceDef,
    wire::{BodyInfo, FACE_EVAL_CLOSEST_POINT},
};
use serde_json::json;

const SHAPE: &str = "known-patch-shape";
const NOTE: &str = "known-patch-cvs";
/// Points for each side of the net of the CVs. A distance changes little in one step.
const STEPS: usize = 6;
/// Largest distance in cm between two positions of one CV that did not move.
const SAME_CV_CM: f64 = 1e-6; // tol:display
const AXIS: &str = "Direction or Rotation Axis";
const TURN: &str = "RotateAboutLine";

/// A CV before an operation, and how far the operation moved it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CvMotion {
    pub(crate) start: Point3,
    pub(crate) by: Point3,
}

/// Make a flat patch of `count` by `count` points at `step` cm, with its first corner at `corner`,
/// and keep its CVs.
pub(crate) fn flat_patch(world: &mut BddWorld, count: u32, step: f64, corner: Point3) {
    shaped_patch(world, count, |x, y| {
        [
            corner[0] + step * f64::from(x),
            corner[1] + step * f64::from(y),
            corner[2],
        ]
    });
}

/// The name of the patch in the browser.
pub(crate) const KNOWN_PATCH: &str = "KnownPatch1";

/// Make a patch through `count` by `count` points, and keep its CVs.
pub(crate) fn shaped_patch(world: &mut BddWorld, count: u32, place: impl Fn(u32, u32) -> Point3) {
    let row = |y| (0..count).map(|x| place(x, y)).collect::<Vec<_>>();
    let rows: Vec<_> = (0..count).map(row).collect();
    add_named_feature(
        world,
        "networkSurface",
        json!({ "uCurves": rows }),
        KNOWN_PATCH,
    );
    keep_cvs(world);
}

/// A square patch of 6 cm with its middle at `middle`.
pub(crate) fn patch_around(world: &mut BddWorld, middle: Point3) {
    flat_patch(world, 4, 2.0, [middle[0] - 3.0, middle[1] - 3.0, middle[2]]);
}

/// A curve that trims the surface is also a body, and it has no face.
fn only_body(world: &BddWorld) -> BodyInfo {
    let mut bodies = live_bodies(world);
    bodies.retain(|body| body.faces > 0);
    assert_eq!(bodies.len(), 1, "expected one surface, got {bodies:?}");
    bodies.remove(0)
}

/// The CVs of the one body of the part, and the number of CVs in a row.
pub(crate) fn cvs(world: &BddWorld) -> (Vec<Point3>, usize) {
    body_cvs(world, &only_body(world))
}

/// The surface of the one body of the part.
pub(crate) fn spline(world: &BddWorld) -> BSplineSurfaceDef {
    body_spline(world, &only_body(world))
}

/// The place on the surface that is nearest to each point of the list.
pub(crate) fn on_surface(world: &BddWorld, near: &[Point3]) -> Vec<Point3> {
    let body = only_body(world);
    let face = body.face_keys.as_ref().and_then(|keys| keys.first());
    let face = face.expect("a face");
    let closest = FACE_EVAL_CLOSEST_POINT;
    let found = points(eval_keyed_face(world, &body.key, face, closest, near.concat()).points);
    assert_eq!(found.len(), near.len(), "one place for each point");
    found
}

/// Keep places on the whole surface, for `deviation_mm`. The largest distance is not at a CV, thus
/// there are also places between the CVs.
pub(crate) fn keep_shape(world: &mut BddWorld) {
    let (net, columns) = cvs(world);
    let places = on_surface(world, &between_cvs(&net, columns));
    remember(world, SHAPE, &places.concat());
}

/// Points on the net of the CVs, `STEPS` for each of its sides.
fn between_cvs(net: &[Point3], columns: usize) -> Vec<Point3> {
    let (last_row, last_column) = (net.len() / columns - 1, columns - 1);
    let mix = |a: Point3, b: Point3, t: f64| [0, 1, 2].map(|i| a[i] + t * (b[i] - a[i]));
    let along = |row: usize, column: usize| {
        let (left, t) = side(column, last_column);
        mix(net[row * columns + left], net[row * columns + left + 1], t)
    };
    let point = |row: usize, column: usize| {
        let (low, t) = side(row, last_row);
        mix(along(low, column), along(low + 1, column), t)
    };
    let line = |row| (0..=last_column * STEPS).map(move |column| (row, column));
    let all = (0..=last_row * STEPS).flat_map(line);
    all.map(|(row, column)| point(row, column)).collect()
}

/// The side of the net that has the step, and the part of that side before the step.
fn side(step: usize, last: usize) -> (usize, f64) {
    let start = (step / STEPS).min(last - 1);
    (start, (step - start * STEPS) as f64 / STEPS as f64)
}

/// Largest distance in mm from the places of `keep_shape` to the surface that the part has now.
pub(crate) fn deviation_mm(world: &BddWorld) -> f64 {
    let kept = recall(world, SHAPE);
    let (places, _) = kept.as_chunks::<3>();
    let now = on_surface(world, places);
    let gaps = now.iter().zip(places).map(|(a, b)| distance(*a, *b) * 10.0);
    gaps.fold(0.0, f64::max)
}

/// Open `tool` and pick the one surface of the part.
pub(crate) fn open_on_surface(world: &mut BddWorld, tool: &str) {
    let at = live_faces(world)[0].point;
    begin(world, tool);
    pick_at(world, "Target Surface", at);
}

/// Keep the CVs for `motions`.
pub(crate) fn keep_cvs(world: &mut BddWorld) {
    let places = cvs(world).0;
    remember(world, NOTE, &places.concat());
}

/// How far each CV went since `keep_cvs`.
pub(crate) fn motions(world: &BddWorld) -> Vec<CvMotion> {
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
pub(crate) fn assert_each_cv(world: &BddWorld, target: impl Fn(Point3) -> Point3) {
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
pub(crate) fn middle(world: &BddWorld) -> Point3 {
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
pub(crate) fn move_surface(world: &mut BddWorld, by_mm: Point3) {
    open_move(world);
    for (field, value) in ["X Offset", "Y Offset", "Z Offset"].iter().zip(by_mm) {
        reveal(world, field);
        fill_field(world, field, &format!("{value} mm"));
    }
    accept(world);
}

/// Turn the surface about the Z axis of the part with the Move Bodies panel.
pub(crate) fn turn_surface(world: &mut BddWorld, degrees: f64) {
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

/// Change the size of the surface, which the last feature made, with Non-p Scale.
pub(crate) fn scale_surface(world: &mut BddWorld, factor: f64) {
    let features = list_model_features(world);
    click_ui_widget(world, &features.last().expect("the surface").name);
    start_named_tool(world, "Non-p Scale");
    submit_line(world, &format!("{factor} {factor} {factor}"));
}

/// The place that `point` has after a turn about the Z axis of the part.
pub(crate) fn turned([x, y, z]: Point3, degrees: f64) -> Point3 {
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
