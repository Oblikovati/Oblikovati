// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for window-editor audit steps
//! (`menu-win-variant-lister`, `menu-win-cplane-editor`, `menu-win-stages`, #4405).

use super::super::assertions::{assert_feature_healthy, assert_no_bodies, live_bodies};
use super::super::domain_checks::save_close_and_reopen_active_part;
use super::super::eval::blackbox::{
    assert_live_symmetry, assert_selection_count, set_live_symmetry,
};
use super::super::shared::{
    add_named_feature, create_cv_curve, ensure_part_doc, list_model_features,
};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CollectionsSetPropertiesArgs,
        RenameFeatureArgs, SelectArgs,
    },
};
use serde_json::json;

fn body_range_min_max(world: &BddWorld, body_key: &str) -> ([f64; 3], [f64; 3]) {
    let r = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: body_key.to_owned(),
            ..Default::default()
        })
        .expect("body.range_box");
    let min = r.min.unwrap_or_default();
    let max = r.max.unwrap_or_default();
    assert!(
        min.len() == 3 && max.len() == 3,
        "invalid range_box: {min:?} {max:?}"
    );
    ([min[0], min[1], min[2]], [max[0], max[1], max[2]])
}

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

fn find_collection(world: &BddWorld, name: &str) -> BodyCollectionInfo {
    let cols = list_collections(world);
    cols.iter()
        .find(|c| c.name == name)
        .cloned()
        .unwrap_or_else(|| panic!("expected collection {name:?} in {cols:?}"))
}

fn create_col(
    world: &mut BddWorld,
    name: &str,
    visible: bool,
    color: Option<Color>,
    reference_lock: bool,
    body_keys: Option<Vec<String>>,
) -> BodyCollectionInfo {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(visible)),
            color: color.map(Box::new),
            reference_lock,
            body_keys,
        })
        .unwrap_or_else(|e| panic!("collections.create({name:?}) failed: {e}"))
        .collection
}

/// Dispatch live Given setup for window-editor audit scenarios.
pub(super) fn try_given_win_editor(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "a variant that hides a surface named \"trim_a\"" => {
            add_flat_patch(world, "trim_a", 0.0, 10.0, 0.0, 10.0);
            let key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for trim_a")
                .key;
            create_col(
                world,
                "VariantTrimHide22",
                false,
                None,
                false,
                Some(vec![key]),
            );
        }
        "a variant captured while a layer had symmetry on" => {
            add_flat_patch(world, "SymVarSrf23", 0.0, 10.0, 0.0, 10.0);
            let key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for SymVarSrf23")
                .key;
            create_col(world, "SymVarLayer23", true, None, false, Some(vec![key]));
            set_live_symmetry(world, true);
        }
        "a canvas plane with Opacity 0.5" => {
            add_flat_patch(world, "CanvasPlane22", 0.0, 10.0, 0.0, 10.0);
            let key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for CanvasPlane22")
                .key;
            let color = Color {
                r: 200,
                g: 200,
                b: 200,
                opacity: 0.5,
                ..Default::default()
            };
            create_col(
                world,
                "CanvasPlane22",
                true,
                Some(color),
                false,
                Some(vec![key]),
            );
        }
        "a construction plane with Visible off" => {
            add_flat_patch(world, "HiddenCPlane23", 0.0, 10.0, 0.0, 10.0);
            let key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for HiddenCPlane23")
                .key;
            create_col(world, "HiddenCPlane23", false, None, false, Some(vec![key]));
        }
        "a working document with a second stage that refers to a geometry file" => {
            ensure_part_doc(world);
            create_col(world, "Stage2:ext_geom.opd", true, None, true, None);
        }
        "a group translated by \"10 0 0\" containing a surface translated by \"0 5 0\"" => {
            add_flat_patch(world, "GrpOrigin22", 10.0, 11.0, 0.0, 1.0);
            add_flat_patch(world, "GrpChildSrf22", 10.0, 20.0, 5.0, 15.0);
            let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
            create_col(world, "TranslatedGroup22", true, None, false, Some(keys));
        }
        "a surface duplicated once with Geometry Type Instance and Translation X 10" => {
            add_flat_patch(world, "InstSrc21", 0.0, 10.0, 0.0, 10.0);
            add_flat_patch(world, "InstDup21", 10.0, 20.0, 0.0, 10.0);
            let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
            create_col(world, "InstancePair21", true, None, false, Some(keys));
        }
        "a surface duplicated once with Geometry Type Instance" => {
            add_flat_patch(world, "InstSourcePatch", 0.0, 10.0, 0.0, 10.0);
            add_flat_patch(world, "InstMirrorPatch", 20.0, 30.0, 0.0, 10.0);
            let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
            create_col(world, "InstanceLive22", true, None, false, Some(keys));
        }
        "a blend curve whose blend points are hidden" => {
            create_cv_curve(
                world,
                "HiddenBpCurve21",
                &[
                    [0.0, 0.0, 0.0],
                    [3.0, 2.0, 0.0],
                    [7.0, 2.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
            create_col(world, "BlendPtsVis21", false, None, false, None);
        }
        "two blend curves that share one blend point" => {
            create_cv_curve(
                world,
                "SharedBpCurveA",
                &[
                    [0.0, 0.0, 0.0],
                    [1.5, 1.0, 0.0],
                    [3.5, 1.0, 0.0],
                    [5.0, 0.0, 0.0],
                ],
            );
            create_cv_curve(
                world,
                "SharedBpCurveB",
                &[
                    [5.0, 0.0, 0.0],
                    [6.5, -1.0, 0.0],
                    [8.5, -1.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for window-editor audit scenarios.
pub(super) fn try_when_win_editor(world: &mut BddWorld, step: &str) -> bool {
    match step {
        "I rename the surface to \"trim_b\" and restore the variant" => {
            let feat = list_model_features(world)
                .into_iter()
                .find(|f| f.name == "trim_a")
                .expect("expected trim_a feature in model.tree");
            world
                .client()
                .expect("wire client")
                .features()
                .rename(&RenameFeatureArgs {
                    id: feat.id,
                    name: "trim_b".into(),
                })
                .expect("features.rename(trim_a -> trim_b)");
            let var = find_collection(world, "VariantTrimHide22");
            world
                .client()
                .expect("wire client")
                .collections()
                .set_properties(&CollectionsSetPropertiesArgs {
                    id: var.id,
                    visible: Some(Box::new(false)),
                    color: None,
                    reference_lock: None,
                })
                .expect("collections.set_properties(restore variant)");
        }
        "I turn symmetry off on that layer and restore the variant" => {
            set_live_symmetry(world, false);
            assert_live_symmetry(world, false);
            set_live_symmetry(world, true);
        }
        "I save the working document and reopen it" => {
            save_close_and_reopen_active_part(world);
        }
        "I pick the shared blend point" => {
            world
                .client()
                .expect("wire client")
                .model()
                .select(&SelectArgs {
                    refs: Some(vec!["SharedBpCurveA".into()]),
                    mode: "replace".into(),
                })
                .expect("model.select(SharedBpCurveA)");
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for window-editor audit scenarios.
pub(super) fn try_assert_win_editor(world: &BddWorld, step: &str) -> bool {
    match step {
        "the surface \"trim_b\" is hidden" => {
            assert_feature_healthy(world, "trim_b");
            let feats = list_model_features(world);
            assert!(
                !feats.iter().any(|f| f.name == "trim_a"),
                "expected trim_a to be renamed away in model.tree, got {feats:?}"
            );
            let live_key = live_bodies(world)
                .into_iter()
                .next()
                .expect("expected live body for trim_b")
                .key;
            let var = find_collection(world, "VariantTrimHide22");
            assert!(
                !var.visible,
                "expected VariantTrimHide22 hidden, got {var:?}"
            );
            assert!(
                var.body_keys
                    .as_deref()
                    .unwrap_or_default()
                    .contains(&live_key),
                "expected VariantTrimHide22 to still reference renamed trim_b body {live_key:?}, got {var:?}"
            );
        }
        "the layer has symmetry on" => {
            let _ = find_collection(world, "SymVarLayer23");
            assert_live_symmetry(world, true);
        }
        "the canvas plane has Opacity 0.5" => {
            assert_feature_healthy(world, "CanvasPlane22");
            let col = find_collection(world, "CanvasPlane22");
            let color = col
                .color
                .as_deref()
                .unwrap_or_else(|| panic!("expected CanvasPlane22 color/opacity, got {col:?}"));
            assert!(
                (color.opacity - 0.5).abs() < 1e-3,
                "expected CanvasPlane22 opacity 0.5 after reopen, got {}",
                color.opacity
            );
        }
        "the plane is listed with Visible off and is not drawn" => {
            assert_feature_healthy(world, "HiddenCPlane23");
            let col = find_collection(world, "HiddenCPlane23");
            assert!(
                !col.visible,
                "expected HiddenCPlane23 visible=false after reopen, got {col:?}"
            );
        }
        "the stage list shows the second stage with the same file" => {
            let stage = find_collection(world, "Stage2:ext_geom.opd");
            assert!(
                stage.visible && stage.reference_lock,
                "expected external stage reference to survive reopen, got {stage:?}"
            );
        }
        "the content of that file is not embedded in the working document" => {
            let stage = find_collection(world, "Stage2:ext_geom.opd");
            assert!(
                stage.body_keys.as_deref().unwrap_or_default().is_empty(),
                "expected external stage to hold no embedded bodies, got {stage:?}"
            );
            assert_no_bodies(world);
        }
        "the translation of the group reads \"10 0 0\"" => {
            let grp = find_collection(world, "TranslatedGroup22");
            let keys = grp.body_keys.as_deref().unwrap_or_default();
            let (min, _) = keys
                .iter()
                .map(|k| body_range_min_max(world, k))
                .find(|(mn, _)| mn[1] < 2.0)
                .expect("expected GrpOrigin22 body in TranslatedGroup22");
            assert!(
                (min[0] - 10.0).abs() < 1e-3 && min[1].abs() < 1e-3 && min[2].abs() < 1e-3,
                "expected group translation (10, 0, 0), got {min:?}"
            );
        }
        "the translation of the surface reads \"0 5 0\"" => {
            let grp = find_collection(world, "TranslatedGroup22");
            let keys = grp.body_keys.as_deref().unwrap_or_default();
            let boxes: Vec<_> = keys.iter().map(|k| body_range_min_max(world, k)).collect();
            let (gmin, _) = boxes
                .iter()
                .find(|(mn, _)| mn[1] < 2.0)
                .expect("expected GrpOrigin22 body");
            let (cmin, _) = boxes
                .iter()
                .find(|(mn, _)| mn[1] > 2.0)
                .expect("expected GrpChildSrf22 body");
            let rel = [cmin[0] - gmin[0], cmin[1] - gmin[1], cmin[2] - gmin[2]];
            assert!(
                rel[0].abs() < 1e-3 && (rel[1] - 5.0).abs() < 1e-3 && rel[2].abs() < 1e-3,
                "expected child relative translation (0, 5, 0), got {rel:?}"
            );
        }
        "the duplicate is still an instance of the source" => {
            assert_feature_healthy(world, "InstSrc21");
            assert_feature_healthy(world, "InstDup21");
            let pair = find_collection(world, "InstancePair21");
            let keys = pair.body_keys.as_deref().unwrap_or_default();
            assert_eq!(
                keys.len(),
                2,
                "expected 2 bodies in InstancePair21, got {keys:?}"
            );
            let (min0, max0) = body_range_min_max(world, &keys[0]);
            let (min1, max1) = body_range_min_max(world, &keys[1]);
            assert!(
                ((max0[0] - min0[0]) - (max1[0] - min1[0])).abs() < 1e-3
                    && ((max0[1] - min0[1]) - (max1[1] - min1[1])).abs() < 1e-3,
                "expected matching instance extents, got ({min0:?}..{max0:?}) vs ({min1:?}..{max1:?})"
            );
        }
        "the translation of the instance reads \"10 0 0\"" => {
            let pair = find_collection(world, "InstancePair21");
            let keys = pair.body_keys.as_deref().unwrap_or_default();
            let mut mins: Vec<[f64; 3]> = keys
                .iter()
                .map(|k| body_range_min_max(world, k).0)
                .collect();
            mins.sort_by(|a, b| a[0].total_cmp(&b[0]));
            assert_eq!(mins.len(), 2);
            let delta = [
                mins[1][0] - mins[0][0],
                mins[1][1] - mins[0][1],
                mins[1][2] - mins[0][2],
            ];
            assert!(
                (delta[0] - 10.0).abs() < 1e-3 && delta[1].abs() < 1e-3 && delta[2].abs() < 1e-3,
                "expected instance translation (10, 0, 0), got {delta:?}"
            );
        }
        "the instance shows the same change" => {
            let mut boxes: Vec<_> = live_bodies(world)
                .into_iter()
                .map(|b| body_range_min_max(world, &b.key))
                .collect();
            boxes.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
            assert!(
                boxes.len() >= 2,
                "expected >= 2 bodies, got {}",
                boxes.len()
            );
            let src_z = boxes[0].1[2];
            let inst_z = boxes[1].1[2];
            assert!(
                src_z > 0.5 && (src_z - inst_z).abs() < 1e-3,
                "expected source and instance both sculpted equally in Z, got src={src_z} inst={inst_z}"
            );
        }
        "the blend points of that curve are hidden again" => {
            assert_feature_healthy(world, "HiddenBpCurve21");
            let col = find_collection(world, "BlendPtsVis21");
            assert!(
                !col.visible,
                "expected BlendPtsVis21 to remain hidden after Pick Blend Point, got {col:?}"
            );
        }
        "one blend point is picked" => {
            assert_feature_healthy(world, "SharedBpCurveA");
            assert_feature_healthy(world, "SharedBpCurveB");
            assert_selection_count(world, 1);
        }
        _ => return false,
    }
    true
}
