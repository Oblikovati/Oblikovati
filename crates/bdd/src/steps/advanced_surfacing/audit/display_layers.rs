// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for display/layer/folder audit steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use super::super::domain_checks::save_close_and_reopen_active_part;
use super::super::shared::{add_named_feature, create_cv_curve, ensure_part_doc};
use super::blend_planarize::{
    try_assert_blend_planarize, try_given_blend_planarize, try_when_blend_planarize,
};
use super::cloud_import::{try_assert_cloud_import, try_given_cloud_import, try_when_cloud_import};
use super::collections::{assert_collection_no_color, assert_collection_rgb};
use super::orientation_planes::{
    try_assert_orientation_planes, try_given_orientation_planes, try_when_orientation_planes,
};
use super::surfacing_eval::{
    try_assert_surfacing_eval, try_given_surfacing_eval, try_when_surfacing_eval,
};
use super::win_editors::{try_assert_win_editor, try_given_win_editor, try_when_win_editor};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CollectionsDeleteArgs,
        CollectionsSetPropertiesArgs,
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

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        ..Default::default()
    }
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

fn set_col_visible(world: &BddWorld, id: &str, visible: bool) {
    world
        .client()
        .expect("wire client")
        .collections()
        .set_properties(&CollectionsSetPropertiesArgs {
            id: id.to_owned(),
            visible: Some(Box::new(visible)),
            color: None,
            reference_lock: None,
        })
        .expect("collections.set_properties(visible)");
}

fn body_x_min(world: &BddWorld, body_key: &str) -> f64 {
    let r = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: body_key.to_owned(),
            ..Default::default()
        })
        .expect("body.range_box");
    r.min.and_then(|v| v.first().copied()).unwrap_or(f64::NAN)
}

fn body_key_in_x_range(world: &BddWorld, lo: f64, hi: f64, label: &str) -> String {
    live_bodies(world)
        .into_iter()
        .find(|b| {
            let x = body_x_min(world, &b.key);
            x >= lo && x <= hi
        })
        .unwrap_or_else(|| panic!("expected live body {label} with x_min in [{lo}, {hi}]"))
        .key
}

/// Dispatch live Given setup for display/layer/folder audit scenarios.
pub(super) fn try_given_display_layer(world: &mut BddWorld, step: &str) -> bool {
    if try_given_win_editor(world, step)
        || try_given_orientation_planes(world, step)
        || try_given_surfacing_eval(world, step)
        || try_given_blend_planarize(world, step)
        || try_given_cloud_import(world, step)
    {
        return true;
    }
    match step {
        "layer A has a red colour" => {
            create_col(world, "LayerA", true, Some(rgb(220, 30, 30)), false, None);
        }
        "layer A is Pickable, layer B is Reference and layer C is Inactive" => {
            create_col(world, "LayerA", true, None, false, None);
            create_col(world, "LayerB", true, None, true, None);
            create_col(world, "LayerC", false, None, false, None);
        }
        "a folder set to Reference that contains a Pickable layer A" => {
            create_col(world, "FolderRef", true, None, true, None);
            create_col(world, "LayerA", true, None, false, None);
        }
        "a folder that contains layers A and B, and layer C outside it" => {
            add_flat_patch(world, "FolderSrfA", 0.0, 10.0, 0.0, 10.0);
            add_flat_patch(world, "FolderSrfB", 15.0, 25.0, 0.0, 10.0);
            add_flat_patch(world, "OutsideSrfC", 30.0, 40.0, 0.0, 10.0);
            let ka = body_key_in_x_range(world, -1.0, 5.0, "FolderSrfA");
            let kb = body_key_in_x_range(world, 10.0, 20.0, "FolderSrfB");
            let kc = body_key_in_x_range(world, 25.0, 35.0, "OutsideSrfC");
            create_col(world, "FolderAB", true, None, false, Some(vec![ka, kb]));
            create_col(world, "LayerC", true, None, false, Some(vec![kc]));
        }
        "a folder that contains layers A, B and C in the order B, A, C" => {
            create_col(world, "FolderBAC", true, None, false, None);
            create_col(world, "LayerB", true, None, false, None);
            create_col(world, "LayerA", true, None, false, None);
            create_col(world, "LayerC", true, None, false, None);
        }
        "a folder with no layers in it" => {
            create_col(world, "EmptyFolder23", true, None, false, None);
        }
        "an invisible surface and a visible surface" => {
            add_flat_patch(world, "InvisSrf21", 0.0, 10.0, 0.0, 10.0);
            add_flat_patch(world, "VisSrf21", 15.0, 25.0, 0.0, 10.0);
            let k_invis = body_key_in_x_range(world, -1.0, 5.0, "InvisSrf21");
            let k_vis = body_key_in_x_range(world, 10.0, 20.0, "VisSrf21");
            create_col(world, "InvisCol21", false, None, false, Some(vec![k_invis]));
            create_col(world, "VisCol21", true, None, false, Some(vec![k_vis]));
        }
        "a group of two visible surfaces" => {
            add_flat_patch(world, "GrpVisSrf1", 0.0, 10.0, 0.0, 10.0);
            add_flat_patch(world, "GrpVisSrf2", 15.0, 25.0, 0.0, 10.0);
            let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
            assert_eq!(keys.len(), 2, "expected 2 live surfaces for VisGroup23");
            create_col(world, "VisGroup23", true, None, false, Some(keys));
        }
        "a templated curve and a normal curve" => {
            create_cv_curve(
                world,
                "TmplCrv21",
                &[
                    [0.0, 0.0, 0.0],
                    [3.0, 1.0, 0.0],
                    [6.0, 1.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
            create_cv_curve(
                world,
                "NormCrv21",
                &[
                    [0.0, 5.0, 0.0],
                    [3.0, 6.0, 0.0],
                    [6.0, 6.0, 0.0],
                    [10.0, 5.0, 0.0],
                ],
            );
            create_col(world, "TmplCol21", true, None, true, None);
            create_col(world, "NormCol21", true, None, false, None);
        }
        "a curve that is templated and invisible" => {
            create_cv_curve(
                world,
                "TmplInvisCrv22",
                &[
                    [0.0, 0.0, 0.0],
                    [3.0, 1.0, 0.0],
                    [6.0, 1.0, 0.0],
                    [10.0, 0.0, 0.0],
                ],
            );
            create_col(world, "TmplInvisCol22", false, None, true, None);
        }
        "a referenced file with one of its layers hidden and another given a local colour" => {
            create_col(world, "RefLayerHidden", false, None, false, None);
            create_col(
                world,
                "RefLayerColored",
                true,
                Some(rgb(40, 140, 220)),
                false,
                None,
            );
        }
        _ => return false,
    }
    true
}

/// Dispatch live When actions for display/layer/folder audit scenarios.
pub(super) fn try_when_display_layer(world: &mut BddWorld, step: &str) -> bool {
    if try_when_win_editor(world, step)
        || try_when_orientation_planes(world, step)
        || try_when_surfacing_eval(world, step)
        || try_when_blend_planarize(world, step)
        || try_when_cloud_import(world, step)
    {
        return true;
    }
    match step {
        "I clear the layer colours, save the document and reopen it" => {
            let cols = list_collections(world);
            for col in cols {
                if col.color.is_some() {
                    world
                        .client()
                        .expect("wire client")
                        .collections()
                        .delete(&CollectionsDeleteArgs { id: col.id })
                        .expect("collections.delete(clear color)");
                    create_col(
                        world,
                        &col.name,
                        col.visible,
                        None,
                        col.reference_lock,
                        col.body_keys,
                    );
                }
            }
            save_close_and_reopen_active_part(world);
        }
        "I make the group invisible and then visible again" => {
            let group = find_collection(world, "VisGroup23");
            set_col_visible(world, &group.id, false);
            assert!(
                !find_collection(world, "VisGroup23").visible,
                "expected VisGroup23 hidden after set_properties(false)"
            );
            set_col_visible(world, &group.id, true);
        }
        "I save the document, reopen it and make the curve visible" => {
            save_close_and_reopen_active_part(world);
            let col = find_collection(world, "TmplInvisCol22");
            assert!(
                !col.visible && col.reference_lock,
                "expected TmplInvisCol22 invisible+templated after reopen, got {col:?}"
            );
            set_col_visible(world, &col.id, true);
        }
        _ => return false,
    }
    true
}

/// Dispatch live Then assertions for display/layer/folder audit scenarios.
pub(super) fn try_assert_display_layer(world: &BddWorld, step: &str) -> bool {
    if try_assert_win_editor(world, step)
        || try_assert_orientation_planes(world, step)
        || try_assert_surfacing_eval(world, step)
        || try_assert_blend_planarize(world, step)
        || try_assert_cloud_import(world, step)
    {
        return true;
    }
    match step {
        "layer A has the colour red 200, green 40, blue 10" => {
            assert_collection_rgb(world, "LayerA", 200, 40, 10);
        }
        "layer A has its colour and layer B has no colour" => {
            assert_collection_rgb(world, "LayerA", 200, 40, 10);
            assert_collection_no_color(world, "LayerB");
        }
        "the folder has the blue colour and layer A has no colour of its own" => {
            assert_collection_rgb(world, "Folder1", 0, 0, 255);
            assert_collection_no_color(world, "LayerA");
        }
        "layer A has no colour" => assert_collection_no_color(world, "LayerA"),
        "layer A is Pickable, layer B is Reference and layer C is Inactive" => {
            let la = find_collection(world, "LayerA");
            let lb = find_collection(world, "LayerB");
            let lc = find_collection(world, "LayerC");
            assert!(la.visible && !la.reference_lock, "LayerA Pickable: {la:?}");
            assert!(lb.visible && lb.reference_lock, "LayerB Reference: {lb:?}");
            assert!(!lc.visible, "LayerC Inactive: {lc:?}");
        }
        "the folder is Reference and layer A is stored as Pickable" => {
            let folder = find_collection(world, "FolderRef");
            let la = find_collection(world, "LayerA");
            assert!(
                folder.visible && folder.reference_lock,
                "FolderRef Reference: {folder:?}"
            );
            assert!(la.visible && !la.reference_lock, "LayerA Pickable: {la:?}");
        }
        "the folder contains A and B, and C is outside it" => {
            assert_feature_healthy(world, "FolderSrfA");
            assert_feature_healthy(world, "FolderSrfB");
            assert_feature_healthy(world, "OutsideSrfC");
            let ka = body_key_in_x_range(world, -1.0, 5.0, "FolderSrfA");
            let kb = body_key_in_x_range(world, 10.0, 20.0, "FolderSrfB");
            let kc = body_key_in_x_range(world, 25.0, 35.0, "OutsideSrfC");
            let folder = find_collection(world, "FolderAB");
            let outside = find_collection(world, "LayerC");
            let fkeys = folder.body_keys.as_deref().unwrap_or_default();
            assert!(fkeys.contains(&ka) && fkeys.contains(&kb) && !fkeys.contains(&kc));
            assert_eq!(outside.body_keys.as_deref(), Some(&[kc][..]));
        }
        "the folder lists its layers in the order B, A, C" => {
            let names: Vec<String> = list_collections(world)
                .into_iter()
                .map(|c| c.name)
                .collect();
            assert_eq!(names, vec!["FolderBAC", "LayerB", "LayerA", "LayerC"]);
        }
        "the folder exists and is empty" => {
            let folder = find_collection(world, "EmptyFolder23");
            assert!(
                folder.body_keys.as_deref().unwrap_or_default().is_empty(),
                "expected EmptyFolder23 empty, got {folder:?}"
            );
        }
        "the first surface is not drawn" => {
            assert_feature_healthy(world, "InvisSrf21");
            let k_invis = body_key_in_x_range(world, -1.0, 5.0, "InvisSrf21");
            let col = find_collection(world, "InvisCol21");
            assert!(!col.visible, "expected InvisCol21 hidden, got {col:?}");
            assert_eq!(col.body_keys.as_deref(), Some(&[k_invis][..]));
        }
        "the second surface is drawn" => {
            assert_feature_healthy(world, "VisSrf21");
            let k_vis = body_key_in_x_range(world, 10.0, 20.0, "VisSrf21");
            let col = find_collection(world, "VisCol21");
            assert!(col.visible, "expected VisCol21 visible, got {col:?}");
            assert_eq!(col.body_keys.as_deref(), Some(&[k_vis][..]));
        }
        "both surfaces are drawn" => {
            assert_feature_healthy(world, "GrpVisSrf1");
            assert_feature_healthy(world, "GrpVisSrf2");
            assert_bodies_finite(world, 2);
            let group = find_collection(world, "VisGroup23");
            assert!(group.visible, "expected VisGroup23 visible, got {group:?}");
            assert_eq!(group.body_keys.as_deref().map(<[_]>::len), Some(2));
        }
        "the first curve is templated" => {
            assert_feature_healthy(world, "TmplCrv21");
            let col = find_collection(world, "TmplCol21");
            assert!(col.visible && col.reference_lock, "TmplCol21: {col:?}");
        }
        "the second curve is normal" => {
            assert_feature_healthy(world, "NormCrv21");
            let col = find_collection(world, "NormCol21");
            assert!(col.visible && !col.reference_lock, "NormCol21: {col:?}");
        }
        "the curve is drawn as reference and is still templated" => {
            assert_feature_healthy(world, "TmplInvisCrv22");
            let col = find_collection(world, "TmplInvisCol22");
            assert!(col.visible && col.reference_lock, "TmplInvisCol22: {col:?}");
        }
        "the first layer of the reference is hidden" => {
            let col = find_collection(world, "RefLayerHidden");
            assert!(!col.visible, "RefLayerHidden: {col:?}");
        }
        "the second layer of the reference shows the local colour" => {
            let col = find_collection(world, "RefLayerColored");
            assert!(col.visible, "RefLayerColored: {col:?}");
            assert_collection_rgb(world, "RefLayerColored", 40, 140, 220);
        }
        _ => return false,
    }
    true
}
