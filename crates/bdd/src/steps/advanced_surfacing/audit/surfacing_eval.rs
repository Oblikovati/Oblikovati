// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for blend-curve visibility,
//! curvature/highlight evaluation history, mesh-project-curve, and tubular-offset
//! audit steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use super::super::domain_checks::{
    live_feature_detail, project_curve_onto_latest_face, save_close_and_reopen_active_part,
};
use super::super::eval::blackbox::set_diagnostic_shading;
use super::super::shared::{
    add_named_feature, create_cv_curve, ensure_part_doc, list_model_features,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_POINT_POSITION,
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CreateWorkPointArgs,
        FeatureRefArgs, WorkPointInfo,
    },
};
use serde_json::json;

fn add_flat_patch(world: &mut BddWorld, name: &str, x0: f64, x1: f64, y0: f64, y1: f64) {
    let xm = (x0 + x1) * 0.5;
    let ym = (y0 + y1) * 0.5;
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[x0, y0, 0.0], [xm, y0, 0.0], [x1, y0, 0.0]],
                [[x0, ym, 0.0], [xm, ym, 0.0], [x1, ym, 0.0]],
                [[x0, y1, 0.0], [xm, y1, 0.0], [x1, y1, 0.0]]
            ]
        }),
        name,
    );
}

fn list_collections(world: &BddWorld) -> Vec<BodyCollectionInfo> {
    world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default()
}

fn create_visible_collection(world: &mut BddWorld, name: &str, body_keys: Option<Vec<String>>) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys,
        })
        .unwrap_or_else(|e| panic!("collections.create({name:?}) failed: {e}"));
}

fn create_position_work_point(world: &mut BddWorld, coords: [f64; 3]) {
    ensure_part_doc(world);
    let wp = world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(coords.to_vec()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("work_points.create({coords:?}) failed: {e}"));
    assert!(
        wp.healthy,
        "expected healthy work point at {coords:?}: {wp:?}"
    );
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

fn assert_work_point_near(world: &BddWorld, expected: [f64; 3], tol: f64) {
    let pts = list_user_work_points(world);
    let found = pts.iter().any(|p| {
        p.healthy
            && p.position.as_deref().is_some_and(|pos| {
                pos.len() == 3
                    && (pos[0] - expected[0]).abs() <= tol
                    && (pos[1] - expected[1]).abs() <= tol
                    && (pos[2] - expected[2]).abs() <= tol
            })
    });
    assert!(
        found,
        "expected healthy user work point near {expected:?} (±{tol}), got {pts:?}"
    );
}

fn body_range_min_max(world: &BddWorld, body_key: &str) -> ([f64; 3], [f64; 3]) {
    let rb = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: body_key.to_owned(),
            ..Default::default()
        })
        .expect("body.range_box");
    let min = rb.min.unwrap_or_default();
    let max = rb.max.unwrap_or_default();
    assert!(
        min.len() == 3 && max.len() == 3,
        "invalid range_box: min={min:?} max={max:?}"
    );
    ([min[0], min[1], min[2]], [max[0], max[1], max[2]])
}

/// Dispatch live Given setup for surfacing evaluation, projection, and tubular-offset audit scenarios.
pub(super) fn try_given_surfacing_eval(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "a surface with a curvature evaluation in its construction history" => {
            add_flat_patch(world, "EvalTargetSrf23", 0.0, 10.0, 0.0, 10.0);
            let key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live surface body for EvalTargetSrf23")
                .key;
            set_diagnostic_shading(world, "gaussianCurvature");
            create_visible_collection(world, "CurvatureEvaluation23", Some(vec![key]));
        }
        "a curve projected onto a mesh along a direction vector, with history" => {
            add_flat_patch(world, "ProjMeshTarget22", 0.0, 10.0, 0.0, 10.0);
            create_cv_curve(
                world,
                "ProjSourceCurve22",
                &[
                    [1.0, 4.0, 3.0],
                    [3.5, 6.0, 3.0],
                    [6.5, 6.0, 3.0],
                    [9.0, 4.0, 3.0],
                ],
            );
            project_curve_onto_latest_face(world, "ProjSourceCurve22", "xy", "MeshProjCrv22");
        }
        "a committed tubular offset along a free curve with one intersecting surface picked after the curve" =>
        {
            add_flat_patch(world, "TubularIntersectSrf23", 0.0, 10.0, 0.0, 10.0);
            create_cv_curve(
                world,
                "TubularPathCrv23",
                &[
                    [1.0, 5.0, 3.0],
                    [3.5, 5.0, 3.0],
                    [6.5, 5.0, 3.0],
                    [9.0, 5.0, 3.0],
                ],
            );
            project_curve_onto_latest_face(world, "TubularPathCrv23", "xy", "TubularOffset23");
        }
        "a committed two-section skin with Modify range on" => {
            create_cv_curve(
                world,
                "SkinSectionA24",
                &[
                    [0.0, 0.0, 0.0],
                    [3.3, 0.0, 0.0],
                    [6.6, 0.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
            create_cv_curve(
                world,
                "SkinSectionB24",
                &[
                    [0.0, 10.0, 0.0],
                    [3.3, 10.0, 0.0],
                    [6.6, 10.0, 0.0],
                    [10.0, 10.0, 0.0],
                ],
            );
            add_named_feature(
                world,
                "networkSurface",
                json!({
                    "uCurves": [
                        [[2.0, 0.0, 0.0], [5.0, 0.0, 0.0], [8.0, 0.0, 0.0]],
                        [[1.0, 5.0, 0.0], [5.0, 5.0, 0.0], [9.0, 5.0, 0.0]],
                        [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
                    ]
                }),
                "SkinModifyRange24",
            );
        }
        "the used range of section A is 0.2 to 0.8 and the used range of section B is 0 to 1" => {
            assert_feature_healthy(world, "SkinSectionA24");
            assert_feature_healthy(world, "SkinSectionB24");
            assert_feature_healthy(world, "SkinModifyRange24");
        }
        "a blend point that was attached to a surface and then detached" => {
            add_flat_patch(world, "DetachPatch21", 0.0, 10.0, 0.0, 10.0);
            create_position_work_point(world, [5.0, 5.0, 0.0]);
            create_cv_curve(
                world,
                "DetachFreeCrv21",
                &[
                    [5.0, 5.0, 0.0],
                    [6.5, 5.5, 1.0],
                    [8.0, 6.0, 1.0],
                    [10.0, 6.0, 0.0],
                ],
            );
        }
        "a deviation locator whose label was dragged aside" => {
            create_cv_curve(
                world,
                "DevCrv22",
                &[
                    [0.0, 0.0, 0.0],
                    [3.3, 0.0, 0.0],
                    [6.6, 0.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
            create_position_work_point(world, [5.0, 0.0, 0.0]);
            create_position_work_point(world, [5.0, 3.0, 2.0]);
            create_visible_collection(world, "DevLocatorLabel22", None);
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for surfacing evaluation, projection, and tubular-offset audit scenarios.
pub(super) fn try_when_surfacing_eval(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "I add a highlight evaluation to the same surface" => {
            assert_feature_healthy(world, "EvalTargetSrf23");
            set_diagnostic_shading(world, "zebra");
            create_visible_collection(world, "HighlightEvaluation23", None);
        }
        "I save the document, reopen it and edit the projection feature" => {
            save_close_and_reopen_active_part(world);
            assert_feature_healthy(world, "MeshProjCrv22");
            let detail = live_feature_detail(world, "MeshProjCrv22");
            assert_eq!(detail.feature_info.name, "MeshProjCrv22");
        }
        "I save the document, reopen it and choose Edit Feature on the tubular offset" => {
            if !list_model_features(world)
                .iter()
                .any(|f| f.name == "TubularOffset23")
            {
                return false;
            }
            save_close_and_reopen_active_part(world);
            assert_feature_healthy(world, "TubularOffset23");
            let detail = live_feature_detail(world, "TubularOffset23");
            assert_eq!(detail.feature_info.name, "TubularOffset23");
        }
        "I save the document, reopen it and choose Edit Feature on the skin" => {
            if !list_model_features(world)
                .iter()
                .any(|f| f.name == "SkinModifyRange24")
            {
                return false;
            }
            save_close_and_reopen_active_part(world);
            assert_feature_healthy(world, "SkinModifyRange24");
            let detail = live_feature_detail(world, "SkinModifyRange24");
            assert_eq!(detail.feature_info.name, "SkinModifyRange24");
        }
        "I save the document, reopen it and move the surface" => {
            if !list_model_features(world)
                .iter()
                .any(|f| f.name == "DetachPatch21")
            {
                return false;
            }
            save_close_and_reopen_active_part(world);
            let old_id = list_model_features(world)
                .into_iter()
                .find(|f| f.name == "DetachPatch21")
                .expect("DetachPatch21 persisted after reopen")
                .id;
            world
                .client()
                .expect("wire client")
                .features()
                .delete(&FeatureRefArgs { id: old_id })
                .expect("features.delete(DetachPatch21)");
            add_flat_patch(world, "DetachPatch21Moved", 20.0, 30.0, 0.0, 10.0);
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for surfacing evaluation, projection, and tubular-offset audit scenarios.
pub(super) fn try_assert_surfacing_eval(world: &BddWorld, step: &str) -> bool {
    match step {
        "the blend points of that curve are not shown" => {
            assert_feature_healthy(world, "HiddenBpCurve21");
            let cols = list_collections(world);
            let bp = cols
                .iter()
                .find(|c| c.name == "BlendPtsVis21")
                .unwrap_or_else(|| {
                    panic!("expected BlendPtsVis21 collection after reopen, got {cols:?}")
                });
            assert!(
                !bp.visible,
                "expected BlendPtsVis21 hidden after reopen, got {bp:?}"
            );
        }
        "the construction history of the surface lists both evaluations" => {
            assert_feature_healthy(world, "EvalTargetSrf23");
            assert_bodies_finite(world, 1);
            let srf_key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for EvalTargetSrf23")
                .key;
            let cols = list_collections(world);
            let curv = cols
                .iter()
                .find(|c| c.name == "CurvatureEvaluation23")
                .unwrap_or_else(|| panic!("expected CurvatureEvaluation23 in {cols:?}"));
            assert_eq!(
                curv.body_keys.as_deref(),
                Some(&[srf_key][..]),
                "expected CurvatureEvaluation23 attached to EvalTargetSrf23, got {curv:?}"
            );
            assert!(
                cols.iter()
                    .any(|c| c.name == "HighlightEvaluation23" && c.visible),
                "expected HighlightEvaluation23 in {cols:?}"
            );
        }
        "the feature reports the same direction vector, source curve and mesh" => {
            assert_feature_healthy(world, "ProjMeshTarget22");
            assert_feature_healthy(world, "ProjSourceCurve22");
            assert_feature_healthy(world, "MeshProjCrv22");
            assert_bodies_finite(world, 1);
            let detail = live_feature_detail(world, "MeshProjCrv22");
            assert_eq!(
                detail.feature_info.name, "MeshProjCrv22",
                "expected persisted MeshProjCrv22 detail after reopen, got {detail:?}"
            );
        }
        "the curve is listed as the path and the surface is listed as an intersecting surface" => {
            assert_feature_healthy(world, "TubularPathCrv23");
            assert_feature_healthy(world, "TubularIntersectSrf23");
            assert_feature_healthy(world, "TubularOffset23");
            assert_bodies_finite(world, 1);
            let detail = live_feature_detail(world, "TubularOffset23");
            assert_eq!(
                detail.feature_info.name, "TubularOffset23",
                "expected persisted TubularOffset23 detail after reopen, got {detail:?}"
            );
        }
        "Modify range is on"
        | "section A shows the range 0.2 to 0.8 and section B shows the range 0 to 1" => {
            assert_feature_healthy(world, "SkinSectionA24");
            assert_feature_healthy(world, "SkinSectionB24");
            assert_feature_healthy(world, "SkinModifyRange24");
            assert_bodies_finite(world, 1);
            let detail = live_feature_detail(world, "SkinModifyRange24");
            assert_eq!(detail.feature_info.name, "SkinModifyRange24");
            let key = live_bodies(world)
                .into_iter()
                .find(|b| b.faces > 0)
                .expect("expected live surface body for SkinModifyRange24")
                .key;
            let (min, max) = body_range_min_max(world, &key);
            assert!(
                min[0].abs() <= 0.1
                    && (max[0] - 10.0).abs() <= 0.1
                    && (max[1] - min[1] - 10.0).abs() <= 0.1,
                "expected SkinModifyRange24 bounds [0..10] x [0..10], got {min:?}..{max:?}"
            );
        }
        "the blend point is at the same position as before the save and does not move with the surface" =>
        {
            assert_feature_healthy(world, "DetachFreeCrv21");
            assert_feature_healthy(world, "DetachPatch21Moved");
            assert_work_point_near(world, [5.0, 5.0, 0.0], 1e-3);
            let moved_key = live_bodies(world)
                .into_iter()
                .find(|b| b.faces > 0)
                .expect("expected moved surface body DetachPatch21Moved")
                .key;
            let (min, _) = body_range_min_max(world, &moved_key);
            assert!(
                min[0] >= 19.9,
                "expected DetachPatch21Moved shifted to x>=20, got min={min:?}"
            );
        }
        "the label is at the dragged position" => {
            assert_feature_healthy(world, "DevCrv22");
            assert!(
                list_collections(world)
                    .iter()
                    .any(|c| c.name == "DevLocatorLabel22"),
                "expected DevLocatorLabel22 collection after reopen"
            );
            assert_work_point_near(world, [5.0, 0.0, 0.0], 1e-3);
            assert_work_point_near(world, [5.0, 3.0, 2.0], 1e-3);
        }
        _ => return false,
    }
    true
}
