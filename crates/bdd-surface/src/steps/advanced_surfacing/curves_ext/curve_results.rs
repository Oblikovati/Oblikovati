// SPDX-License-Identifier: GPL-2.0-only
//! Curve steps that compare the evaluated curve with the geometry of the step text (#4405).

use crate::{
    steps::advanced_surfacing::{
        audit::drawn_panels::look_down_at,
        domain_checks::create_keypoint_line,
        edit_panel,
        geometry_probe::{
            Point3, SAME_POINT_CM, chord_params, cubic_point, edge_samples, edit_first_scalar,
            gaps, largest, nearest_on_edge,
        },
        nav_pick::view_pick::drag_places,
        shared::{add_named_feature, create_cv_curve, start_named_tool},
        tool_picks::accept,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const KNOT_CURVE: &str = "KnotSpacingCurve";
const HANDLE_CURVE: &str = "HandleCurve";
const STRETCH_LINE: &str = "StretchLine";

/// Blend points with distances of about 1, 6 and 2 cm, so that chord and uniform values differ.
const UNEVEN_POINTS: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.5, 0.0],
    [7.0, 1.0, 0.0],
    [8.0, 3.0, 0.0],
];

const HANDLE_CVS: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 0.0],
    [6.0, -1.0, 0.0],
    [10.0, 0.0, 0.0],
];

fn create_blend_through_points(world: &mut BddWorld, parametrization: &str) {
    let args = json!({
        "degree": 3, "points": UNEVEN_POINTS, "parametrization": parametrization
    });
    add_named_feature(world, "editPointCurve", args, KNOT_CURVE);
}

#[given("a blend curve with uniform knot spacing")]
fn given_uniform_blend_curve(world: &mut BddWorld) {
    create_blend_through_points(world, "uniform");
}

#[given("a blend curve with four unevenly spaced points")]
fn given_uneven_blend_curve(world: &mut BddWorld) {
    create_blend_through_points(world, "chord");
}

#[when("I choose chord knot spacing")]
fn when_choose_chord_knot_spacing(world: &mut BddWorld) {
    edit_panel::set_choice(world, KNOT_CURVE, "Parametrization", "Chord");
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut BddWorld) {
    edit_panel::set_choice(world, KNOT_CURVE, "Parametrization", "Uniform");
}

fn assert_edit_point_params(world: &BddWorld, expected: &[f64]) {
    let hit = nearest_on_edge(world, KNOT_CURVE, 0, &UNEVEN_POINTS);
    assert!(
        largest(&hit.distances) <= SAME_POINT_CM,
        "expected the curve through its blend points, got distances {:?} cm",
        hit.distances
    );
    let errors = hit.params.iter().zip(expected).map(|(a, b)| (a - b).abs());
    assert!(
        hit.params.len() == expected.len() && errors.fold(0.0, f64::max) <= 1e-5,
        "expected edit-point parameters {expected:?}, got {:?}",
        hit.params
    );
}

#[then("the curve's edit-point parameters equal cumulative chord lengths")]
fn then_params_are_chord_lengths(world: &mut BddWorld) {
    assert_edit_point_params(world, &chord_params(&UNEVEN_POINTS));
}

#[then("the edit point parameters are 0, 1/3, 2/3 and 1")]
fn then_params_are_thirds(world: &mut BddWorld) {
    assert_edit_point_params(world, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]);
}

#[given("a curve with object editor handles displayed")]
fn given_curve_with_handles(world: &mut BddWorld) {
    create_cv_curve(world, HANDLE_CURVE, &HANDLE_CVS);
}

#[when("I drag a handle")]
fn when_drag_curve_handle(world: &mut BddWorld) {
    edit_first_scalar(world, HANDLE_CURVE, "10 mm");
}

#[then("the curve reshapes according to the handle's motion")]
fn then_curve_reshapes(world: &mut BddWorld) {
    let mut moved = HANDLE_CVS;
    moved[1][2] = 1.0;
    let expected: Vec<_> = (0..=10)
        .map(|i| cubic_point(&moved, f64::from(i) / 10.0))
        .collect();
    let live = edge_samples(world, HANDLE_CURVE, 0, expected.len());
    let errors = gaps(&live, &expected);
    assert!(
        largest(&errors) <= SAME_POINT_CM,
        "expected the curve of the moved handle {expected:?}, got {live:?}"
    );
}

#[given("a straight 10 mm curve from 0 0 0 to 10 0 0")]
fn given_straight_10mm_curve(world: &mut BddWorld) {
    create_keypoint_line(world, STRETCH_LINE, [0.0; 3], [1.0, 0.0, 0.0]);
}

#[when("I drag the end at 10 0 0 to 20 0 0")]
fn when_drag_line_end_to_20(world: &mut BddWorld) {
    drag_stretched_end(world, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
}

/// Start Stretch as a user does, and drag the end of a curve. A new end that comes from the wire
/// would show nothing about the tool.
pub(super) fn drag_stretched_end(world: &mut BddWorld, from: Point3, to: Point3) {
    start_named_tool(world, "Stretch");
    look_down_at(world, from);
    drag_places(world, from, to);
    accept(world);
}

#[then("the curve runs from 0 0 0 to 20 0 0 and keeps its shape scaled")]
fn then_line_is_scaled_to_20(world: &mut BddWorld) {
    let live = edge_samples(world, STRETCH_LINE, 0, 11);
    let expected: Vec<_> = (0..=10).map(|i| [f64::from(i) * 0.2, 0.0, 0.0]).collect();
    assert!(
        largest(&gaps(&live, &expected)) <= SAME_POINT_CM,
        "expected the line scaled about 0 0 0 to 20 mm, got {live:?} cm"
    );
}
