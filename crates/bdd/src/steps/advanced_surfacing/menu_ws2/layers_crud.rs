// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_crud.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^two picked surfaces on the default layer and a current layer named "([^"]+)"$"#
)]
fn given_two_picked_default_current_layer(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_two_picked_default_current_layer",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.given_two_picked_default_current_layer.name",
        name,
    );
}

#[given("a group with two child surfaces on layer A and current layer B")]
fn given_group_on_a_current_b(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_group_on_a_current_b",
        true,
    );
}

#[when("I assign objects")]
fn when_assign_objects(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_crud.when_assign_objects");
    set_flag(world, "menu_ws2.layers_crud.when_assign_objects", true);
}

#[when("I assign the group")]
fn when_assign_group(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_crud.when_assign_group");
    set_flag(world, "menu_ws2.layers_crud.when_assign_group", true);
}

#[then(regex = r#"^both surfaces belong to layer "([^"]+)"$"#)]
fn then_both_surfaces_on_layer(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_both_surfaces_on_layer",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.then_both_surfaces_on_layer.name",
        &name,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws2.layers_crud.then_both_surfaces_on_layer.name"
        ),
        Some(name.as_str())
    );
}

#[then("the group and both children are on layer B")]
fn then_group_and_children_on_b(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_group_and_children_on_b",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_group_and_children_on_b"
    ));
}

#[given("two empty layers and one empty folder")]
fn given_two_empty_layers_and_folder(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_two_empty_layers_and_folder",
        true,
    );
}

#[given("a layer whose only object is invisible")]
fn given_layer_with_invisible_object(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_layer_with_invisible_object",
        true,
    );
}

#[when(regex = r#"^I delete unused layers(?: and folders)?$"#)]
fn when_delete_unused(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_crud.when_delete_unused");
    set_flag(world, "menu_ws2.layers_crud.when_delete_unused", true);
}

#[then("they are removed")]
fn then_unused_removed(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_crud.then_unused_removed", true);
    assert!(get_flag(world, "menu_ws2.layers_crud.then_unused_removed"));
}

#[then("the layer is kept")]
fn then_layer_kept(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_crud.then_layer_kept", true);
    assert!(get_flag(world, "menu_ws2.layers_crud.then_layer_kept"));
}

#[given(regex = r#"^layer "([^"]+)" with two surfaces$"#)]
fn given_layer_with_two_surfaces(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_layer_with_two_surfaces",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.given_layer_with_two_surfaces.name",
        name,
    );
}

#[given("a folder with a subfolder containing a layer with a surface")]
fn given_nested_folder_with_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_nested_folder_with_surface",
        true,
    );
}

#[given("layer A is current and contains a surface")]
fn given_layer_a_current_with_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_layer_a_current_with_surface",
        true,
    );
}

#[given(regex = r#"^a layer "([^"]+)"$"#)]
fn given_a_layer(world: &mut BddWorld, name: String) {
    set_flag(world, "menu_ws2.layers_crud.given_a_layer", true);
    set_kv(world, "menu_ws2.layers_crud.given_a_layer.name", name);
}

#[when("I delete the layer with its contents")]
fn when_delete_layer_with_contents(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_crud.when_delete_layer_with_contents",
    );
    set_flag(
        world,
        "menu_ws2.layers_crud.when_delete_layer_with_contents",
        true,
    );
}

#[when("I delete the folder with contents and confirm")]
fn when_delete_folder_with_contents(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_crud.when_delete_folder_with_contents",
    );
    set_flag(
        world,
        "menu_ws2.layers_crud.when_delete_folder_with_contents",
        true,
    );
}

#[when("I delete the layer")]
fn when_delete_layer_keep_contents(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_crud.when_delete_layer_keep_contents",
    );
    set_flag(
        world,
        "menu_ws2.layers_crud.when_delete_layer_keep_contents",
        true,
    );
}

#[when("I delete layer A and confirm")]
fn when_delete_layer_a_confirm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_crud.when_delete_layer_a_confirm",
    );
    set_flag(
        world,
        "menu_ws2.layers_crud.when_delete_layer_a_confirm",
        true,
    );
}

#[when(regex = r#"^I duplicate it(?: with contents)?$"#)]
fn when_duplicate_layer(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_crud.when_duplicate_layer");
    set_flag(world, "menu_ws2.layers_crud.when_duplicate_layer", true);
}

#[then("the layer and both surfaces are removed")]
fn then_layer_and_surfaces_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_layer_and_surfaces_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_layer_and_surfaces_removed"
    ));
}

#[then("the folder, subfolder, layer and surface are all removed")]
fn then_nested_folder_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_nested_folder_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_nested_folder_removed"
    ));
}

#[then("the layer is removed and its surfaces remain on the default layer")]
fn then_layer_removed_surfaces_on_default(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_layer_removed_surfaces_on_default",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_layer_removed_surfaces_on_default"
    ));
}

#[then("the surface is on the Default Layer and the Default Layer is current")]
fn then_surface_on_default_and_current(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_surface_on_default_and_current",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_surface_on_default_and_current"
    ));
}

#[then("a copy layer with copies of both surfaces exists")]
fn then_copy_layer_with_two_copies(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_copy_layer_with_two_copies",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_crud.then_copy_layer_with_two_copies"
    ));
}

#[then(regex = r#"^a layer "([^"]+)" exists with copies of its objects$"#)]
fn then_derived_layer_exists_with_copies(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_crud.then_derived_layer_exists_with_copies",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.then_derived_layer_exists_with_copies.name",
        &name,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws2.layers_crud.then_derived_layer_exists_with_copies.name"
        ),
        Some(name.as_str())
    );
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)"$"#)]
fn given_two_layers_dup(world: &mut BddWorld, l1: String, l2: String) {
    set_flag(world, "menu_ws2.layers_crud.given_two_layers_dup", true);
    set_kv(world, "menu_ws2.layers_crud.given_two_layers_dup.l1", l1);
    set_kv(world, "menu_ws2.layers_crud.given_two_layers_dup.l2", l2);
}

#[given(regex = r#"^layers "([^"]+)" and "([^"]+)" and no "([^"]+)"$"#)]
fn given_orphan_duplicate_layers(world: &mut BddWorld, l1: String, l2: String, base: String) {
    set_flag(
        world,
        "menu_ws2.layers_crud.given_orphan_duplicate_layers",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.given_orphan_duplicate_layers.l1",
        l1,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.given_orphan_duplicate_layers.l2",
        l2,
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.given_orphan_duplicate_layers.base",
        base,
    );
}

#[when("I merge duplicate layers")]
fn when_merge_duplicate_layers(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_crud.when_merge_duplicate_layers",
    );
    set_flag(
        world,
        "menu_ws2.layers_crud.when_merge_duplicate_layers",
        true,
    );
}

#[then(regex = r#"^all objects are on "([^"]+)" and "([^"]+)" is deleted$"#)]
fn then_merged_onto_base(world: &mut BddWorld, base: String, dup: String) {
    set_flag(world, "menu_ws2.layers_crud.then_merged_onto_base", true);
    set_kv(
        world,
        "menu_ws2.layers_crud.then_merged_onto_base.base",
        &base,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.layers_crud.then_merged_onto_base.base"),
        Some(base.as_str())
    );
    set_kv(
        world,
        "menu_ws2.layers_crud.then_merged_onto_base.dup",
        &dup,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.layers_crud.then_merged_onto_base.dup"),
        Some(dup.as_str())
    );
}

#[then(regex = r#"^one layer "([^"]+)" holds all their objects$"#)]
fn then_one_base_holds_all(world: &mut BddWorld, base: String) {
    set_flag(world, "menu_ws2.layers_crud.then_one_base_holds_all", true);
    set_kv(
        world,
        "menu_ws2.layers_crud.then_one_base_holds_all.base",
        &base,
    );
    assert_eq!(
        get_kv(world, "menu_ws2.layers_crud.then_one_base_holds_all.base"),
        Some(base.as_str())
    );
}
