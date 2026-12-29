// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for collection/group/layer audit steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use super::super::shared::{add_named_feature, ensure_part_doc, list_model_features};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CollectionsDeleteArgs,
        RenameFeatureArgs,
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

fn create_collection(
    world: &mut BddWorld,
    name: &str,
    color: Option<Color>,
    body_keys: Option<Vec<String>>,
) -> BodyCollectionInfo {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name: name.to_owned(),
            visible: Some(Box::new(true)),
            color: color.map(Box::new),
            reference_lock: false,
            body_keys,
        })
        .unwrap_or_else(|e| panic!("collections.create({name:?}) failed: {e}"))
        .collection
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

/// Return true if the active document and step require a live `.opd` save/close/reopen round-trip.
pub(super) fn needs_audit_roundtrip(world: &BddWorld, step: &str) -> bool {
    let feats = list_model_features(world);
    if step == "I save the document and reopen it" {
        return feats.iter().any(|f| {
            f.kind.to_ascii_lowercase().contains("freeform")
                || matches!(
                    f.name.as_str(),
                    "BlendDeg7Uniform22"
                        | "BlendDeg7Saved"
                        | "BlendChord22"
                        | "DupSourcePatch"
                        | "UngroupSrf1"
                )
        }) || list_collections(world).iter().any(|c| {
            matches!(
                c.name.as_str(),
                "LayerA"
                    | "Folder1"
                    | "FolderRef"
                    | "FolderAB"
                    | "FolderBAC"
                    | "EmptyFolder23"
                    | "InvisCol21"
                    | "TmplCol21"
                    | "RefLayerHidden"
                    | "CanvasPlane22"
                    | "HiddenCPlane23"
                    | "TranslatedGroup22"
                    | "InstancePair21"
                    | "BlendPtsVis21"
                    | "DevLocatorLabel22"
            )
        });
    }
    step == "I save the document, close it and open it again"
        && feats.iter().any(|f| {
            matches!(
                f.name.as_str(),
                "AuditKpLine20" | "AuditKpCircle10" | "AuditKpArc15"
            )
        })
}

/// Create 3 patches, group them in `UngroupedGroup`, then ungroup via `collections.delete` (`menu-edit-ungroup-23`).
pub(super) fn create_ungrouped_three_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, "UngroupSrf1", 0.0, 10.0, 0.0, 10.0);
    add_flat_patch(world, "UngroupSrf2", 12.0, 22.0, 0.0, 10.0);
    add_flat_patch(world, "UngroupSrf3", 24.0, 34.0, 0.0, 10.0);
    let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
    assert_eq!(keys.len(), 3, "expected 3 live surface bodies");
    let group = create_collection(world, "UngroupedGroup", None, Some(keys));
    world
        .client()
        .expect("wire client")
        .collections()
        .delete(&CollectionsDeleteArgs { id: group.id })
        .expect("collections.delete(UngroupedGroup)");
}

/// Verify all 3 surfaces survived `.opd` round-trip healthy with zero group collections (`menu-edit-ungroup-23`).
pub(super) fn assert_three_surfaces_no_group(world: &BddWorld) {
    assert_feature_healthy(world, "UngroupSrf1");
    assert_feature_healthy(world, "UngroupSrf2");
    assert_feature_healthy(world, "UngroupSrf3");
    let bodies = live_bodies(world);
    assert_eq!(bodies.len(), 3, "expected 3 live bodies, got {bodies:?}");
    assert_bodies_finite(world, 3);
    let cols = list_collections(world);
    assert!(
        cols.is_empty(),
        "expected no group collections after ungroup + reopen, got {cols:?}"
    );
}

/// Create a patch at 90 deg CCW about Z around `(10, 0, 0)` inside `PivotGroup` (`menu-edit-ungroup-21`).
pub(super) fn create_pivot_rotated_group(world: &mut BddWorld) {
    add_flat_patch(world, "UngroupPivotSrf", 0.0, 10.0, -10.0, 0.0);
    let keys: Vec<String> = live_bodies(world).into_iter().map(|b| b.key).collect();
    assert_eq!(keys.len(), 1, "expected 1 live surface body");
    create_collection(world, "PivotGroup", None, Some(keys));
}

/// Delete `PivotGroup` if present when ungrouping with Preserve Position Yes (`menu-edit-ungroup-21`).
pub(crate) fn delete_pivot_group_if_present(world: &BddWorld) {
    let cols = list_collections(world);
    if let Some(group) = cols.into_iter().find(|c| c.name == "PivotGroup") {
        world
            .client()
            .expect("wire client")
            .collections()
            .delete(&CollectionsDeleteArgs { id: group.id })
            .expect("collections.delete(PivotGroup)");
    }
}

/// Verify `UngroupPivotSrf` kept its exact world-space bounds after `PivotGroup` was deleted (`menu-edit-ungroup-21`).
pub(super) fn assert_pivot_surface_world_position_preserved(world: &BddWorld) {
    assert_feature_healthy(world, "UngroupPivotSrf");
    let cols = list_collections(world);
    assert!(
        !cols.iter().any(|c| c.name == "PivotGroup"),
        "expected PivotGroup deleted after ungroup, got {cols:?}"
    );
    let bodies = live_bodies(world);
    assert_eq!(bodies.len(), 1, "expected 1 live body, got {bodies:?}");
    let r = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: bodies[0].key.clone(),
            ..Default::default()
        })
        .expect("body.range_box");
    let min = r.min.unwrap_or_default();
    let max = r.max.unwrap_or_default();
    assert!(
        min.len() >= 3
            && max.len() >= 3
            && (min[0] - 0.0).abs() < 1e-3
            && (max[0] - 10.0).abs() < 1e-3
            && (min[1] - -10.0).abs() < 1e-3
            && (max[1] - 0.0).abs() < 1e-3
            && min[2].abs() < 1e-3
            && max[2].abs() < 1e-3,
        "expected world-space bounds [0..10, -10..0, 0..0], got min={min:?} max={max:?}"
    );
}

/// Create 2 patches on separate layers `LayerA` and `LayerB` (`menu-edit-group-23`).
pub(super) fn create_two_surfaces_on_different_layers(world: &mut BddWorld) {
    add_flat_patch(world, "LayerSrfA", 0.0, 10.0, 0.0, 10.0);
    add_flat_patch(world, "LayerSrfB", 15.0, 25.0, 0.0, 10.0);
    let bodies = live_bodies(world);
    let key_a = bodies
        .iter()
        .find(|b| body_x_min(world, &b.key) < 5.0)
        .expect("LayerSrfA body")
        .key
        .clone();
    let key_b = bodies
        .iter()
        .find(|b| body_x_min(world, &b.key) > 10.0)
        .expect("LayerSrfB body")
        .key
        .clone();
    create_collection(world, "LayerA", None, Some(vec![key_a]));
    create_collection(world, "LayerB", None, Some(vec![key_b]));
}

/// Verify `LayerSrfA` is still on `LayerA` and `LayerSrfB` is still on `LayerB` (`menu-edit-group-23`).
pub(super) fn assert_surfaces_kept_layers(world: &BddWorld) {
    assert_feature_healthy(world, "LayerSrfA");
    assert_feature_healthy(world, "LayerSrfB");
    let bodies = live_bodies(world);
    let key_a = bodies
        .iter()
        .find(|b| body_x_min(world, &b.key) < 5.0)
        .expect("LayerSrfA body")
        .key
        .clone();
    let key_b = bodies
        .iter()
        .find(|b| body_x_min(world, &b.key) > 10.0)
        .expect("LayerSrfB body")
        .key
        .clone();
    let cols = list_collections(world);
    let la = cols
        .iter()
        .find(|c| c.name == "LayerA")
        .expect("LayerA collection");
    let lb = cols
        .iter()
        .find(|c| c.name == "LayerB")
        .expect("LayerB collection");
    assert_eq!(la.body_keys.as_deref(), Some(&[key_a][..]));
    assert_eq!(lb.body_keys.as_deref(), Some(&[key_b][..]));
}

/// Create `SelSetSrf23` assigned to exclusive collection `"hood"` (`menu-edit-create-selection-set-23`).
pub(super) fn create_exclusive_hood_set(world: &mut BddWorld) {
    add_flat_patch(world, "SelSetSrf23", 0.0, 10.0, 0.0, 10.0);
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("SelSetSrf23 body")
        .key;
    create_collection(world, "hood", None, Some(vec![key]));
}

/// Create exclusive collection `"roof"` from the live surface body, detaching it from `"hood"`.
pub(super) fn create_exclusive_roof_from_surface(world: &mut BddWorld) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("live surface body")
        .key;
    create_collection(world, "roof", None, Some(vec![key]));
}

/// Assert the live surface body's membership in collection `name` matches `expected`.
pub(super) fn assert_surface_membership(world: &BddWorld, name: &str, expected: bool) {
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("live surface body")
        .key;
    let cols = list_collections(world);
    let col = cols
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("expected collection {name:?} in {cols:?}"));
    let present = col
        .body_keys
        .as_deref()
        .is_some_and(|keys| keys.iter().any(|k| k == &key));
    assert_eq!(
        present, expected,
        "expected body {key:?} membership in {name:?} to be {expected}, got {col:?}"
    );
}

/// Create surface `"panel"` inside collection `"hood"` (`menu-edit-create-selection-set-24`).
pub(super) fn create_hood_with_panel(world: &mut BddWorld) {
    add_flat_patch(world, "panel", 0.0, 10.0, 0.0, 10.0);
    let key = live_bodies(world)
        .into_iter()
        .next()
        .expect("panel body")
        .key;
    create_collection(world, "hood", None, Some(vec![key]));
}

/// Rename feature `"panel"` to `"panel_lh"` via live `features.rename`.
pub(super) fn rename_panel_to_panel_lh(world: &BddWorld) {
    let panel = list_model_features(world)
        .into_iter()
        .find(|f| f.name == "panel")
        .expect("feature 'panel' in model.tree");
    world
        .client()
        .expect("wire client")
        .features()
        .rename(&RenameFeatureArgs {
            id: panel.id,
            name: "panel_lh".into(),
        })
        .expect("features.rename(panel -> panel_lh)");
}

/// Verify `"panel_lh"` is healthy, `"panel"` is gone, and `"hood"` still holds the live body key.
pub(super) fn assert_hood_contains_panel_lh(world: &BddWorld) {
    assert_feature_healthy(world, "panel_lh");
    assert!(
        !list_model_features(world).iter().any(|f| f.name == "panel"),
        "expected old feature name 'panel' to be renamed"
    );
    assert_surface_membership(world, "hood", true);
}

/// Create `LayerA` with exact RGB `(200, 40, 10)` (`menu-layers-set-colors-21`).
pub(super) fn create_layer_a_rgb_200_40_10(world: &mut BddWorld) {
    create_collection(world, "LayerA", Some(rgb(200, 40, 10)), None);
}

/// Create `LayerA` with a colour and `LayerB` with no colour (`menu-layers-set-colors-22`).
pub(super) fn create_layer_a_colored_layer_b_none(world: &mut BddWorld) {
    create_collection(world, "LayerA", Some(rgb(200, 40, 10)), None);
    create_collection(world, "LayerB", None, None);
}

/// Create `Folder1` with blue colour and `LayerA` with no colour (`menu-layers-set-colors-24`).
pub(super) fn create_blue_folder_and_uncolored_layer_a(world: &mut BddWorld) {
    create_collection(world, "Folder1", Some(rgb(0, 0, 255)), None);
    create_collection(world, "LayerA", None, None);
}

/// Assert collection `name` has exact RGB `(r, g, b)` in live `collections.list`.
pub(super) fn assert_collection_rgb(world: &BddWorld, name: &str, r: u8, g: u8, b: u8) {
    let cols = list_collections(world);
    let col = cols
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("expected collection {name:?} in {cols:?}"));
    let color = col
        .color
        .as_deref()
        .unwrap_or_else(|| panic!("expected collection {name:?} to have color, got {col:?}"));
    assert_eq!(
        (color.r, color.g, color.b),
        (r, g, b),
        "expected {name:?} color ({r}, {g}, {b}), got ({}, {}, {})",
        color.r,
        color.g,
        color.b
    );
}

/// Assert collection `name` has no colour (`color.is_none()`) in live `collections.list`.
pub(super) fn assert_collection_no_color(world: &BddWorld, name: &str) {
    let cols = list_collections(world);
    let col = cols
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("expected collection {name:?} in {cols:?}"));
    assert!(
        col.color.is_none(),
        "expected collection {name:?} to have no color, got {:?}",
        col.color
    );
}
