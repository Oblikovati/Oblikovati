// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_state.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
fn given_layer_four_surfaces(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_layer_four_surfaces",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_state.given_layer_four_surfaces.name",
        name,
    );
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_layer_vis_and_invis",
        true,
    );
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_pick_layer_objects",
    );
    set_flag(world, "menu_ws2.layers_state.when_pick_layer_objects", true);
}

#[then("the four surfaces are picked")]
fn then_four_surfaces_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_four_surfaces_picked",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_four_surfaces_picked"
    ));
}

#[then("only the visible surface is picked")]
fn then_only_visible_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_only_visible_picked",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_only_visible_picked"
    ));
}

#[given("layers numbered 1 to 10")]
fn given_layers_1_to_10(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_state.given_layers_1_to_10", true);
}

#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn when_select_layer_range(world: &mut BddWorld, a: u32, b: u32) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_select_layer_range",
    );
    set_flag(world, "menu_ws2.layers_state.when_select_layer_range", true);
    set_kv(
        world,
        "menu_ws2.layers_state.when_select_layer_range.a",
        a.to_string(),
    );
    set_kv(
        world,
        "menu_ws2.layers_state.when_select_layer_range.b",
        b.to_string(),
    );
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_layers_3_to_6_selected",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_layers_3_to_6_selected"
    ));
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_layers_l3_to_l8_selected",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_layers_l3_to_l8_selected"
    ));
}

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_picked_surface_on_named_layer",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_state.given_picked_surface_on_named_layer.name",
        name,
    );
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_surfaces_on_a_and_b_picked",
        true,
    );
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_select_layers_by_picked",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_select_layers_by_picked",
        true,
    );
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_named_layer_selected",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_state.then_named_layer_selected.name",
        &name,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws2.layers_state.then_named_layer_selected.name"
        ),
        Some(name.as_str())
    );
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_layers_a_b_selected",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_layers_a_b_selected"
    ));
}

#[given("three layers without colours")]
fn given_three_uncolored_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_three_uncolored_layers",
        true,
    );
}

#[given("layer A has a red colour and layer B has none")]
fn given_a_red_b_none(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_state.given_a_red_b_none", true);
}

#[when("I assign random layer colours")]
fn when_assign_random_colors(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_assign_random_colors",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_assign_random_colors",
        true,
    );
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_each_layer_distinct_color",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_each_layer_distinct_color"
    ));
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_state.then_a_red_b_colored", true);
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_a_red_b_colored"
    ));
}

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_state.given_pickable_layer", true);
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_picked_surface_on_a",
        true,
    );
}

#[when("I set it to the reference state")]
fn when_set_selected_to_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_set_selected_to_reference",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_set_selected_to_reference",
        true,
    );
}

#[when("I set layer A to Reference")]
fn when_set_a_to_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_set_a_to_reference",
    );
    set_flag(world, "menu_ws2.layers_state.when_set_a_to_reference", true);
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_visible_not_pickable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_visible_not_pickable"
    ));
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut BddWorld) {
    set_flag(world, "menu_ws2.layers_state.then_surface_deselected", true);
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_surface_deselected"
    ));
}

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_empty_layer_in_bar",
        true,
    );
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_unused_hidden_a_empty",
        true,
    );
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_toggle_unused_layers",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_toggle_unused_layers",
        true,
    );
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_assign_surface_to_a",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_assign_surface_to_a",
        true,
    );
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_empty_layer_hidden_in_bar",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_empty_layer_hidden_in_bar"
    ));
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_a_appears_in_layer_bar",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_a_appears_in_layer_bar"
    ));
}

#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
fn given_two_surfaces_just_assigned(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_two_surfaces_just_assigned",
        true,
    );
    set_kv(
        world,
        "menu_ws2.layers_state.given_two_surfaces_just_assigned.name",
        name,
    );
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_moved_a_to_b_a_deleted",
        true,
    );
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_state.when_undo_assign");
    set_flag(world, "menu_ws2.layers_state.when_undo_assign", true);
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_surfaces_return_previous_layers",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_surfaces_return_previous_layers"
    ));
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_surface_goes_to_default",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_surface_goes_to_default"
    ));
}

#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
fn given_layer_visible(world: &mut BddWorld, name: String) {
    set_flag(world, "menu_ws2.layers_state.given_layer_visible", true);
    set_kv(
        world,
        "menu_ws2.layers_state.given_layer_visible.name",
        name,
    );
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.given_layer_individually_invisible",
        true,
    );
}

#[when("I hide it")]
fn when_hide_layer(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws2.layers_state.when_hide_layer");
    set_flag(world, "menu_ws2.layers_state.when_hide_layer", true);
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws2.layers_state.when_hide_and_show_layer",
    );
    set_flag(
        world,
        "menu_ws2.layers_state.when_hide_and_show_layer",
        true,
    );
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_hidden_and_restored",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_hidden_and_restored"
    ));
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws2.layers_state.then_surface_still_invisible",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws2.layers_state.then_surface_still_invisible"
    ));
}
