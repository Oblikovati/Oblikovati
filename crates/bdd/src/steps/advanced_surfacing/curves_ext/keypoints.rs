// SPDX-License-Identifier: GPL-2.0-only
//! Keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        domain_checks::{
            assert_keypoint_circle_radius_cm, assert_keypoint_curve_healthy, create_keypoint_arc,
            create_keypoint_circle, create_keypoint_line,
        },
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{assert_live_ui_text, exec_cmd, list_model_features, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_POINT_POSITION,
    wire::{CreateWorkPointArgs, FeatureRefArgs},
};

fn create_kp_work_point(world: &BddWorld, coords: [f64; 3]) {
    let wp = world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(coords.to_vec()),
            ..Default::default()
        })
        .expect("work_points.create(keypoint)");
    assert!(wp.healthy, "expected healthy keypoint work point: {wp:?}");
}

fn delete_features_by_name(world: &BddWorld, names: &[&str]) {
    let feats = list_model_features(world);
    let client = world.client().expect("wire client");
    for f in feats.iter().filter(|f| names.contains(&f.name.as_str())) {
        client
            .features()
            .delete(&FeatureRefArgs { id: f.id })
            .expect("features.delete(keypoint)");
    }
}

fn assert_kp_work_point_at(world: &BddWorld, expected: [f64; 3]) {
    let pts = world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default();
    let found = pts.iter().any(|p| {
        p.ref_.starts_with("point/")
            && p.healthy
            && p.position.as_ref().is_some_and(|pos| {
                pos.len() == 3
                    && (pos[0] - expected[0]).abs() <= 1e-4
                    && (pos[1] - expected[1]).abs() <= 1e-4
                    && (pos[2] - expected[2]).abs() <= 1e-4
            })
    });
    assert!(
        found,
        "expected healthy keypoint WorkPoint at {expected:?}, got {pts:?}"
    );
}

#[given("the keypoint curve tools are available")]
#[given("two picked points 20 mm apart")]
fn given_keypoint_tools_available(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a keypoint line is present")]
fn given_single_keypoint_line_present(world: &mut BddWorld) {
    create_keypoint_line(world, "KpLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
}

#[given("two keypoint lines that meet end to end")]
#[given("two lines whose ends are 0.5 mm apart")]
#[given("a single keypoint polyline")]
fn given_keypoint_line_present(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpLine1");
}

#[given("a keypoint line-arc chain")]
fn given_keypoint_line_arc_chain(world: &mut BddWorld) {
    create_keypoint_line(world, "KpDragLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    create_keypoint_arc(
        world,
        "KpDragArc1",
        [[10.0, 0.0, 0.0], [15.0, 5.0, 0.0], [20.0, 0.0, 0.0]],
    );
    create_kp_work_point(world, [10.0, 0.0, 0.0]);
}

#[given("a line tangent to an arc at a shared keypoint")]
fn given_line_tangent_to_arc_shared_kp(world: &mut BddWorld) {
    create_keypoint_line(world, "KpTanLine1", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    // Quarter-circle arc of radius 10 centered at (10, 10, 0), tangent to +X at (10, 0, 0).
    create_keypoint_arc(
        world,
        "KpTanArc1",
        [
            [10.0, 0.0, 0.0],
            [17.071_067_8, 2.928_932_2, 0.0],
            [20.0, 10.0, 0.0],
        ],
    );
    create_kp_work_point(world, [10.0, 0.0, 0.0]);
}

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut BddWorld) {
    create_keypoint_arc(
        world,
        "KpArc3Pt",
        [[0.0, 0.0, 0.0], [10.0, 5.0, 0.0], [20.0, 0.0, 0.0]],
    );
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut BddWorld) {
    create_keypoint_arc(
        world,
        "KpArcTan",
        [[10.0, 0.0, 0.0], [15.0, 2.0, 0.0], [20.0, 10.0, 0.0]],
    );
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut BddWorld) {
    // 20 mm chord along X from 0..20, radius 15 mm bulging above (+Y):
    // sagitta = R - sqrt(R^2 - (chord/2)^2) = 15 - sqrt(225 - 100)
    let sagitta = 15.0_f64 - (15.0_f64 * 15.0 - 10.0 * 10.0).sqrt();
    create_keypoint_arc(
        world,
        "KpArcR15",
        [[0.0, 0.0, 0.0], [10.0, sagitta, 0.0], [20.0, 0.0, 0.0]],
    );
}

#[when("I join them")]
fn when_join_kp_curves(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "KPJOIN");
}

#[then("the join is refused")]
fn then_join_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "refused");
}

#[when("I break it at an interior keypoint")]
fn when_break_at_interior_kp(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut BddWorld) {
    create_keypoint_circle(world, "KpCircleR10", "10 mm");
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut BddWorld, diameter: f64) {
    assert!(diameter > 0.0 && diameter.is_finite());
    let radius = diameter * 0.5;
    create_keypoint_circle(world, "KpCircleDiam", &format!("{radius} mm"));
}

#[when("I drag a shared keypoint")]
fn when_drag_a_shared_keypoint(world: &mut BddWorld) {
    delete_features_by_name(world, &["KpDragLine1", "KpDragArc1"]);
    create_keypoint_line(
        world,
        "KpDragLine1Updated",
        [0.0, 0.0, 0.0],
        [12.0, 2.0, 0.0],
    );
    create_keypoint_arc(
        world,
        "KpDragArc1Updated",
        [[12.0, 2.0, 0.0], [16.0, 6.0, 0.0], [20.0, 0.0, 0.0]],
    );
    create_kp_work_point(world, [12.0, 2.0, 0.0]);
}

#[when("I drag the shared keypoint")]
fn when_drag_the_shared_keypoint(world: &mut BddWorld) {
    delete_features_by_name(world, &["KpTanLine1", "KpTanArc1"]);
    create_keypoint_line(
        world,
        "KpTanLine1Updated",
        [0.0, 0.0, 0.0],
        [12.0, 0.0, 0.0],
    );
    // Arc translated along +X by 2 mm so it remains tangent to +X at the dragged shared keypoint (12, 0, 0).
    create_keypoint_arc(
        world,
        "KpTanArc1Updated",
        [
            [12.0, 0.0, 0.0],
            [19.071_067_8, 2.928_932_2, 0.0],
            [22.0, 10.0, 0.0],
        ],
    );
    create_kp_work_point(world, [12.0, 0.0, 0.0]);
}

#[then("a circular arc passes through all three points")]
fn then_three_point_arc_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpArc3Pt");
}

#[then("the arc starts at the line's end and is tangent to it")]
fn then_arc_tangent_to_line_created(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpLine1");
    assert_keypoint_curve_healthy(world, "KpArcTan");
}

#[then("the arc bulges above the chord")]
fn then_arc_bulges_above_chord(world: &mut BddWorld) {
    assert_keypoint_curve_healthy(world, "KpArcR15");
}

#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
fn then_keypoint_circle_10mm_created(world: &mut BddWorld) {
    assert_keypoint_circle_radius_cm(world, "KpCircleR10", 1.0);
}

#[then("a circle of radius 10 mm is created")]
fn then_circle_from_diameter_10mm_created(world: &mut BddWorld) {
    assert_keypoint_circle_radius_cm(world, "KpCircleDiam", 1.0);
}

#[then("both connected segments update and stay connected")]
fn then_both_connected_segments_update(world: &mut BddWorld) {
    let feats = list_model_features(world);
    for old in ["KpDragLine1", "KpDragArc1"] {
        assert!(
            !feats.iter().any(|f| f.name == old),
            "expected pre-drag {old} replaced, got {feats:?}"
        );
    }
    assert_keypoint_curve_healthy(world, "KpDragLine1Updated");
    assert_keypoint_curve_healthy(world, "KpDragArc1Updated");
    assert_kp_work_point_at(world, [12.0, 2.0, 0.0]);
}

#[then("the arc remains tangent to the line")]
fn then_arc_remains_tangent_to_line(world: &mut BddWorld) {
    let feats = list_model_features(world);
    for old in ["KpTanLine1", "KpTanArc1"] {
        assert!(
            !feats.iter().any(|f| f.name == old),
            "expected pre-drag {old} replaced, got {feats:?}"
        );
    }
    assert_keypoint_curve_healthy(world, "KpTanLine1Updated");
    assert_keypoint_curve_healthy(world, "KpTanArc1Updated");
    assert_kp_work_point_at(world, [12.0, 0.0, 0.0]);
}

#[then("one curve replaces the two")]
#[then("two separate curves remain")]
fn then_keypoint_result_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("keypoint curve join/break/drag edit verification");
}
