// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_state.rs` (#4304).

use super::layer_checks::{
    assert_layer_holds, assert_only_layers_selected, pick_surfaces, picked_keys,
};
use super::layers_create::{
    assign_bodies_to_collection, create_next_collection, delete_collection, ensure_collection,
    list_collections, live_body_keys, set_collection_props,
};
use crate::steps::advanced_surfacing::audit::{
    collections::{add_centred_patch, add_flat_patch, body_keys, create_set_of_panels},
    drawn_panels::{assert_drawn, click_panel},
    saved_visibility::hide_surface,
};
use crate::steps::advanced_surfacing::eval::blackbox::{ensure_part_doc, undo_live_transaction};
use crate::steps::advanced_surfacing::layer_rows::{assert_no_rows, assert_row, select_layers};
use crate::steps::advanced_surfacing::nav_pick::view_pick::assert_reported;
use crate::steps::advanced_surfacing::shared::start_named_tool;
use crate::steps::advanced_surfacing::tool_windows::{choose_in_tool, fill_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::Color;

/// Surfaces that the steps put on a layer, and the layers that hold them before an assignment.
const PANEL: &str = "LayerPanel1";
const SECOND_PANEL: &str = "LayerPanel2";
/// A layer and its surface that a step does not pick.
const OTHER_LAYER: &str = "OtherLayer";
const OTHER_PANEL: &str = "OtherPanel";
const LAYER_OF_FOUR: [&str; 4] = ["Layered1", "Layered2", "Layered3", "Layered4"];
const PREVIOUS_LAYERS: [(&str, &str); 2] = [("Old1", PANEL), ("Old2", SECOND_PANEL)];

#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
fn given_layer_four_surfaces(world: &mut BddWorld, name: String) {
    create_set_of_panels(world, &name, &LAYER_OF_FOUR);
    assert_layer_holds(world, &name, &LAYER_OF_FOUR);
    add_flat_patch(world, OTHER_PANEL, [0.0, 10.0], [30.0, 40.0]);
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut BddWorld) {
    create_set_of_panels(world, "MixedVisLayer", &[PANEL, SECOND_PANEL]);
    hide_surface(world, SECOND_PANEL);
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut BddWorld) {
    let layer = list_collections(world).pop().expect("a layer").name;
    select_layers(world, &[&layer]);
    start_named_tool(world, "Pick Layer Objects");
}

#[then("the four surfaces are picked")]
fn then_four_surfaces_picked(world: &mut BddWorld) {
    assert_reported(world, &LAYER_OF_FOUR);
}

#[then("only the visible surface is picked")]
fn then_only_visible_picked(world: &mut BddWorld) {
    assert_reported(world, &[PANEL]);
}

#[given("layers numbered 1 to 10")]
fn given_layers_1_to_10(world: &mut BddWorld) {
    ensure_part_doc(world);
    for i in 1..=10 {
        ensure_collection(world, &format!("L{i}"), vec![]);
    }
}

#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn when_select_layer_range(world: &mut BddWorld, first: u32, last: u32) {
    // One of the scenarios names the layers L3 to L8 without a step that makes them.
    if list_collections(world).is_empty() {
        given_layers_1_to_10(world);
    }
    let ends = [first, last].map(|end| end.to_string());
    fill_tool(
        world,
        "Layer Range",
        &[("From", &ends[0]), ("To", &ends[1])],
    );
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut BddWorld) {
    assert_only_layers_selected(world, &["L3", "L4", "L5", "L6"]);
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut BddWorld) {
    assert_only_layers_selected(world, &["L3", "L4", "L5", "L6", "L7", "L8"]);
}

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut BddWorld, name: String) {
    put_panels_on_layers(world, &[(&name, PANEL), (OTHER_LAYER, OTHER_PANEL)]);
    pick_surfaces(world, &[PANEL]);
}

/// Add each surface side by side, and put it on its layer.
fn put_panels_on_layers(world: &mut BddWorld, panels: &[(&str, &str)]) {
    for (index, (layer, panel)) in panels.iter().enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, panel, [start, start + 10.0], [0.0, 10.0]);
        ensure_collection(world, layer, body_keys(world, &[panel]));
        assert_layer_holds(world, layer, &[panel]);
    }
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut BddWorld) {
    let panels = [
        ("A", PANEL),
        ("B", SECOND_PANEL),
        (OTHER_LAYER, OTHER_PANEL),
    ];
    put_panels_on_layers(world, &panels);
    pick_surfaces(world, &[PANEL, SECOND_PANEL]);
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut BddWorld) {
    start_named_tool(world, "Select Layers");
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut BddWorld, name: String) {
    assert_only_layers_selected(world, &[&name]);
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut BddWorld) {
    assert_only_layers_selected(world, &["A", "B"]);
}

#[given("three layers without colours")]
fn given_three_uncolored_layers(world: &mut BddWorld) {
    ensure_collection(world, "Uncolored1", vec![]);
    ensure_collection(world, "Uncolored2", vec![]);
    ensure_collection(world, "Uncolored3", vec![]);
}

#[given("layer A has a red colour and layer B has none")]
fn given_a_red_b_none(world: &mut BddWorld) {
    let a = ensure_collection(world, "A", vec![]);
    set_collection_props(
        world,
        &a.id,
        None,
        Some(Color {
            r: 220,
            g: 30,
            b: 30,
            opacity: 1.0,
            ..Default::default()
        }),
        None,
    );
    ensure_collection(world, "B", vec![]);
}

#[when("I assign random layer colours")]
fn when_assign_random_colors(world: &mut BddWorld) {
    choose_in_tool(world, "Layer Set Colors", "Mode", "Random");
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut BddWorld) {
    let mut colors = layer_colors(world);
    colors.sort_unstable();
    colors.dedup();
    let is_colored = colors.iter().all(Option::is_some);
    assert!(
        is_colored && colors.len() == 3,
        "expected 3 colours, got {colors:?}"
    );
}

/// Red, green and blue of each layer, in the order of the layers.
fn layer_colors(world: &BddWorld) -> Vec<Option<[u8; 3]>> {
    let layers = list_collections(world).into_iter();
    layers.map(|c| c.color.map(|c| [c.r, c.g, c.b])).collect()
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut BddWorld) {
    let colors = layer_colors(world);
    assert_eq!(colors.first(), Some(&Some([220, 30, 30])), "{colors:?}");
    assert!(matches!(colors.get(1), Some(Some(_))), "{colors:?}");
}

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut BddWorld) {
    put_panels_on_layers(world, &[("PickableLayer", PANEL)]);
    click_panel(world, PANEL);
    let picked = picked_keys(world);
    assert!(!picked.is_empty(), "expected a click to pick {PANEL:?}");
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    let keys = live_body_keys(world);
    ensure_collection(world, "A", keys);
    pick_surfaces(world, &[PANEL]);
}

#[when("I set it to the reference state")]
fn when_set_selected_to_reference(world: &mut BddWorld) {
    ensure_part_doc(world);
    let target = list_collections(world)
        .into_iter()
        .last()
        .unwrap_or_else(|| create_next_collection(world, "RefLayer", vec![]));
    set_collection_props(world, &target.id, Some(true), None, Some(true));
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clear_selection");
}

#[when("I set layer A to Reference")]
fn when_set_a_to_reference(world: &mut BddWorld) {
    let layer = ensure_collection(world, "A", vec![]);
    set_collection_props(world, &layer.id, Some(true), None, Some(true));
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut BddWorld) {
    assert_drawn(world, PANEL, true);
    click_panel(world, PANEL);
    let picked = picked_keys(world);
    assert!(picked.is_empty(), "expected no pick, got {picked:?}");
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut BddWorld) {
    let picked = picked_keys(world);
    assert!(picked.is_empty(), "expected no selection, got {picked:?}");
}

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut BddWorld) {
    ensure_collection(world, "EmptyLayer", vec![]);
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut BddWorld) {
    ensure_collection(world, "A", vec![]);
    assert_row(world, "A");
    when_toggle_unused_layers(world);
    assert_no_rows(world, &["A"]);
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut BddWorld) {
    start_named_tool(world, "Toggle Unused Layers in Layer Bar");
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut BddWorld) {
    add_centred_patch(world, "LayerASurf");
    let keys = live_body_keys(world);
    let target = ensure_collection(world, "A", vec![]);
    assign_bodies_to_collection(world, &target.id, keys);
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut BddWorld) {
    expect::browser_rows(world, &["EmptyLayer"], false);
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut BddWorld) {
    assert_row(world, "A");
}

#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
fn given_two_surfaces_just_assigned(world: &mut BddWorld, name: String) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, SECOND_PANEL, [15.0, 25.0], [0.0, 10.0]);
    for (layer, panel) in PREVIOUS_LAYERS {
        ensure_collection(world, layer, body_keys(world, &[panel]));
    }
    move_all_surfaces_to(world, &name);
    assert_layer_holds(world, &name, &[PANEL, SECOND_PANEL]);
}

fn move_all_surfaces_to(world: &mut BddWorld, layer: &str) {
    let target = ensure_collection(world, layer, vec![]);
    assign_bodies_to_collection(world, &target.id, live_body_keys(world));
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    let old = ensure_collection(world, "A", body_keys(world, &[PANEL]));
    move_all_surfaces_to(world, "B");
    delete_collection(world, &old.id);
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut BddWorld) {
    for (layer, panel) in PREVIOUS_LAYERS {
        assert_layer_holds(world, layer, &[panel]);
    }
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut BddWorld) {
    assert_layer_holds(world, "Default", &[PANEL]);
}

#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
fn given_layer_visible(world: &mut BddWorld, name: String) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    ensure_collection(world, &name, body_keys(world, &[PANEL]));
    assert_drawn(world, PANEL, true);
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    hide_surface(world, PANEL);
    ensure_collection(world, "LayerVis", body_keys(world, &[PANEL]));
}

#[when("I hide it")]
fn when_hide_layer(world: &mut BddWorld) {
    set_last_layer_visible(world, false);
}

fn set_last_layer_visible(world: &BddWorld, visible: bool) {
    let layers = list_collections(world);
    let layer = layers.last().expect("a layer to show or hide");
    set_collection_props(world, &layer.id, Some(visible), None, None);
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut BddWorld) {
    set_last_layer_visible(world, false);
    set_last_layer_visible(world, true);
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut BddWorld) {
    assert_drawn(world, PANEL, false);
    set_last_layer_visible(world, true);
    assert_drawn(world, PANEL, true);
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut BddWorld) {
    assert_drawn(world, PANEL, false);
}
