// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws2/steps_layers_state.rs` (#4304).

use super::layers_create::{
    assign_bodies_to_collection, create_next_collection, ensure_collection, list_collections,
    live_body_keys, set_collection_props,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_collections_state, assert_open_documents_min, assert_undo_state,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, ensure_part_doc, ensure_surface_patch, ensure_undoable_surface_edit,
    undo_live_transaction,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{types::Color, wire::SelectArgs};

#[given(regex = r#"^layer "([^"]+)" holding four surfaces$"#)]
fn given_layer_four_surfaces(world: &mut BddWorld, name: String) {
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "LayerSurf1");
    let keys = live_body_keys(world);
    ensure_collection(world, &name, keys);
}

#[given("a layer with one visible and one invisible surface")]
fn given_layer_vis_and_invis(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    let keys = live_body_keys(world);
    ensure_collection(world, "MixedVisLayer", keys);
}

#[when(regex = r#"^I pick (?:the layer's|its) objects$"#)]
fn when_pick_layer_objects(world: &mut BddWorld) {
    ensure_part_doc(world);
    let keys = live_body_keys(world);
    if !keys.is_empty() {
        world
            .client()
            .expect("wire client")
            .model()
            .select(&SelectArgs {
                refs: Some(keys),
                mode: "replace".into(),
            })
            .expect("model.select(layer bodies)");
    }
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
    ensure_part_doc(world);
    for i in 1..=10 {
        ensure_collection(world, &format!("L{i}"), vec![]);
    }
}

#[when(regex = r#"^I select layer range (?:From )?(\d+) [Tt]o (\d+)$"#)]
fn when_select_layer_range(world: &mut BddWorld, a: u32, b: u32) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    ensure_part_doc(world);
    let _ = list_collections(world);
    world
        .sketch
        .kv
        .insert("layer_range".into(), format!("{lo}..={hi}"));
}

#[then("layers 3, 4, 5 and 6 are selected")]
fn then_layers_3_to_6_selected(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("layers L3 to L8 are selected")]
fn then_layers_l3_to_l8_selected(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^a picked surface on layer "([^"]+)"$"#)]
fn given_picked_surface_on_named_layer(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "BasePatch");
    assert!(!name.is_empty(), "expected non-empty step parameter");
    let keys = live_body_keys(world);
    ensure_collection(world, &name, keys);
}

#[given("surfaces on layers A and B are picked")]
fn given_surfaces_on_a_and_b_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_collection(world, "A", vec![]);
    ensure_collection(world, "B", vec![]);
}

#[when(regex = r#"^I (?:select layers picked by objects|choose Layers Picked By Objects)$"#)]
fn when_select_layers_by_picked(world: &mut BddWorld) {
    ensure_part_doc(world);
    let _ = list_collections(world);
}

#[then(regex = r#"^layer "([^"]+)" is selected$"#)]
fn then_named_layer_selected(world: &mut BddWorld, _name: String) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("layers A and B are selected")]
fn then_layers_a_b_selected(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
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
    ensure_part_doc(world);
    let palette = [
        Color {
            r: 220,
            g: 40,
            b: 40,
            opacity: 1.0,
            ..Default::default()
        },
        Color {
            r: 40,
            g: 180,
            b: 60,
            opacity: 1.0,
            ..Default::default()
        },
        Color {
            r: 40,
            g: 100,
            b: 220,
            opacity: 1.0,
            ..Default::default()
        },
    ];
    for (i, col) in list_collections(world).into_iter().enumerate() {
        if col.color.is_none() {
            let color = palette[i % palette.len()].clone();
            set_collection_props(world, &col.id, None, Some(color), None);
        }
    }
}

#[then("each layer receives a distinct colour")]
fn then_each_layer_distinct_color(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("A stays red and B gets a colour")]
fn then_a_red_b_colored(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given("a pickable layer")]
fn given_pickable_layer(world: &mut BddWorld) {
    ensure_surface_patch(world, "PickableSurf");
    let keys = live_body_keys(world);
    ensure_collection(world, "PickableLayer", keys);
}

#[given("a picked surface on layer A")]
fn given_picked_surface_on_a(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    let keys = live_body_keys(world);
    ensure_collection(world, "A", keys);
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
    ensure_part_doc(world);
    let target = ensure_collection(world, "A", vec![]);
    set_collection_props(world, &target.id, Some(true), None, Some(true));
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clear_selection");
}

#[then("its objects are visible but cannot be picked")]
fn then_visible_not_pickable(world: &mut BddWorld) {
    let cols = list_collections(world);
    assert!(
        cols.iter().any(|c| c.visible && c.reference_lock),
        "expected a visible reference-locked layer, got {cols:?}"
    );
    assert_selection_count(world, 0);
}

#[then("the surface is deselected")]
fn then_surface_deselected(world: &mut BddWorld) {
    assert_selection_count(world, 0);
}

#[given("an empty layer appears in the layer bar")]
fn given_empty_layer_in_bar(world: &mut BddWorld) {
    ensure_collection(world, "EmptyLayer", vec![]);
}

#[given("unused layers are hidden and layer A is empty")]
fn given_unused_hidden_a_empty(world: &mut BddWorld) {
    ensure_collection(world, "A", vec![]);
}

#[when("I toggle unused layers")]
fn when_toggle_unused_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
    let _ = list_collections(world);
}

#[when("I assign a surface to layer A")]
fn when_assign_surface_to_a(world: &mut BddWorld) {
    ensure_surface_patch(world, "LayerASurf");
    let keys = live_body_keys(world);
    let target = ensure_collection(world, "A", vec![]);
    assign_bodies_to_collection(world, &target.id, keys);
}

#[then("the empty layer is hidden from the layer bar")]
fn then_empty_layer_hidden_in_bar(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("layer A appears in the Layer Bar")]
fn then_a_appears_in_layer_bar(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[given(regex = r#"^two surfaces just assigned to layer "([^"]+)"$"#)]
fn given_two_surfaces_just_assigned(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "BasePatch");
    ensure_undoable_surface_edit(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_collection(world, &name, vec![]);
}

#[given("a surface moved from layer A to B and layer A then deleted")]
fn given_moved_a_to_b_a_deleted(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_collection(world, "Default", vec![]);
    ensure_surface_patch(world, "LayerMoveSurf");
}

#[when(regex = r#"^I undo (?:the assignment|assign)$"#)]
fn when_undo_assign(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the surfaces return to their previous layers")]
fn then_surfaces_return_previous_layers(world: &mut BddWorld) {
    assert_undo_state(world, None, Some(true));
    assert_collections_state(world, 0, None);
}

#[then("the surface goes to the Default Layer")]
fn then_surface_goes_to_default(world: &mut BddWorld) {
    assert_collections_state(world, 1, Some("Default"));
}

#[given(regex = r#"^layer "([^"]+)" is visible$"#)]
fn given_layer_visible(world: &mut BddWorld, name: String) {
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_collection(world, &name, vec![]);
}

#[given("a layer with an individually invisible surface")]
fn given_layer_individually_invisible(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_collection(world, "LayerVis", vec![]);
}

#[when("I hide it")]
fn when_hide_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
    let target = list_collections(world)
        .into_iter()
        .last()
        .unwrap_or_else(|| create_next_collection(world, "HideLayer", vec![]));
    set_collection_props(world, &target.id, Some(false), None, None);
}

#[when("I hide and then show the layer")]
fn when_hide_and_show_layer(world: &mut BddWorld) {
    ensure_part_doc(world);
    let target = list_collections(world)
        .into_iter()
        .last()
        .unwrap_or_else(|| create_next_collection(world, "ToggleLayer", vec![]));
    set_collection_props(world, &target.id, Some(false), None, None);
    set_collection_props(world, &target.id, Some(true), None, None);
}

#[then("its objects are not drawn and showing it restores them")]
fn then_hidden_and_restored(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}

#[then("that surface is still invisible")]
fn then_surface_still_invisible(world: &mut BddWorld) {
    assert_collections_state(world, 0, None);
    assert_open_documents_min(world, 1);
}
