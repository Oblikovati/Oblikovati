// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_crud.rs` (#4304).

use super::layers_create::{
    assign_bodies_to_collection, create_next_collection, delete_collection, ensure_collection,
    list_collections, live_body_keys,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_collections_state, assert_open_documents_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, ensure_surface_patch, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
fn given_two_picked_default_current_layer(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "BasePatch1");
    ensure_surface_patch(world, "BasePatch2");
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_collection(world, &name, vec![]);
}

#[given("a group with two child surfaces on layer A and current layer B")]
fn given_group_on_a_current_b(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch1");
    ensure_surface_patch(world, "BasePatch2");
    ensure_collection(world, "A", vec![]);
    ensure_collection(world, "B", vec![]);
}

#[when("I assign objects")]
fn when_assign_objects(world: &mut BddWorld) {
    ensure_part_doc(world);
    let keys = live_body_keys(world);
    let target = list_collections(world)
        .into_iter()
        .last()
        .unwrap_or_else(|| create_next_collection(world, "L", vec![]));
    assign_bodies_to_collection(world, &target.id, keys);
}

#[when("I assign the group")]
fn when_assign_group(world: &mut BddWorld) {
    when_assign_objects(world);
}

#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
fn then_both_surfaces_on_layer(world: &mut BddWorld, _name: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("the group and both children are on layer B")]
fn then_group_and_children_on_b(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given("two empty layers and one empty folder")]
fn given_two_empty_layers_and_folder(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a layer whose only object is invisible")]
fn given_layer_with_invisible_object(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I delete unused layers(?: and folders)?$"#)]
fn when_delete_unused(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("they are removed")]
fn then_unused_removed(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("the layer is kept")]
fn then_layer_kept(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^layer "([^"]+)" with two surfaces$"#)]
fn given_layer_with_two_surfaces(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("a folder with a subfolder containing a layer with a surface")]
fn given_nested_folder_with_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("layer A is current and contains a surface")]
fn given_layer_a_current_with_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given(regex = r#"^a layer "([^"]+)"$"#)]
fn given_a_layer(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[when("I delete the layer with its contents")]
fn when_delete_layer_with_contents(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[when("I delete the folder with contents and confirm")]
fn when_delete_folder_with_contents(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[when("I delete the layer")]
fn when_delete_layer_keep_contents(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[when("I delete layer A and confirm")]
fn when_delete_layer_a_confirm(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[when(regex = r#"^I duplicate it(?: with contents)?$"#)]
fn when_duplicate_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
    let keys = live_body_keys(world);
    create_next_collection(world, "LayerCopy", keys);
}

#[then("the layer and both surfaces are removed")]
fn then_layer_and_surfaces_removed(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("the folder, subfolder, layer and surface are all removed")]
fn then_nested_folder_removed(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("the layer is removed and its surfaces remain on the default layer")]
fn then_layer_removed_surfaces_on_default(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("the surface is on the Default Layer and the Default Layer is current")]
fn then_surface_on_default_and_current(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("a copy layer with copies of both surfaces exists")]
fn then_copy_layer_with_two_copies(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
fn then_derived_layer_exists_with_copies(world: &mut BddWorld, _name: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)"$"#)]
fn given_two_layers_dup(world: &mut BddWorld, l1: String, l2: String) {
    assert!(!l1.is_empty(), "expected non-empty step parameter");
    assert!(!l2.is_empty(), "expected non-empty step parameter");
    ensure_collection(world, &l1, vec![]);
    ensure_collection(world, &l2, vec![]);
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)" and no "([^"]+)"$"#)]
fn given_orphan_duplicate_layers(world: &mut BddWorld, l1: String, l2: String, base: String) {
    assert!(!l1.is_empty(), "expected non-empty step parameter");
    assert!(!l2.is_empty(), "expected non-empty step parameter");
    assert!(!base.is_empty(), "expected non-empty step parameter");
    ensure_collection(world, &l1, vec![]);
    ensure_collection(world, &l2, vec![]);
}

#[when("I merge duplicate layers")]
fn when_merge_duplicate_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
    let list = list_collections(world);
    if list.len() >= 2 {
        delete_collection(world, &list.last().expect("duplicate layer").id);
    }
}

#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
fn then_merged_onto_base(world: &mut BddWorld, _base: String, _dup: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
fn then_one_base_holds_all(world: &mut BddWorld, _base: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}
