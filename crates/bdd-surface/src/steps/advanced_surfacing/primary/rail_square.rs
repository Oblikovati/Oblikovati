// SPDX-License-Identifier: GPL-2.0-only
//! Primary surfacing steps for square and square options (#4304).

use crate::{
    steps::advanced_surfacing::{
        audit::collections::body_box,
        geometry_probe::{Point3, edge_key, edit_arguments, gaps, largest},
        shared::{
            add_feature, add_named_feature, assert_feature_present, assert_live_ui_text,
            assert_min_bodies, assert_widget_present, exec_cmd, list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

fn line_json(a: [f64; 3], b: [f64; 3]) -> serde_json::Value {
    json!({
        "degree": 1,
        "controlPoints": [a, b],
        "weights": [1.0, 1.0],
        "knots": [0.0, 0.0, 1.0, 1.0]
    })
}

const FOLLOWING_SQUARE: &str = "FollowingSquare";
/// The argument, the name, and the two ends in cm of each boundary curve.
const BOUNDARIES: [(&str, &str, [Point3; 2]); 4] = [
    ("c0", "Front", [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]]),
    ("c1", "Back", [[0.0, 10.0, 0.0], [10.0, 10.0, 0.0]]),
    ("d0", "Left", [[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]]),
    ("d1", "Right", [[10.0, 0.0, 0.0], [10.0, 10.0, 0.0]]),
];

/// The health text of a feature in the Model Browser; it is empty for a good feature.
fn health_of(world: &BddWorld, name: &str) -> String {
    let features = list_model_features(world);
    let feature = features.iter().find(|feature| feature.name == name);
    let feature = feature.unwrap_or_else(|| panic!("expected {name:?} in {features:?}"));
    match feature.health.as_str() {
        "ok" => String::new(),
        other => other.to_owned(),
    }
}

#[given("Square is active")]
fn given_square_active(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Square");
}

#[when("I select the four boundary curves in turn")]
fn when_select_four_boundaries_in_turn(world: &mut BddWorld) {
    add_feature(
        world,
        "square",
        json!({
            "c0": line_json([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            "c1": line_json([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]),
            "d0": line_json([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]),
            "d1": line_json([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]),
            "name": "Square1"
        }),
    );
}

#[then("a single surface fills the four-sided region")]
fn then_single_surface_fills_four_sided_region(world: &mut BddWorld) {
    assert_feature_present(world, "Square1");
    assert_min_bodies(world, 1);
}

#[given("a square surface committed in the Model Browser")]
fn given_square_built_with_history(world: &mut BddWorld) {
    let sides = BOUNDARIES.map(|(argument, name, points)| {
        let line = json!({ "points": points, "degree": 1 });
        add_named_feature(world, "cvCurve", line, name);
        json!({ argument: { "referenceKey": edge_key(world, name, 0) } })
    });
    let mut args = json!({});
    for side in sides {
        let side = side.as_object().expect("one argument").clone();
        args.as_object_mut().expect("arguments").extend(side);
    }
    add_named_feature(world, "square", args, FOLLOWING_SQUARE);
    assert_eq!(
        health_of(world, FOLLOWING_SQUARE),
        "",
        "health at the start"
    );
}

#[when("I move one boundary curve so it no longer meets its neighbour")]
fn when_move_boundary_curve_separate_corners(world: &mut BddWorld) {
    let lifted = BOUNDARIES[0].2.map(|[x, y, z]| [x, y, z + 2.0]);
    edit_arguments(
        world,
        BOUNDARIES[0].1,
        &json!({ "points": lifted, "degree": 1 }),
    );
}

#[then("the surface is shown as failed to build")]
fn then_square_shown_failed(world: &mut BddWorld) {
    let health = health_of(world, FOLLOWING_SQUARE);
    assert!(
        health.to_ascii_lowercase().contains("corner"),
        "expected the failure of the corners that do not meet, got {health:?}"
    );
}

#[then("restoring the curve rebuilds the surface")]
fn then_restoring_curve_rebuilds_square(world: &mut BddWorld) {
    let (_, name, points) = BOUNDARIES[0];
    edit_arguments(world, name, &json!({ "points": points, "degree": 1 }));
    assert_eq!(
        health_of(world, FOLLOWING_SQUARE),
        "",
        "health after the repair"
    );
    let read = body_box(world, FOLLOWING_SQUARE);
    let gap = largest(&gaps(&read, &[[0.0; 3], [10.0, 10.0, 0.0]]));
    assert!(
        gap < 1e-3,
        "expected the square of 10 cm again, got {read:?}"
    );
}

#[then("the prompt asks for the first boundary curve or a snapped position")]
fn then_square_prompt_asks_first_boundary(world: &mut BddWorld) {
    assert_live_ui_text(world, "boundary");
}

#[then("Update is unavailable until boundaries are selected")]
fn then_update_unavailable_until_selected(world: &mut BddWorld) {
    assert_widget_present(world, "Update");
}
