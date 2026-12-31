// SPDX-License-Identifier: GPL-2.0-only
//! Extended blend curve continuity and handle black-box steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            domain_checks::create_keypoint_line,
            eval::blackbox::{ensure_cv_curve, rebuild_live_document},
            geometry_probe::{
                SAME_POINT_CM, edge_samples, edit_arguments, feature_id, gaps, largest, points,
            },
            shared::{
                add_named_feature, click_ui_widget, create_cv_curve, ensure_part_doc, exec_cmd,
                list_model_features, start_named_tool,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CreateWorkPlaneArgs;
use serde_json::json;

const PLANAR_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const PLANAR_B: [[f64; 3]; 2] = [[12.0, 0.0, 0.0], [18.0, 3.0, 0.0]];

/// Key of the note with the shape of the locked curve.
const LOCKED_SHAPE: &str = "locked-shape";
const BENT: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [4.0, 3.0, 1.0],
    [8.0, -1.0, 3.0],
    [12.0, 2.0, 2.0],
];

fn create_planar_blend_curve(world: &mut BddWorld, name: &str) -> u64 {
    create_cv_curve(world, "BlendPlanarA", &PLANAR_A);
    create_keypoint_line(world, "BlendPlanarB", PLANAR_B[0], PLANAR_B[1]);
    let feats = list_model_features(world);
    let id_a = feats
        .iter()
        .rev()
        .find(|f| f.name == "BlendPlanarA")
        .expect("BlendPlanarA")
        .id;
    let id_b = feats
        .iter()
        .rev()
        .find(|f| f.name == "BlendPlanarB")
        .expect("BlendPlanarB")
        .id;
    add_named_feature(
        world,
        "blendCurve",
        json!({
            "curveA": { "featureId": id_a },
            "curveB": { "featureId": id_b },
            "continuityA": "g1",
            "continuityB": "g1",
            "scaleA": "1.0",
            "scaleB": "1.0"
        }),
        name,
    );
    list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == name)
        .expect("blend curve in model.tree")
        .id
}

fn planarize_blend_curve(world: &mut BddWorld) {
    let id = feature_id(world, "BlendPlanar1");
    let payload = json!({
        "curve": { "featureId": id },
        "projection": "plane",
        "plane": "xy"
    });
    add_named_feature(world, "planarizeCurve", payload, "BlendPlanarLocked");
}

/// The blend curve lies in the plane z = 0 from end to end.
fn assert_blend_curve_flat(world: &BddWorld) {
    let [low, high] = body_box(world, "BlendPlanarLocked");
    assert!(
        low[2].abs() <= 1e-4 && high[2].abs() <= 1e-4,
        "expected the curve on the plane z = 0, got z from {} to {}",
        low[2],
        high[2]
    );
}

#[given("a blend curve with a sharp direction change")]
#[given("the same blend constraints")]
fn given_blend_curve_variant(world: &mut BddWorld) {
    ensure_cv_curve(world, "BlendVar1");
    exec_cmd(world, "Surface.BlendCurve");
}

#[given("a blend curve and a construction plane are present")]
fn given_blend_curve_and_cplane(world: &mut BddWorld) {
    ensure_part_doc(world);
    let _ = create_planar_blend_curve(world, "BlendPlanar1");
    let plane = world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("work_planes.create(BlendPlanarCPlane)");
    assert!(
        plane.healthy,
        "expected healthy construction plane: {plane:?}"
    );
}

#[given("a planar-locked blend curve")]
fn given_planar_locked_blend_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    // No plane has all these points, thus the lock changes the shape.
    let curve = json!({ "points": BENT, "degree": 3 });
    add_named_feature(world, "editPointCurve", curve, "BlendPlanar1");
    planarize_blend_curve(world);
    assert_blend_curve_flat(world);
    let shape = edge_samples(world, "BlendPlanarLocked", 0, 21).concat();
    remember(world, LOCKED_SHAPE, &shape);
}

#[when("I planarize the blend curve to the plane")]
fn when_planarize_blend_to_plane(world: &mut BddWorld) {
    planarize_blend_curve(world);
}

#[when("I apply planar again")]
fn when_apply_planar_again(world: &mut BddWorld) {
    start_named_tool(world, "Blend Curve Planarize");
    click_ui_widget(world, "BlendPlanarLocked");
    click_ui_widget(world, "OK");
}

#[when("I set the shape type to Tight")]
#[when("I compare Relaxed and Tight")]
fn when_set_shape_type_tight(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("all its blend points lie on the plane and stay there when moved")]
fn then_blend_points_lie_on_plane(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendPlanarLocked");
    assert_blend_curve_flat(world);
    // The source line moves its blend point 1 cm in the plane and 2 cm out of it. The curve must
    // follow the point in the plane only.
    let moved = PLANAR_B.map(|[x, y, _]| [x, y + 1.0, 2.0]);
    edit_arguments(world, "BlendPlanarB", &json!({ "points": moved }));
    let [_, high] = body_box(world, "BlendPlanarLocked");
    assert!(
        high[1] > 0.99,
        "expected the end of the curve at y = 1, got {high:?}"
    );
    assert_blend_curve_flat(world);
}

#[then("the lock is removed and the shape is unchanged")]
fn then_planar_lock_removed(world: &mut BddWorld) {
    expect::browser_rows(world, &["BlendPlanarLocked"], false);
    let free = edge_samples(world, "BlendPlanar1", 0, 21);
    let locked = points(Some(recall(world, LOCKED_SHAPE)));
    let gap = largest(&gaps(&free, &locked));
    assert!(gap <= SAME_POINT_CM, "the shape changed by {gap} cm");
    // A point can go out of the plane again.
    let mut moved = BENT;
    moved[1][2] = 5.0;
    edit_arguments(world, "BlendPlanar1", &json!({ "points": moved }));
    let [_, high] = body_box(world, "BlendPlanar1");
    assert!(
        high[2] > 4.9,
        "expected the point at z = 5 cm, got {high:?}"
    );
}

#[then(
    "the curve takes a shorter path between the points and kinks near the inflection are reduced"
)]
#[then("the Tight curve arc length is less than or equal to the Relaxed one")]
fn then_blend_curve_variant_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the Tight curve is shorter than the Relaxed one and has smaller kinks",
    );
}
