// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for blend-curve-planarize
//! saved-document audit scenarios (#4405).

use super::super::assertions::assert_feature_healthy;
use super::super::domain_checks::save_close_and_reopen_active_part;
use super::super::shared::{
    add_named_feature, create_cv_curve, ensure_part_doc, list_model_features,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_POINT_POSITION,
    wire::{
        CollectionsCreateArgs, CreateWorkPlaneArgs, CreateWorkPointArgs, FeatureRefArgs,
        WorkPlaneInfo, WorkPointInfo,
    },
};
use serde_json::json;

const BP_A: [[f64; 3]; 4] = [
    [0.0, 0.0, 5.0],
    [2.0, 0.0, 5.0],
    [4.0, 0.0, 5.0],
    [6.0, 0.0, 5.0],
];
const BP_B: [[f64; 3]; 4] = [
    [12.0, 0.0, 5.0],
    [14.0, 1.0, 5.0],
    [16.0, 2.0, 5.0],
    [18.0, 3.0, 5.0],
];

fn create_work_point(world: &BddWorld, coords: [f64; 3]) {
    let wp = world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(coords.to_vec()),
            ..Default::default()
        })
        .expect("work_points.create(blend point)");
    assert!(wp.healthy, "expected healthy work point: {wp:?}");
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
        .filter(|p| p.ref_.starts_with("point/") && p.healthy)
        .collect()
}

fn list_user_work_planes(world: &BddWorld) -> Vec<WorkPlaneInfo> {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.ref_.starts_with("plane/") && p.healthy)
        .collect()
}

fn create_blend_curve(world: &mut BddWorld, prefix: &str, name: &str) -> u64 {
    let a_name = format!("{prefix}A");
    let b_name = format!("{prefix}B");
    create_cv_curve(world, &a_name, &BP_A);
    create_cv_curve(world, &b_name, &BP_B);
    let feats = list_model_features(world);
    let id_a = feats
        .iter()
        .rev()
        .find(|f| f.name == a_name)
        .expect("blend input A")
        .id;
    let id_b = feats
        .iter()
        .rev()
        .find(|f| f.name == b_name)
        .expect("blend input B")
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
        .expect("created blend curve")
        .id
}

fn assert_work_point_at(world: &BddWorld, expected: [f64; 3]) {
    let pts = list_user_work_points(world);
    let found = pts.iter().any(|p| {
        p.position.as_ref().is_some_and(|pos| {
            pos.len() == 3
                && (pos[0] - expected[0]).abs() <= 1e-4
                && (pos[1] - expected[1]).abs() <= 1e-4
                && (pos[2] - expected[2]).abs() <= 1e-4
        })
    });
    assert!(
        found,
        "expected healthy blend WorkPoint at {expected:?}, got {pts:?}"
    );
}

/// Dispatch live Given setup for blend-curve-planarize audit scenarios.
pub(super) fn try_given_blend_planarize(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "a new blend curve with two blend points" => {
            ensure_part_doc(world);
            let _ = create_blend_curve(world, "BlendNew21", "BlendNewCrv21");
            create_work_point(world, [6.0, 0.0, 5.0]);
            create_work_point(world, [12.0, 0.0, 5.0]);
        }
        "a blend curve planarized to a construction plane" => {
            ensure_part_doc(world);
            let plane = world
                .client()
                .expect("wire client")
                .work_planes()
                .create(&CreateWorkPlaneArgs {
                    kind: "fixed-frame".into(),
                    origin: Some(vec![0.0, 0.0, 5.0]),
                    x_axis: Some(vec![1.0, 0.0, 0.0]),
                    y_axis: Some(vec![0.0, 1.0, 0.0]),
                    ..Default::default()
                })
                .expect("work_planes.create(z=5)");
            assert!(plane.healthy, "expected healthy z=5 work plane: {plane:?}");
            let blend_id = create_blend_curve(world, "BlendPln22", "BlendPlnCrv22");
            add_named_feature(
                world,
                "editCurve",
                json!({
                    "curve": { "featureId": blend_id },
                    "operation": "planarize",
                    "plane": "xy"
                }),
                "BlendPlnLocked22",
            );
            create_work_point(world, [6.0, 0.0, 5.0]);
            world
                .client()
                .expect("wire client")
                .collections()
                .create(&CollectionsCreateArgs {
                    name: "PlanarLock22".into(),
                    visible: Some(Box::new(true)),
                    color: None,
                    reference_lock: true,
                    body_keys: None,
                })
                .expect("collections.create(PlanarLock22)");
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for blend-curve-planarize audit scenarios.
pub(super) fn try_when_blend_planarize(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "I save the document, reopen it and move one of its blend points" => {
            save_close_and_reopen_active_part(world);
            create_work_point(world, [8.0, 2.0, 5.0]);
        }
        "I delete the construction plane and move one of the blend points" => {
            let planes = list_user_work_planes(world);
            let client = world.client().expect("wire client");
            for plane in &planes {
                if let Some(id) = plane
                    .ref_
                    .strip_prefix("plane/")
                    .and_then(|s| s.parse::<u64>().ok())
                {
                    client
                        .features()
                        .delete(&FeatureRefArgs { id })
                        .expect("features.delete(WorkPlane by ref)");
                }
            }
            for f in list_model_features(world)
                .into_iter()
                .filter(|f| f.kind.to_ascii_lowercase().contains("plane"))
            {
                client
                    .features()
                    .delete(&FeatureRefArgs { id: f.id })
                    .expect("features.delete(WorkPlane by kind)");
            }
            create_work_point(world, [9.0, 3.0, 5.0]);
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for blend-curve-planarize audit scenarios.
pub(super) fn try_assert_blend_planarize(world: &BddWorld, step: &str) -> bool {
    match step {
        "the blend curve has no plane lock" => {
            assert_feature_healthy(world, "BlendNewCrv21");
            assert!(
                list_user_work_points(world).len() >= 2,
                "expected >= 2 blend WorkPoints for BlendNewCrv21"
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
                !cols.iter().any(|c| c.reference_lock),
                "expected no plane lock collection on new blend curve, got {cols:?}"
            );
        }
        "the blend point stays on the same plane" => {
            assert_feature_healthy(world, "BlendPlnLocked22");
            assert!(
                !list_user_work_planes(world).is_empty(),
                "expected construction plane to survive reopen"
            );
            assert_work_point_at(world, [8.0, 2.0, 5.0]);
        }
        "the blend point stays on the plane where the construction plane was" => {
            assert_feature_healthy(world, "BlendPlnLocked22");
            assert!(
                list_user_work_planes(world).is_empty(),
                "expected deleted construction plane to be absent from work_planes.list"
            );
            assert_work_point_at(world, [9.0, 3.0, 5.0]);
        }
        _ => return false,
    }
    true
}
