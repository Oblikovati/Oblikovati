// SPDX-License-Identifier: GPL-2.0-only
//! Checks which surfaces the live document has on a layer (#4405).

use super::layers_create::list_collections;
use crate::{
    steps::advanced_surfacing::{
        assertions::live_bodies,
        audit::collections::{add_flat_patch, body_keys},
        tree_rows::assert_only_chosen,
    },
    world::BddWorld,
};
use oblikovati_api::wire::SelectArgs;

/// The surface that a check adds without a layer.
const NEW_SURFACE: &str = "NewSurface";

/// Names of the features whose surfaces are on the layer `layer`, in alphabetical order.
pub(super) fn surfaces_on(world: &BddWorld, layer: &str) -> Vec<String> {
    let layers = list_collections(world);
    let found = layers.iter().find(|c| c.name == layer);
    let found = found.unwrap_or_else(|| panic!("expected layer {layer:?}, got {layers:?}"));
    let keys = found.body_keys.clone().unwrap_or_default();
    let bodies = live_bodies(world);
    let on_layer = bodies.into_iter().filter(|b| keys.contains(&b.key));
    let mut names: Vec<String> = on_layer.map(|b| b.feature_name).collect();
    names.sort();
    names
}

/// The layer `layer` holds the surfaces `wanted`, which are in alphabetical order, and no other.
///
/// # Example
/// `assert_layer_holds(world, "body", &["BasePatch1", "BasePatch2"]);`
pub(super) fn assert_layer_holds(world: &BddWorld, layer: &str, wanted: &[&str]) {
    let read = surfaces_on(world, layer);
    assert_eq!(read, wanted, "surfaces on layer {layer:?}");
}

/// A new surface goes to the layer `layer` when nobody names a layer for it: that is what an active
/// layer does for a user.
///
/// # Example
/// `assert_layer_is_active(world, "L1");`
pub(super) fn assert_layer_is_active(world: &mut BddWorld, layer: &str) {
    let before = surfaces_on(world, layer);
    add_flat_patch(world, NEW_SURFACE, [60.0, 70.0], [0.0, 10.0]);
    let mut wanted: Vec<&str> = before.iter().map(String::as_str).collect();
    wanted.push(NEW_SURFACE);
    wanted.sort_unstable();
    let read = surfaces_on(world, layer);
    assert_eq!(read, wanted, "surfaces on the active layer {layer:?}");
}

/// In the Model Browser the rows of the layers `wanted` are selected, and no other layer row.
///
/// # Example
/// `assert_only_layers_selected(world, &["L3", "L4"]);`
pub(super) fn assert_only_layers_selected(world: &BddWorld, wanted: &[&str]) {
    let layers = list_collections(world).into_iter();
    let names: Vec<String> = layers.map(|layer| layer.name).collect();
    assert_only_chosen(world, &names, wanted);
}

/// No layer of the document has the name `layer`.
///
/// # Example
/// `assert_no_layer(world, "body#2");`
pub(super) fn assert_no_layer(world: &BddWorld, layer: &str) {
    let layers = list_collections(world);
    let found = layers.iter().any(|c| c.name == layer);
    assert!(!found, "expected no layer {layer:?}, got {layers:?}");
}

/// Select the surfaces that the `features` made, and no other object.
///
/// # Example
/// `pick_surfaces(world, &["BasePatch1", "BasePatch2"]);`
pub(super) fn pick_surfaces(world: &BddWorld, features: &[&str]) {
    let args = SelectArgs {
        refs: Some(body_keys(world, features)),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args);
    let picked = picked.unwrap_or_else(|e| panic!("model.select({args:?}): {e}"));
    assert_eq!(picked.refs, args.refs, "selected surfaces");
}

/// Reference keys of the selected objects.
///
/// # Example
/// `let keys = picked_keys(world);`
pub(super) fn picked_keys(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("wire client");
    let selection = client.model().selection().expect("model.selection");
    selection.refs.unwrap_or_default()
}
