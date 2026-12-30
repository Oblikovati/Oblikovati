// SPDX-License-Identifier: GPL-2.0-only
//! Offset of a trimmed patch that has one more curve-on-surface, which no trim uses (#4405).

use super::{
    super::{
        assertions::live_bodies,
        domain_checks::{create_keypoint_line, project_curve_onto_latest_face},
        edit_panel,
        geometry_probe::{Point3, SAME_POINT_CM, distance, edge_key, edge_samples, face_key},
        shared::add_named_feature,
        visible_region::{Place, assert_drawn_at},
    },
    collections::{add_flat_patch, body_box},
    notes::{recall, remember},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const PATCH: &str = "CarrierPatch";
const TRIMMED: &str = "CarrierTrim";
const OTHER_CURVE: &str = "OtherCurve";
const OFFSET: &str = "CarrierOffset";
const COPY_OPTION: &str = "Copy curves on surfaces";
const COPY_NOTE: &str = "copy-curves";
/// The trim removes the part of the patch above X = 8 cm.
const KEPT: [Place; 3] = [[1.0, 1.01], [5.0, 5.01], [7.8, 9.01]];
const REMOVED: [Place; 2] = [[8.2, 5.01], [9.5, 9.01]];
/// Distance of the offset in cm: 1 mm.
const DISTANCE_CM: f64 = 0.1;

#[given(
    "a trimmed patch that also carries a curve-on-surface no trim uses, and Copy curves on surfaces off"
)]
fn given_carrier_without_copy(world: &mut BddWorld) {
    add_carrier(world, false);
}

#[given(
    "a trimmed patch that also carries a visible curve-on-surface no trim uses, and Copy curves on surfaces on"
)]
fn given_carrier_with_copy(world: &mut BddWorld) {
    add_carrier(world, true);
}

fn add_carrier(world: &mut BddWorld, copies: bool) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    create_keypoint_line(world, "CarrierCut", [8.0, -1.0, 0.0], [8.0, 11.0, 0.0]);
    let args = json!({
        "targetFaceKey": face_key(world, PATCH),
        "toolRef": edge_key(world, "CarrierCut", 0),
        "trimMode": "keepInside"
    });
    add_named_feature(world, "trim", args, TRIMMED);
    assert_drawn_at(world, TRIMMED, &KEPT, &REMOVED);
    create_keypoint_line(world, "AbovePatch", [2.0, 3.0, 1.0], [6.0, 7.0, 1.0]);
    project_curve_onto_latest_face(world, "AbovePatch", "xy", OTHER_CURVE);
    remember(world, COPY_NOTE, &[f64::from(u8::from(copies))]);
}

#[when("I offset the patch by 1 mm")]
fn when_offset_carrier(world: &mut BddWorld) {
    let args = json!({ "surfaceKeys": [face_key(world, TRIMMED)], "distance": "1 mm" });
    add_named_feature(world, "surfaceOffset", args, OFFSET);
    if recall(world, COPY_NOTE) == [1.0] {
        edit_panel::open(world, OFFSET);
        let option = world.click_widget(COPY_OPTION);
        option.unwrap_or_else(|e| panic!("set {COPY_OPTION:?} of the offset: {e}"));
        edit_panel::close_with(world, "OK");
    }
}

#[then("the offset surface is trimmed like the original")]
fn then_offset_is_trimmed(world: &mut BddWorld) {
    let [low, high] = body_box(world, OFFSET);
    let heights = [low[2], high[2]];
    let is_moved = heights
        .iter()
        .all(|z| (z.abs() - DISTANCE_CM).abs() <= SAME_POINT_CM);
    assert!(
        is_moved,
        "expected {DISTANCE_CM} cm from the patch, got Z {heights:?} cm"
    );
    assert_drawn_at(world, OFFSET, &KEPT, &REMOVED);
}

#[then("the offset surface does not carry a copy of the other curve-on-surface")]
fn then_other_curve_is_not_copied(world: &mut BddWorld) {
    assert!(
        !has_copy(world),
        "expected no copy of {OTHER_CURVE:?} on the offset"
    );
}

#[then("the offset surface carries a copy of the other curve-on-surface")]
fn then_other_curve_is_copied(world: &mut BddWorld) {
    assert!(
        has_copy(world),
        "expected a copy of {OTHER_CURVE:?} on the offset"
    );
}

/// An edge in the document is the other curve, moved to the offset.
fn has_copy(world: &BddWorld) -> bool {
    let height = body_box(world, OFFSET)[0][2];
    let source = edge_samples(world, OTHER_CURVE, 0, 2);
    let wanted: Vec<Point3> = source
        .iter()
        .map(|[x, y, z]| [*x, *y, z + height])
        .collect();
    live_bodies(world).iter().any(|body| {
        let count = usize::try_from(body.edges).expect("edge count");
        let ends = |index| edge_samples(world, &body.feature_name, index, 2);
        (0..count).any(|index| is_same_curve(&ends(index), &wanted))
    })
}

/// Two curves have the same ends, in one of the two directions.
fn is_same_curve(read: &[Point3], wanted: &[Point3]) -> bool {
    let near = |a: usize, b: usize| distance(read[a], wanted[b]) <= SAME_POINT_CM;
    (near(0, 0) && near(1, 1)) || (near(0, 1) && near(1, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_is_the_same_in_the_two_directions() {
        let [a, b] = [[2.0, 3.0, 0.1], [6.0, 7.0, 0.1]];
        assert!(is_same_curve(&[a, b], &[a, b]) && is_same_curve(&[b, a], &[a, b]));
        assert!(!is_same_curve(&[a, a], &[a, b]));
    }
}
