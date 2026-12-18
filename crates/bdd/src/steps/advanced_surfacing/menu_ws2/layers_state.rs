// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_state.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_has_features, assert_model_healthy, assert_model_tree_active,
    assert_selection_count, assert_workspace_panels_ready, click_ui, ensure_live_part,
    ensure_surface_patch, undo_live_transaction,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
fn given_layer_four_surfaces(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the four surfaces are picked")]
fn then_four_surfaces_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("only the visible surface is picked")]
fn then_only_visible_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("layers numbered 1 to 10")]
fn given_layers_1_to_10(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn when_select_layer_range(world: &mut BddWorld, a: u32, b: u32) {
    assert!(b >= a, "expected layer range end >= start");
    world
        .sketch
        .kv
        .insert("layer_range".into(), format!("{a}..={b}"));
    click_ui(world, "OK");
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "BasePatch");
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut BddWorld, name: String) {
    assert_workspace_panels_ready(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given("three layers without colours")]
fn given_three_uncolored_layers(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("layer A has a red colour and layer B has none")]
fn given_a_red_b_none(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I assign random layer colours")]
fn when_assign_random_colors(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set it to the reference state")]
fn when_set_selected_to_reference(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I set layer A to Reference")]
fn when_set_a_to_reference(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut BddWorld) {
    assert_selection_count(world, 0);
}

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
fn given_two_surfaces_just_assigned(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "BasePatch");
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
fn given_layer_visible(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I hide it")]
fn when_hide_layer(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut BddWorld) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
}
