// SPDX-License-Identifier: GPL-2.0-only
//! Checks which surfaces the live document has on a layer (#4405).

use super::layers_create::list_collections;
use crate::{
    steps::advanced_surfacing::{assertions::live_bodies, audit::collections::body_keys},
    world::BddWorld,
};
use oblikovati_api::wire::SelectArgs;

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
