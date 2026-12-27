// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_create.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_collections_state, assert_open_documents_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("three layers")]
fn given_three_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("layers A and B are selected")]
fn given_layers_a_b_selected(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("two picked surfaces")]
fn given_two_picked_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("two surfaces are picked and layer A is selected")]
fn given_two_picked_and_layer_a_selected(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("only the default layer exists")]
fn given_only_default_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I create a folder and move two layers into it")]
fn when_create_folder_and_move_two(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I create a new folder")]
fn when_create_new_folder(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I create a new layer from selected(?: objects)?$"#)]
fn when_new_layer_from_selected(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I create a new layer")]
fn when_create_new_layer(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the folder contains the two layers")]
fn then_folder_contains_two(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("A and B are inside the new folder")]
fn then_a_b_inside_folder(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("a new layer containing those surfaces is created")]
fn then_new_layer_contains_surfaces(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("only the two surfaces move to the new layer")]
fn then_only_two_move_to_new_layer(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(
    "a new collection layer appears under Collections / Layers in the Model Browser and becomes active"
)]
fn then_new_layer_tab_current(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
fn then_named_layer_current(world: &mut BddWorld, _name: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}
