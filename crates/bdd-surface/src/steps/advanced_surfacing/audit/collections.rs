// SPDX-License-Identifier: GPL-2.0-only
//! Live wire RPC setup, actions, and verification for collection/group/layer audit steps (#4405).

use super::super::assertions::{assert_bodies_finite, assert_feature_healthy, live_bodies};
use super::super::geometry_probe::feature_body;
use super::super::shared::{add_named_feature, ensure_part_doc, list_model_features};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    types::Color,
    wire::{
        BodyCollectionInfo, BodyRangeBoxArgs, CollectionsCreateArgs, CollectionsDeleteArgs,
        CollectionsRenameArgs, CollectionsSetPropertiesArgs, RenameFeatureArgs,
    },
};
use serde_json::json;

/// Add a flat surface at z = 0 over the ranges `x` and `y` in cm.
///
/// # Example
/// `add_flat_patch(world, "HoodPanel1", [0.0, 10.0], [0.0, 10.0]);`
pub(crate) fn add_flat_patch(world: &mut BddWorld, name: &str, x: [f64; 2], y: [f64; 2]) {
    add_level_patch(world, name, [x, y], 0.0);
}

/// Add a flat surface at the height `z` over the ranges `x` and `y` in cm.
///
/// # Example
/// `add_level_patch(world, "Front", [[0.0, 10.0], [0.0, 10.0]], 2.0);`
pub(crate) fn add_level_patch(
    world: &mut BddWorld,
    name: &str,
    [[x0, x1], [y0, y1]]: [[f64; 2]; 2],
    z: f64,
) {
    let xm = (x0 + x1) * 0.5;
    let ym = (y0 + y1) * 0.5;
    let line = |y: f64| [[x0, y, z], [xm, y, z], [x1, y, z]];
    let args = json!({ "uCurves": [line(y0), line(ym), line(y1)] });
    add_named_feature(world, "networkSurface", args, name);
}

/// Add a flat surface of 12 cm by 12 cm with its middle at the origin.
///
/// # Example
/// `add_centred_patch(world, "BasePatch");`
pub(crate) fn add_centred_patch(world: &mut BddWorld, name: &str) {
    add_flat_patch(world, name, [-6.0, 6.0], [-6.0, 6.0]);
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

/// The collection `name`. A layer, a group and a selection set are collections.
///
/// # Example
/// `let hood = find_collection(world, "hood");`
pub(crate) fn find_collection(world: &BddWorld, name: &str) -> BodyCollectionInfo {
    let listed = list_collections(world);
    let found = listed.iter().find(|c| c.name == name).cloned();
    found.unwrap_or_else(|| panic!("expected collection {name:?} in {listed:?}"))
}

/// Show or hide the collection `name` through `collections.setProperties`.
///
/// # Example
/// `set_collection_visible(world, "hood", false);`
pub(crate) fn set_collection_visible(world: &BddWorld, name: &str, visible: bool) {
    let args = CollectionsSetPropertiesArgs {
        id: find_collection(world, name).id,
        visible: Some(Box::new(visible)),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let reply = client.collections().set_properties(&args);
    reply.unwrap_or_else(|e| panic!("collections.setProperties({args:?}): {e}"));
}

/// Rename the collection `old` to `new` through `collections.rename`.
///
/// # Example
/// `rename_collection(world, "L1", "body");`
pub(super) fn rename_collection(world: &BddWorld, old: &str, new: &str) {
    let args = CollectionsRenameArgs {
        id: find_collection(world, old).id,
        name: new.to_owned(),
    };
    let client = world.client().expect("wire client");
    let reply = client.collections().rename(&args);
    reply.unwrap_or_else(|e| panic!("collections.rename({args:?}): {e}"));
}

/// Reference keys of the bodies that the `features` made, in the same order.
///
/// # Example
/// `let keys = body_keys(world, &["k1", "k2"]);`
pub(crate) fn body_keys(world: &BddWorld, features: &[&str]) -> Vec<String> {
    let key = |name: &&str| feature_body(world, name).key;
    features.iter().map(key).collect()
}

/// Make one flat surface for each name, side by side, and put them in the collection `set`.
///
/// # Example
/// `create_set_of_panels(world, "hood", &["HoodPanel1", "HoodPanel2"]);`
pub(crate) fn create_set_of_panels(world: &mut BddWorld, set: &str, panels: &[&str]) {
    for (index, panel) in panels.iter().enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, panel, [start, start + 10.0], [0.0, 10.0]);
    }
    let keys = body_keys(world, panels);
    create_collection(world, set, None, Some(keys));
}

/// Add a collection of the bodies `body_keys`.
///
/// # Example
/// `create_collection(world, "hood", None, Some(keys));`
pub(crate) fn create_collection(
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

/// An opaque colour.
///
/// # Example
/// `let red = rgb(255, 0, 0);`
pub(super) fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        ..Default::default()
    }
}

/// Lowest and highest corner in cm of the box around the body that `feature` made.
///
/// # Example
/// `let [low, high] = body_box(world, "HoodPanel1");`
pub(crate) fn body_box(world: &BddWorld, feature: &str) -> [[f64; 3]; 2] {
    let args = BodyRangeBoxArgs {
        body_key: feature_body(world, feature).key,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let range = client.body().range_box(&args);
    let range = range.unwrap_or_else(|e| panic!("body.rangeBox({feature:?}): {e}"));
    [range.min, range.max].map(|corner| {
        let corner = corner.unwrap_or_default();
        <[f64; 3]>::try_from(corner).unwrap_or_else(|c| panic!("{c:?}: expected 3 coordinates"))
    })
}

/// Create 3 patches, group them in `UngroupedGroup`, then ungroup via `collections.delete` (`menu-edit-ungroup-23`).
pub(super) fn create_ungrouped_three_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, "UngroupSrf1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "UngroupSrf2", [12.0, 22.0], [0.0, 10.0]);
    add_flat_patch(world, "UngroupSrf3", [24.0, 34.0], [0.0, 10.0]);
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

/// Layers of `menu-edit-group-23`, each with the surface on it.
const LAYERED_SURFACES: [(&str, &str); 2] = [("LayerA", "LayerSrfA"), ("LayerB", "LayerSrfB")];

/// Create 2 patches on separate layers `LayerA` and `LayerB` (`menu-edit-group-23`).
pub(super) fn create_two_surfaces_on_different_layers(world: &mut BddWorld) {
    add_flat_patch(world, "LayerSrfA", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "LayerSrfB", [15.0, 25.0], [0.0, 10.0]);
    for (layer, surface) in LAYERED_SURFACES {
        let keys = body_keys(world, &[surface]);
        create_collection(world, layer, None, Some(keys));
    }
}

/// Verify `LayerSrfA` is still on `LayerA` and `LayerSrfB` is still on `LayerB` (`menu-edit-group-23`).
pub(super) fn assert_surfaces_kept_layers(world: &BddWorld) {
    for (layer, surface) in LAYERED_SURFACES {
        let found = find_collection(world, layer);
        let keys = body_keys(world, &[surface]);
        assert_eq!(found.body_keys, Some(keys), "{surface:?} on {layer:?}");
    }
}

/// Create `SelSetSrf23` assigned to exclusive collection `"hood"` (`menu-edit-create-selection-set-23`).
pub(super) fn create_exclusive_hood_set(world: &mut BddWorld) {
    add_flat_patch(world, "SelSetSrf23", [0.0, 10.0], [0.0, 10.0]);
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
    add_flat_patch(world, "panel", [0.0, 10.0], [0.0, 10.0]);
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
