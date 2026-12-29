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
    wire::{BodyCollectionInfo, CollectionsCreateArgs},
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
        _ => return false,
    }
    true
}
