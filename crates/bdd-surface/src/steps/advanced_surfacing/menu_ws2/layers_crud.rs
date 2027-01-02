// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_crud.rs` (#4304).

use super::layer_checks::{
    assert_layer_holds, assert_no_layer, pick_surfaces, picked_keys, surfaces_on,
};
use super::layers_create::{
    assign_bodies_to_collection, delete_collection, ensure_collection, list_collections,
    live_body_keys,
};
use crate::steps::advanced_surfacing::assertions::assert_no_bodies;
use crate::steps::advanced_surfacing::audit::{
    collections::{add_flat_patch, body_keys},
    saved_visibility::hide_surface,
};
use crate::steps::advanced_surfacing::layer_rows::{assert_no_rows, folder_of, select_layers};
use crate::steps::advanced_surfacing::shared::{click_ui_widget, start_named_tool};
use crate::steps::advanced_surfacing::tree_rows::assert_group_below;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Surfaces that the steps put on a layer.
const SURFACES: [&str; 2] = ["LayerSurface1", "LayerSurface2"];
const EMPTY_LAYERS: [&str; 2] = ["Empty1", "Empty2"];
const EMPTY_FOLDER: &str = "EmptyFolder";
/// A folder, the folder in it, and the layer in that folder.
const NESTED: [&str; 3] = ["OuterFolder", "InnerFolder", "NestedLayer"];
const DEFAULT_LAYER: &str = "Default";

#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
fn given_two_picked_default_current_layer(world: &mut BddWorld, name: String) {
    add_two_surfaces(world);
    ensure_collection(world, &name, vec![]);
    assert_layer_holds(world, &name, &[]);
}

/// Add the two surfaces and pick them.
fn add_two_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, SURFACES[1], [15.0, 25.0], [0.0, 10.0]);
    pick_surfaces(world, &SURFACES);
}

#[given("a group with two child surfaces on layer A and current layer B")]
fn given_group_on_a_current_b(world: &mut BddWorld) {
    add_two_surfaces(world);
    let keys = live_body_keys(world);
    ensure_collection(world, "A", keys);
    ensure_collection(world, "B", vec![]);
}

#[when("I assign objects")]
fn when_assign_objects(world: &mut BddWorld) {
    let picked = picked_keys(world);
    let layers = list_collections(world);
    let target = layers.last().expect("a current layer");
    assign_bodies_to_collection(world, &target.id, picked);
}

#[when("I assign the group")]
fn when_assign_group(world: &mut BddWorld) {
    when_assign_objects(world);
}

#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
fn then_both_surfaces_on_layer(world: &mut BddWorld, name: String) {
    assert_layer_holds(world, &name, &SURFACES);
}

/// A group in the application is a layer, thus layer B can hold the surfaces and not their group.
#[then("the group and both children are on layer B")]
fn then_group_and_children_on_b(world: &mut BddWorld) {
    assert_layer_holds(world, "B", &SURFACES);
    assert_group_below(world, "B", &SURFACES);
}

#[given("two empty layers and one empty folder")]
fn given_two_empty_layers_and_folder(world: &mut BddWorld) {
    for name in EMPTY_LAYERS {
        ensure_collection(world, name, vec![]);
    }
    folder_of(world, EMPTY_FOLDER, &[]);
}

#[given("a layer whose only object is invisible")]
fn given_layer_with_invisible_object(world: &mut BddWorld) {
    add_flat_patch(world, SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    hide_surface(world, SURFACES[0]);
    let keys = live_body_keys(world);
    ensure_collection(world, "HiddenOnly", keys);
}

#[when(regex = r#"^I delete unused layers(?: and folders)?$"#)]
fn when_delete_unused(world: &mut BddWorld) {
    start_named_tool(world, "Delete Unused Layers and Folders");
}

#[then("they are removed")]
fn then_unused_removed(world: &mut BddWorld) {
    for name in EMPTY_LAYERS {
        assert_no_layer(world, name);
    }
    assert_no_rows(world, &[EMPTY_LAYERS[0], EMPTY_LAYERS[1], EMPTY_FOLDER]);
}

#[then("the layer is kept")]
fn then_layer_kept(world: &mut BddWorld) {
    assert_layer_holds(world, "HiddenOnly", &SURFACES[..1]);
}

#[given(regex = r#"^layer "([^"]+)" with two surfaces$"#)]
fn given_layer_with_two_surfaces(world: &mut BddWorld, name: String) {
    add_two_surfaces(world);
    let keys = live_body_keys(world);
    ensure_collection(world, &name, keys);
    assert_layer_holds(world, &name, &SURFACES);
}

#[given("a folder with a subfolder containing a layer with a surface")]
fn given_nested_folder_with_surface(world: &mut BddWorld) {
    let [outer, inner, layer] = NESTED;
    add_flat_patch(world, SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    let keys = live_body_keys(world);
    ensure_collection(world, layer, keys);
    folder_of(world, inner, &[layer]);
    folder_of(world, outer, &[inner]);
}

#[given("layer A is current and contains a surface")]
fn given_layer_a_current_with_surface(world: &mut BddWorld) {
    add_flat_patch(world, SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    let keys = live_body_keys(world);
    ensure_collection(world, "A", keys);
}

#[given(regex = r#"^a layer "([^"]+)"$"#)]
fn given_a_layer(world: &mut BddWorld, name: String) {
    given_layer_with_two_surfaces(world, name);
}

#[when("I delete the layer with its contents")]
fn when_delete_layer_with_contents(world: &mut BddWorld) {
    delete_with_contents(world, "body");
}

/// The command asks before it deletes, thus the user confirms.
fn delete_with_contents(world: &mut BddWorld, row: &str) {
    let before = live_body_keys(world).len();
    select_layers(world, &[row]);
    start_named_tool(world, "Delete Layers Folders and Contents");
    expect::dialog_open(world, true);
    assert_eq!(live_body_keys(world).len(), before, "before the answer");
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[when("I delete the folder with contents and confirm")]
fn when_delete_folder_with_contents(world: &mut BddWorld) {
    delete_with_contents(world, NESTED[0]);
}

#[when("I delete the layer")]
fn when_delete_layer_keep_contents(world: &mut BddWorld) {
    let layers = list_collections(world);
    let layer = layers.last().expect("a layer to delete");
    delete_collection(world, &layer.id);
}

#[when("I delete layer A and confirm")]
fn when_delete_layer_a_confirm(world: &mut BddWorld) {
    when_delete_layer_keep_contents(world);
}

#[when(regex = r#"^I duplicate it(?: with contents)?$"#)]
fn when_duplicate_layer(world: &mut BddWorld) {
    select_layers(world, &["body"]);
    start_named_tool(world, "Duplicate Layers and Contents");
}

#[then("the layer and both surfaces are removed")]
#[then("the folder, subfolder, layer and surface are all removed")]
fn then_layers_and_surfaces_removed(world: &mut BddWorld) {
    let layers = list_collections(world);
    assert!(layers.is_empty(), "expected no layer, got {layers:?}");
    assert_no_rows(world, &NESTED);
    assert_no_bodies(world);
}

#[then("the layer is removed and its surfaces remain on the default layer")]
fn then_layer_removed_surfaces_on_default(world: &mut BddWorld) {
    assert_no_layer(world, "body");
    assert_layer_holds(world, DEFAULT_LAYER, &SURFACES);
}

#[then("the surface is on the Default Layer and the Default Layer is current")]
fn then_surface_on_default_and_current(world: &mut BddWorld) {
    assert_no_layer(world, "A");
    assert_layer_holds(world, DEFAULT_LAYER, &SURFACES[..1]);
}

#[then("a copy layer with copies of both surfaces exists")]
fn then_copy_layer_with_two_copies(world: &mut BddWorld) {
    assert_copied_layer(world, "body#2");
}

/// The layer `copy` holds two surfaces, and the layer "body" still has its own two.
fn assert_copied_layer(world: &BddWorld, copy: &str) {
    assert_layer_holds(world, "body", &SURFACES);
    let copies = surfaces_on(world, copy);
    assert_eq!(copies.len(), 2, "expected two copies, got {copies:?}");
}

#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
fn then_derived_layer_exists_with_copies(world: &mut BddWorld, name: String) {
    assert_copied_layer(world, &name);
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)"$"#)]
fn given_two_layers_dup(world: &mut BddWorld, first: String, second: String) {
    add_two_surfaces(world);
    for (layer, surface) in [first, second].iter().zip(SURFACES) {
        let keys = body_keys(world, &[surface]);
        ensure_collection(world, layer, keys);
    }
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)" and no "([^"]+)"$"#)]
fn given_orphan_duplicate_layers(world: &mut BddWorld, l1: String, l2: String, base: String) {
    given_two_layers_dup(world, l1, l2);
    assert_no_layer(world, &base);
}

#[when("I merge duplicate layers")]
fn when_merge_duplicate_layers(world: &mut BddWorld) {
    start_named_tool(world, "Merge Duplicate Layers");
}

#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
fn then_merged_onto_base(world: &mut BddWorld, base: String, duplicate: String) {
    assert_no_layer(world, &duplicate);
    assert_layer_holds(world, &base, &SURFACES);
}

#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
fn then_one_base_holds_all(world: &mut BddWorld, base: String) {
    assert_eq!(list_collections(world).len(), 1, "expected one layer");
    assert_layer_holds(world, &base, &SURFACES);
}
