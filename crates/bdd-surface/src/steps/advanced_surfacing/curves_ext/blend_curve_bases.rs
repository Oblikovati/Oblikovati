// SPDX-License-Identifier: GPL-2.0-only
//! A blend curve follows the plane and the curve that it is attached to (#4405).

use super::blend_curve_points::blend_points;
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{blend_points::BLEND, saved_planes::create_named_plane},
            domain_checks::save_close_and_reopen_active_part,
            edit_panel,
            eval::blackbox::undo_live_transaction,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_samples, edit_arguments, feature_id,
            },
            shared::{add_named_feature, click_ui_widget, create_cv_curve, send_key},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const FREE: &str = "FreeBlend";
const FLAT: &str = "FlatBlend";
const PLANE: &str = "BlendPlane";
/// Height of the construction plane (cm). No blend point is in it at the start.
const PLANE_Z: f64 = 2.0;
const THROUGH: [Point3; 3] = [[0.0, 0.0, 0.0], [4.0, 2.0, 1.0], [8.0, 0.0, 3.0]];
/// The new place of the middle blend point: 1 cm along Y, and out of the plane.
const MOVED: Point3 = [4.0, 3.0, 5.0];

const SIDE: &str = "BlendSide1";
const OTHER_SIDE: &str = "BlendSide2";
const SIDE_BLEND: &str = "SideBlend";
const SIDE_CVS: [Point3; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
    [4.0, 1.0, 0.0],
    [6.0, 0.0, 0.0],
];
const OTHER_CVS: [Point3; 4] = [
    [6.0, 6.0, 0.0],
    [8.0, 7.0, 0.0],
    [10.0, 7.0, 0.0],
    [12.0, 6.0, 0.0],
];

#[given("a blend curve planarized to a construction plane")]
fn given_flat_blend(world: &mut BddWorld) {
    let curve = json!({ "points": THROUGH, "degree": 3 });
    add_named_feature(world, "editPointCurve", curve, FREE);
    create_named_plane(world, PLANE, PLANE_Z);
    let flat = json!({
        "curve": { "featureId": feature_id(world, FREE) },
        "projection": "plane",
        "plane": PLANE
    });
    add_named_feature(world, "planarizeCurve", flat, FLAT);
    assert_in_plane(world, THROUGH);
}

/// The points of the flat curve are straight above or below the places `through`.
fn assert_in_plane(world: &BddWorld, through: [Point3; 3]) {
    let read = blend_points(world, FLAT);
    assert_eq!(read.len(), 3, "blend points: {read:?}");
    for (read, [x, y, _]) in read.into_iter().zip(through) {
        let gap = distance(read, [x, y, PLANE_Z]);
        assert!(
            gap <= SAME_POINT_CM,
            "expected {x}, {y}, {PLANE_Z} cm, got {read:?} cm"
        );
    }
}

#[when("I save the document, reopen it and move one of its blend points")]
fn when_reopen_and_move_point(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let through = [THROUGH[0], MOVED, THROUGH[2]];
    edit_arguments(world, FREE, &json!({ "points": through }));
}

/// The user deletes the row of the plane, and one undo step brings it back.
#[when("I delete the construction plane and move one of the blend points")]
fn when_delete_plane_and_move_point(world: &mut BddWorld) {
    delete_plane(world);
    undo_live_transaction(world);
    expect::browser_rows(world, &[PLANE], true);
    delete_plane(world);
    let through = [THROUGH[0], MOVED, THROUGH[2]];
    edit_arguments(world, FREE, &json!({ "points": through }));
}

fn delete_plane(world: &mut BddWorld) {
    click_ui_widget(world, PLANE);
    send_key(world, "Delete");
    expect::browser_rows(world, &[PLANE], false);
    assert_in_plane(world, THROUGH);
}

/// The panel also has the plane, thus an edit of the feature keeps its place.
#[then("the blend point stays on the plane where the construction plane was")]
fn then_point_stays_where_plane_was(world: &mut BddWorld) {
    let through = [THROUGH[0], MOVED, THROUGH[2]];
    assert_in_plane(world, through);
    edit_panel::open(world, FLAT);
    expect::field_value(world, "Plane", "1/1");
    edit_panel::close_with(world, "OK");
    assert_in_plane(world, through);
}

#[then("the blend point stays on the same plane")]
fn then_point_stays_in_plane(world: &mut BddWorld) {
    assert_in_plane(world, [THROUGH[0], MOVED, THROUGH[2]]);
}

/// A curve without a lock goes to a point that is out of its first plane.
#[then("the blend curve has no plane lock")]
fn then_no_plane_lock(world: &mut BddWorld) {
    let mut through = blend_points(world, BLEND);
    through[1][2] += 5.0;
    edit_arguments(world, BLEND, &json!({ "points": through }));
    let read = blend_points(world, BLEND);
    let gap = distance(read[1], through[1]);
    assert!(
        gap <= SAME_POINT_CM,
        "expected {through:?} cm, got {read:?} cm"
    );
}

#[given("an accepted freeform curve blend whose side 1 is attached at the middle of a curve")]
fn given_blend_from_middle(world: &mut BddWorld) {
    create_cv_curve(world, SIDE, &SIDE_CVS);
    create_cv_curve(world, OTHER_SIDE, &OTHER_CVS);
    let sides = json!({
        "curveA": { "featureId": feature_id(world, SIDE) },
        "curveB": { "featureId": feature_id(world, OTHER_SIDE) },
        "atA": "param",
        "tA": 0.5,
        "atB": "start",
        "continuityA": "g1",
        "continuityB": "g1"
    });
    add_named_feature(world, "blendCurve", sides, SIDE_BLEND);
    assert_starts_at_middle(world);
}

/// The middle of the curve now, which this function returns.
fn assert_starts_at_middle(world: &BddWorld) -> Point3 {
    let middle = edge_samples(world, SIDE, 0, 3)[1];
    let start = edge_samples(world, SIDE_BLEND, 0, 2)[0];
    let gap = distance(start, middle);
    assert!(
        gap <= SAME_POINT_CM,
        "start of the blend: expected {middle:?} cm, got {start:?} cm"
    );
    middle
}

#[when("I move a control vertex of that curve")]
fn when_move_control_vertex(world: &mut BddWorld) {
    let mut cvs = SIDE_CVS;
    cvs[1] = [2.0, -3.0, 1.0];
    edit_arguments(world, SIDE, &json!({ "points": cvs }));
}

#[then("the blend is rebuilt and side 1 is still attached at the middle of the curve")]
fn then_blend_follows_middle(world: &mut BddWorld) {
    let middle = assert_starts_at_middle(world);
    // The middle of a cubic curve is (P0 + 3 P1 + 3 P2 + P3) / 8, which was at y = 0.75 cm.
    assert!(
        (middle[1] + 0.75).abs() <= SAME_POINT_CM,
        "moved middle: {middle:?} cm"
    );
}
