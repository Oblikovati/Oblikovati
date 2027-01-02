// SPDX-License-Identifier: GPL-2.0-only
//! Curve steps that compare the evaluated curve with the geometry of the step text (#4405).

use crate::{
    steps::advanced_surfacing::{
        edit_panel,
        geometry_probe::{
            Point3, SAME_POINT_CM, chord_params, cubic_point, edge_samples, edit_first_scalar,
            gaps, largest, nearest_on_edge,
        },
        shared::{add_named_feature, create_cv_curve},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const KNOT_CURVE: &str = "KnotSpacingCurve";
const HANDLE_CURVE: &str = "HandleCurve";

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
    edit_panel::set_choice(world, KNOT_CURVE, "Knot Spacing", "Chord");
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut BddWorld) {
    edit_panel::set_choice(world, KNOT_CURVE, "Knot Spacing", "Uniform");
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
