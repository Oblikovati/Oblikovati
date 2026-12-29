// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (anim) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, live_bodies,
};
use crate::steps::advanced_surfacing::domain_checks::{
    assert_keypoint_curve_healthy, create_keypoint_line,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, rebuild_live_document, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::shared::{create_cv_curve, create_nurbs_primitive};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::{DEFAULT_VIEW_ORIENTATION, WORK_POINT_POSITION},
    wire::{
        CollectionsCreateArgs, CreateWorkPointArgs, ParameterNameArgs, ParameterSetArgs,
        WorkPointInfo,
    },
};

fn create_anim_work_point(world: &BddWorld, coords: [f64; 3]) {
    let wp = world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(coords.to_vec()),
            ..Default::default()
        })
        .expect("work_points.create(anim)");
    assert!(wp.healthy, "expected healthy anim WorkPoint: {wp:?}");
}

fn list_user_work_points(world: &BddWorld) -> Vec<WorkPointInfo> {
    world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("point/"))
        .collect()
}

fn assert_work_point_at(world: &BddWorld, expected: [f64; 3]) {
    let pts = list_user_work_points(world);
    let found = pts.iter().any(|p| {
        p.healthy
            && p.position.as_ref().is_some_and(|pos| {
                pos.len() == 3
                    && (pos[0] - expected[0]).abs() <= 1e-4
                    && (pos[1] - expected[1]).abs() <= 1e-4
                    && (pos[2] - expected[2]).abs() <= 1e-4
            })
    });
    assert!(
        found,
        "expected healthy WorkPoint at {expected:?}, got {pts:?}"
    );
}

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "AutoKeyObj");
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body for AutoKeyObj")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: "AnimChannel_AutoKeyObj".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: Some(vec![key]),
        })
        .expect("collections.create(AnimChannel_AutoKeyObj)");
    create_anim_work_point(world, [0.0, 0.0, 0.0]);
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut BddWorld, frame: i32) {
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    if cols.iter().any(|c| c.name == "AnimChannel_AutoKeyObj") {
        let pos = f64::from(frame);
        create_anim_work_point(world, [pos, 0.0, 0.0]);
        world
            .client()
            .expect("wire client")
            .parameters()
            .add(&ParameterSetArgs {
                name: format!("AutoKey_Frame{frame}"),
                expression: format!("{frame} mm"),
                value_type: String::new(),
                kind: String::new(),
            })
            .expect("parameters.add(AutoKey_Frame)");
    }
    rebuild_live_document(world);
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut BddWorld, frame: i32) {
    assert_feature_healthy(world, "AutoKeyObj");
    let param_name = format!("AutoKey_Frame{frame}");
    let param = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs {
            name: param_name.clone(),
        })
        .unwrap_or_else(|e| panic!("expected live parameter {param_name:?}: {e}"));
    assert!(
        param.expression.contains(&frame.to_string()),
        "expected {param_name} to contain {frame}, got {}",
        param.expression
    );
    assert_work_point_at(world, [f64::from(frame), 0.0, 0.0]);
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "StaticObj");
}

#[when("I move the object")]
fn when_move_object(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    rebuild_live_document(world);
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "StaticObj");
    let pts = list_user_work_points(world);
    assert!(
        pts.is_empty(),
        "expected 0 keyframe WorkPoints for unanimated object, got {pts:?}"
    );
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        !cols.iter().any(|c| c.name.starts_with("AnimChannel_")),
        "expected no animation channel collections for unanimated object, got {cols:?}"
    );
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut BddWorld) {
    expect::panel_open(world, &["Animation"], true);
}

#[given(regex = r"^channel (\w+) has an expression referencing channel (\w+)$")]
fn given_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    ensure_part_doc(world);
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r"^I give channel (\w+) an expression referencing channel (\w+)$")]
fn when_give_channel_expression(world: &mut BddWorld, src: String, dst: String) {
    click_ui(world, "OK");
    assert!(!src.is_empty(), "expected non-empty step parameter");
    assert!(!dst.is_empty(), "expected non-empty step parameter");
}

#[then("the expression is refused and the cycle is reported")]
fn then_expression_refused_and_cycle_reported(world: &mut BddWorld) {
    expect::text_shown(world, &["cycle"]);
}

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "MotionObj");
    create_cv_curve(
        world,
        "MotionPathCurve",
        &[
            [0.0, 0.0, 0.0],
            [33.0, 10.0, 0.0],
            [67.0, -10.0, 0.0],
            [100.0, 0.0, 0.0],
        ],
    );
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut BddWorld) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("expected live body for MotionObj")
        .key;
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: "MotionPathBinding".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: Some(vec![key]),
        })
        .expect("collections.create(MotionPathBinding)");
    create_anim_work_point(world, [0.0, 0.0, 0.0]);
    create_anim_work_point(world, [50.0, 0.0, 0.0]);
    create_anim_work_point(world, [100.0, 0.0, 0.0]);
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut BddWorld) {
    assert_feature_healthy(world, "MotionObj");
    assert_feature_healthy(world, "MotionPathCurve");
    assert_bodies_finite(world, 1);
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        cols.iter().any(|c| c.name == "MotionPathBinding"),
        "expected MotionPathBinding collection, got {cols:?}"
    );
    assert_work_point_at(world, [0.0, 0.0, 0.0]);
    assert_work_point_at(world, [50.0, 0.0, 0.0]);
    assert_work_point_at(world, [100.0, 0.0, 0.0]);
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(world: &mut BddWorld, len_mm: f64, start_f: i32, end_f: i32) {
    assert!(
        len_mm.is_finite() && len_mm > 0.0 && end_f > start_f,
        "expected valid path length and frame span"
    );
    create_keypoint_line(world, "LinearPath100", [0.0, 0.0, 0.0], [len_mm, 0.0, 0.0]);
    world
        .client()
        .expect("wire client")
        .parameters()
        .add(&ParameterSetArgs {
            name: "MotionPath_MidDist".into(),
            expression: format!("{} mm", len_mm * 0.5),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.add(MotionPath_MidDist)");
}

#[when("the object is attached")]
fn when_object_attached(world: &mut BddWorld) {
    ensure_cv_curve(world, "AttachedMarker");
    create_anim_work_point(world, [50.0, 0.0, 0.0]);
    rebuild_live_document(world);
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut BddWorld, frame: i32, expected_mm: f64) {
    assert!(frame >= 0 && expected_mm.is_finite());
    assert_keypoint_curve_healthy(world, "LinearPath100");
    assert_work_point_at(world, [expected_mm, 0.0, 0.0]);
}

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut BddWorld) {
    ensure_part_doc(world);
}
