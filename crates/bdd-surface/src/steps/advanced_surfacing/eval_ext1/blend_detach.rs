// SPDX-License-Identifier: GPL-2.0-only
//! Detach Constraint: an attached blend point becomes free (#4405).
//!
//! The blend curve is a curve through points, because the API has no free end for a blend between two
//! curves: `BlendCurve` needs `curveA` and `curveB`.

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            domain_checks::save_close_and_reopen_active_part,
            geometry_probe::{
                Point3, distance, edge_key, edge_samples, edit_arguments, feature_id, minus,
            },
            nav_pick::view_pick::pick_place_with,
            shared::{add_named_feature, create_cv_curve},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::{Value, json};

const TARGET: &str = "AttachCurve";
const PATCH: &str = "AttachPatch";
const BLEND: &str = "AttachedBlend";
/// The note with the place of the blend point before a change.
const PLACE: &str = "detached-place";
/// Largest distance in cm between two equal places.
const SAME_CM: f64 = 1e-4;
/// A straight curve has no curvature for G2.
const BENT_TARGET: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
    [4.0, 1.0, 0.0],
    [6.0, 0.0, 0.0],
];

/// Add a curve through points whose start holds the end of `target`.
fn add_attached(world: &mut BddWorld, target: Value, continuity: &str) {
    let snap = json!({ "target": target, "at": "end", "continuity": continuity });
    let args = json!({
        "points": [[11.0, 1.0, 0.0], [14.0, 3.0, 0.0], [18.0, 6.0, 0.0]],
        "degree": 3,
        "startSnap": snap
    });
    add_named_feature(world, "editPointCurve", args, BLEND);
    let start = start(world);
    remember(world, PLACE, &start);
}

fn start(world: &BddWorld) -> Point3 {
    edge_samples(world, BLEND, 0, 2)[0]
}

#[given("a blend point attached to an edge")]
#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut BddWorld) {
    create_cv_curve(world, TARGET, &BENT_TARGET);
    let target = json!({ "featureId": feature_id(world, TARGET) });
    add_attached(world, target, "g2");
    let turn = turn_from_target(world);
    assert!(
        turn < 0.01,
        "expected the tangent of the curve, got a turn of {turn}"
    );
}

/// Sine of the angle between the start of the blend curve and the end of the target curve.
fn turn_from_target(world: &BddWorld) -> f64 {
    let places = edge_samples(world, BLEND, 0, 2001);
    let along = minus(places[1], places[0]);
    let parent = minus(BENT_TARGET[3], BENT_TARGET[2]);
    let sizes = distance(places[1], places[0]) * distance(BENT_TARGET[3], BENT_TARGET[2]);
    (along[0] * parent[1] - along[1] * parent[0]).abs() / sizes
}

#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut BddWorld) {
    let at = start(world);
    pick_place_with(world, "Detach Constraint", at);
    expect::status(world, &["is free"]);
}

fn assert_same_place(world: &BddWorld) {
    let (now, before) = (start(world), recall(world, PLACE));
    let gap = distance(now, [before[0], before[1], before[2]]);
    assert!(gap < SAME_CM, "the blend point moved by {gap} cm");
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut BddWorld) {
    let moved = json!({ "points": BENT_TARGET.map(|[x, y, _]| [x, y + 5.0, 2.0]) });
    edit_arguments(world, TARGET, &moved);
    assert_same_place(world);
}

/// A free point has no attachment whose continuity the tool could change, and the curve does not
/// start along the other curve any more.
#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut BddWorld) {
    assert_same_place(world);
    let turn = turn_from_target(world);
    assert!(turn > 0.05, "expected a free tangent, got a turn of {turn}");
    let at = start(world);
    pick_place_with(world, "Constraint Continuity", at);
    expect::status(world, &["expected an attached blend point"]);
}

#[given("a blend point that was attached to a surface and then detached")]
fn given_point_detached_from_surface(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    let target = json!({ "referenceKey": edge_key(world, PATCH, 2) });
    add_attached(world, target, "g1");
    when_detach_constraint(world);
}

#[when("I save the document, reopen it and move the surface")]
fn when_reopen_and_move_surface(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    assert_same_place(world);
    let line = |y: f64| [[0.0, y, 3.0], [5.0, y, 3.0], [10.0, y, 3.0]];
    let moved = json!({ "uCurves": [line(2.0), line(7.0), line(12.0)] });
    edit_arguments(world, PATCH, &moved);
}

#[then(
    "the blend point is at the same position as before the save and does not move with the surface"
)]
fn then_point_stays_after_reopen(world: &mut BddWorld) {
    assert_same_place(world);
}
