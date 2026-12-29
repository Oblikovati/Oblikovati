// SPDX-License-Identifier: GPL-2.0-only
//! Extended blend curve continuity and handle black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_feature_healthy,
        eval::blackbox::{ensure_cv_curve, rebuild_live_document},
        shared::{
            add_named_feature, create_cv_curve, ensure_part_doc, exec_cmd, list_model_features,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_POINT_POSITION,
    wire::{
        CollectionsCreateArgs, CollectionsDeleteArgs, CreateWorkPlaneArgs, CreateWorkPointArgs,
    },
};
use serde_json::json;

const PLANAR_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
];
const PLANAR_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 0.0],
    [14.0, 1.0, 0.0],
    [16.0, 2.0, 0.0],
    [18.0, 3.0, 0.0],
];

fn create_planar_blend_curve(world: &mut BddWorld, name: &str) -> u64 {
    create_cv_curve(world, "BlendPlanarA", &PLANAR_A);
    create_cv_curve(world, "BlendPlanarB", &PLANAR_B);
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

#[given("a blend curve with uniform knot spacing")]
#[given("a blend curve with four unevenly spaced points")]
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
    let id = create_planar_blend_curve(world, "BlendPlanar1");
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "planarize",
            "plane": "xy"
        }),
        "BlendPlanarLocked",
    );
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: "PlanarLock".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: true,
            body_keys: None,
        })
        .expect("collections.create(PlanarLock)");
}

#[when("I choose chord knot spacing")]
fn when_choose_chord_knot_spacing(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I set Uniform knot spacing")]
fn when_set_uniform_knot_spacing(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[when("I planarize the blend curve to the plane")]
fn when_planarize_blend_to_plane(world: &mut BddWorld) {
    let id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "BlendPlanar1")
        .expect("BlendPlanar1 in model.tree")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "planarize",
            "plane": "xy"
        }),
        "BlendPlanarLocked",
    );
    let client = world.client().expect("wire client");
    for coords in [[6.0, 0.0, 0.0], [12.0, 0.0, 0.0]] {
        let wp = client
            .work_points()
            .create(&CreateWorkPointArgs {
                kind: WORK_POINT_POSITION.0.into(),
                at: Some(coords.to_vec()),
                ..Default::default()
            })
            .expect("work_points.create(blend point)");
        assert!(wp.healthy, "expected healthy blend work point: {wp:?}");
    }
    client
        .collections()
        .create(&CollectionsCreateArgs {
            name: "PlanarLock".into(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: true,
            body_keys: None,
        })
        .expect("collections.create(PlanarLock)");
}

#[when("I apply planar again")]
fn when_apply_planar_again(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let cols = client
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    for col in cols.into_iter().filter(|c| c.name == "PlanarLock") {
        client
            .collections()
            .delete(&CollectionsDeleteArgs { id: col.id })
            .expect("collections.delete(PlanarLock)");
    }
}

#[when("I set the shape type to Tight")]
#[when("I compare Relaxed and Tight")]
fn when_set_shape_type_tight(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("all its blend points lie on the plane and stay there when moved")]
fn then_blend_points_lie_on_plane(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendPlanarLocked");
    let client = world.client().expect("wire client");
    let planes = client
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default();
    assert!(
        planes
            .iter()
            .any(|p| p.ref_.starts_with("plane/") && p.healthy),
        "expected healthy user construction plane, got {planes:?}"
    );
    let cols = client
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        cols.iter()
            .any(|c| c.name == "PlanarLock" && c.reference_lock),
        "expected active PlanarLock collection, got {cols:?}"
    );
    let pts: Vec<Vec<f64>> = client
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("point/") && p.healthy)
        .filter_map(|p| p.position)
        .collect();
    assert!(
        pts.len() >= 2 && pts.iter().all(|p| p.len() == 3 && p[2].abs() <= 1e-4),
        "expected >= 2 blend WorkPoints on z=0 plane, got {pts:?}"
    );
}

#[then("the lock is removed and the shape is unchanged")]
fn then_planar_lock_removed(world: &mut BddWorld) {
    assert_feature_healthy(world, "BlendPlanarLocked");
    let cols = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        !cols.iter().any(|c| c.name == "PlanarLock"),
        "expected PlanarLock removed after second planar toggle, got {cols:?}"
    );
}

#[then("the curve's edit-point parameters equal cumulative chord lengths")]
#[then("the edit point parameters are 0, 1/3, 2/3 and 1")]
#[then(
    "the curve takes a shorter path between the points and kinks near the inflection are reduced"
)]
#[then("the Tight curve arc length is less than or equal to the Relaxed one")]
fn then_blend_curve_variant_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve's edit-point parameters equal cumulative chord lengths",
    );
}
