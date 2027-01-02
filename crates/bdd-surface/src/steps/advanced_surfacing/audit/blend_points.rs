// SPDX-License-Identifier: GPL-2.0-only
//! End points of blend curves that are attached to other curves, and their options after a save
//! and a reopen of the document (#4405).

use super::super::{
    domain_checks::{create_keypoint_line, save_close_and_reopen_active_part},
    edit_panel,
    geometry_probe::{
        Point3, SAME_POINT_CM, distance, edge_key, edge_samples, edit_arguments, eval_edge,
        feature_id,
    },
    shared::{add_named_feature, create_cv_curve},
};
use super::collections::add_flat_patch;
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::EDGE_EVAL_POINT;
use serde_json::{Value, json};

pub(crate) const TARGET: &str = "AttachLine";
pub(crate) const BLEND: &str = "AttachedBlend";
pub(crate) const CURVE_A: &str = "BlendA";
pub(crate) const CURVE_B: &str = "BlendB";
const PICKED: [Point3; 2] = [[0.0, 0.0, 0.0], [4.0, 3.0, 0.0]];

/// Reference to the curve of the feature `name`.
fn curve_of(world: &BddWorld, name: &str) -> Value {
    json!({ "featureId": feature_id(world, name) })
}

/// First and last point in cm of the curve that the feature `name` made.
fn ends(world: &BddWorld, name: &str) -> [Point3; 2] {
    let places = edge_samples(world, name, 0, 2);
    [places[0], places[1]]
}

fn assert_at(what: &str, read: Point3, wanted: Point3) {
    let gap = distance(read, wanted);
    assert!(
        gap <= SAME_POINT_CM,
        "{what}: expected {wanted:?} cm, got {read:?} cm"
    );
}

#[given(
    "a blend curve whose first point is attached to a surface edge at G3 and whose last point is attached to a curve at G1"
)]
fn given_blend_with_two_attachments(world: &mut BddWorld) {
    add_attached_blend(world, ["g3", "g1"]);
}

/// Add a curve from an edge of a flat surface to a second curve, with a continuity at each end.
///
/// # Example
/// `add_attached_blend(world, ["g2", "g1"]);`
pub(crate) fn add_attached_blend(world: &mut BddWorld, [first, last]: [&str; 2]) {
    add_flat_patch(world, "AttachPatch", [0.0, 10.0], [0.0, 10.0]);
    match last {
        "g2" | "g3" => {
            // A straight curve has no curvature that an end could follow.
            let bent = [[14.0, 5.0], [16.0, 6.0], [18.0, 6.0], [20.0, 5.0]];
            let bent = bent.map(|[x, y]| [x, y, 2.0]);
            create_cv_curve(world, TARGET, &bent);
        }
        _ => create_keypoint_line(world, TARGET, [14.0, 5.0, 2.0], [20.0, 5.0, 2.0]),
    }
    let args = json!({
        "curveA": { "referenceKey": edge_key(world, "AttachPatch", 2) },
        "curveB": curve_of(world, TARGET),
        "continuityA": first,
        "continuityB": last
    });
    add_named_feature(world, "blendCurve", args, BLEND);
}

#[then("the first point reports G3 and the last point reports G1")]
fn then_points_keep_continuity(world: &mut BddWorld) {
    edit_panel::open(world, BLEND);
    expect::field_value(world, "Continuity A", "G3");
    expect::field_value(world, "Continuity B", "G1");
}

/// The attachment has its place on the curve as a parameter, and 0.5 is the middle.
#[given("a blend point attached to a curve that was slid to the middle of that curve")]
fn given_point_at_middle(world: &mut BddWorld) {
    create_keypoint_line(world, TARGET, [10.0, 0.0, 0.0], [14.0, 0.0, 0.0]);
    let args = json!({
        "points": [[11.0, 5.0, 0.0], [12.0, 6.0, 0.0], [13.0, 6.0, 0.0], [14.0, 5.0, 0.0]],
        "degree": 3,
        "startSnap": { "target": curve_of(world, TARGET), "at": "param", "t": 0.5 }
    });
    add_named_feature(world, "cvCurve", args, BLEND);
    assert_at("attached point", ends(world, BLEND)[0], [12.0, 0.0, 0.0]);
}

/// A move of the curve shows that the point has an attachment, and not only the same place.
#[then("the point is attached to the same curve at the middle")]
fn then_point_is_at_middle(world: &mut BddWorld) {
    assert_at("reopened point", ends(world, BLEND)[0], [12.0, 0.0, 0.0]);
    let moved = json!({ "points": [[10.0, 2.0, 0.0], [16.0, 6.0, 0.0]] });
    edit_arguments(world, TARGET, &moved);
    assert_at(
        "point on the moved curve",
        ends(world, BLEND)[0],
        [13.0, 4.0, 0.0],
    );
}

/// The end of curve A refers to the start of curve B, thus B is the master. The start of B is on
/// a line, whose end a step can move.
#[given("two blend curves sharing a point where curve B was made master")]
fn given_shared_point(world: &mut BddWorld) {
    add_curves_with_shared_point(world);
}

/// Add the curves `CURVE_A` and `CURVE_B`. The end of A follows the start of B.
///
/// # Example
/// `add_curves_with_shared_point(world);`
pub(crate) fn add_curves_with_shared_point(world: &mut BddWorld) {
    create_keypoint_line(world, TARGET, [10.0, 0.0, 0.0], [10.0, -4.0, 0.0]);
    let args = json!({
        "points": [[10.0, 0.0, 0.0], [12.0, 1.0, 0.0], [14.0, 1.0, 0.0], [16.0, 0.0, 0.0]],
        "degree": 3,
        "startSnap": { "target": curve_of(world, TARGET), "at": "start" }
    });
    add_named_feature(world, "cvCurve", args, CURVE_B);
    let args = json!({
        "points": [[0.0, 0.0, 0.0], [3.0, 1.0, 0.0], [6.0, 1.0, 0.0], [9.0, 0.5, 0.0]],
        "degree": 3,
        "endSnap": { "target": curve_of(world, CURVE_B), "at": "start" }
    });
    add_named_feature(world, "cvCurve", args, CURVE_A);
    assert_at("shared point", ends(world, CURVE_A)[1], [10.0, 0.0, 0.0]);
}

#[when("I save the document, reopen it and move the shared point on curve B")]
fn when_reopen_and_move_shared_point(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let moved = json!({ "points": [[10.0, 3.0, 1.0], [10.0, -4.0, 0.0]] });
    edit_arguments(world, TARGET, &moved);
    assert_at(
        "point on curve B",
        ends(world, CURVE_B)[0],
        [10.0, 3.0, 1.0],
    );
}

#[then("the point of curve A follows it")]
fn then_curve_a_follows(world: &mut BddWorld) {
    let [start, end] = ends(world, CURVE_A);
    assert_at("point on curve A", end, [10.0, 3.0, 1.0]);
    assert_at("free point of curve A", start, [0.0; 3]);
}

#[given("a new blend curve with two blend points")]
fn given_blend_with_two_points(world: &mut BddWorld) {
    let args = json!({ "points": PICKED, "degree": 3 });
    add_named_feature(world, "editPointCurve", args, BLEND);
}

#[then(
    "the parameter of its first blend point is 0 and the parameter of its last blend point is 1"
)]
fn then_parameters_are_zero_and_one(world: &mut BddWorld) {
    let range = eval_edge(world, BLEND, 0, EDGE_EVAL_POINT, Vec::new()).param_range;
    assert_eq!(range, [0.0, 1.0], "parameters of the end points");
    let read = ends(world, BLEND);
    assert_at("first blend point", read[0], PICKED[0]);
    assert_at("last blend point", read[1], PICKED[1]);
}
