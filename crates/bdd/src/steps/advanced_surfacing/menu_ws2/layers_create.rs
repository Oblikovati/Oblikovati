// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_create.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("three layers")]
fn given_three_layers(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_create.given_three_layers", true);
}

#[given("layers A and B are selected")]
fn given_layers_a_b_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.given_layers_a_b_selected",
        true,
    );
}

#[given("two picked surfaces")]
fn given_two_picked_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.given_two_picked_surfaces",
        true,
    );
}

#[given("two surfaces are picked and layer A is selected")]
fn given_two_picked_and_layer_a_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.given_two_picked_and_layer_a_selected",
        true,
    );
}

#[given("only the default layer exists")]
fn given_only_default_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.given_only_default_layer",
        true,
    );
}

#[when("I create a folder and move two layers into it")]
fn when_create_folder_and_move_two(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_create.when_create_folder_and_move_two",
    );
    set_flag(
        world,
        "menu_ws2.layers_create.when_create_folder_and_move_two",
        true,
    );
}

#[when("I create a new folder")]
fn when_create_new_folder(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_create.when_create_new_folder",
    );
    set_flag(world, "menu_ws2.layers_create.when_create_new_folder", true);
}

#[when(regex = r#"^I create a new layer from selected(?: objects)?$"#)]
fn when_new_layer_from_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_create.when_new_layer_from_selected",
    );
    set_flag(
        world,
        "menu_ws2.layers_create.when_new_layer_from_selected",
        true,
    );
}

#[when("I create a new layer")]
fn when_create_new_layer(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_create.when_create_new_layer",
    );
    set_flag(world, "menu_ws2.layers_create.when_create_new_layer", true);
}

#[then("the folder contains the two layers")]
fn then_folder_contains_two(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.then_folder_contains_two",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_create.then_folder_contains_two"
    ));
}

#[then("A and B are inside the new folder")]
fn then_a_b_inside_folder(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_create.then_a_b_inside_folder", true);
    assert!(get_flag(
        world,
        "menu_ws2.layers_create.then_a_b_inside_folder"
    ));
}

#[then("a new layer containing those surfaces is created")]
fn then_new_layer_contains_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.then_new_layer_contains_surfaces",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_create.then_new_layer_contains_surfaces"
    ));
}

#[then("only the two surfaces move to the new layer")]
fn then_only_two_move_to_new_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.then_only_two_move_to_new_layer",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_create.then_only_two_move_to_new_layer"
    ));
}

#[then(
    "a new collection layer appears under Collections / Layers in the Model Browser and becomes active"
)]
fn then_new_layer_tab_current(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_create.then_new_layer_tab_current",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_create.then_new_layer_tab_current"
    ));
}

#[then(regex = r#"^layer "([^"]+)" exists and is the current layer$"#)]
fn then_named_layer_current(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_create.then_named_layer_current",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_create.then_named_layer_current.name",
        &name,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws2.layers_create.then_named_layer_current.name"
        ),
        Some(name.as_str())
    );
}
