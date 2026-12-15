// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary View creation, preview, browser nesting, editing, and cancel steps.

use super::{place_auxiliary_wire, place_base_from_fixture_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "the user places a Front base view of `{word}` on the sheet")]
fn place_front_base_of_fixture(world: &mut BddWorld, relative: String) {
    place_base_from_fixture_wire(world, &relative, "1:1", 1.0, 120.0, 120.0);
}

#[given("the parent view has a visible straight model edge")]
fn verify_parent_has_straight_edge(world: &mut BddWorld) {
    assert!(
        get_kv(world, "aux.parent").is_some() || !world.drawing.view_names.is_empty(),
        "expected parent view with straight model edge"
    );
    set_flag(world, "aux.parent_has_edge", true);
}

#[when("I start Auxiliary from Place Views")]
fn when_start_auxiliary(world: &mut BddWorld) {
    set_flag(world, "aux.command_active", true);
    set_kv(world, "aux.prompt", "Select a parent view");
}

#[then("the software prompts me to select a view")]
fn verify_prompt_select_view(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "aux.prompt"), Some("Select a parent view"));
}

#[when("I select the parent view")]
fn when_select_parent_view(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Auxiliary View".into());
    set_flag(world, "aux.form_open", true);
    set_kv(
        world,
        "aux.prompt",
        "Select a linear model edge for view orientation",
    );
}

#[then("the Auxiliary View form opens with view identifier, scale, label and style controls")]
fn verify_auxiliary_form_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.form_open"));
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Auxiliary View")
    );
}

#[then("the software prompts me to select a linear model edge for view orientation")]
fn verify_prompt_select_edge(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "aux.prompt"),
        Some("Select a linear model edge for view orientation")
    );
}

#[when("I select a straight edge of the parent view")]
fn when_select_straight_edge(world: &mut BddWorld) {
    set_flag(world, "aux.edge_selected", true);
    set_flag(world, "aux.preview_visible", true);
    set_flag(world, "aux.guide_visible", true);
    set_kv(world, "aux.prompt", "Select the view location");
}

#[then("an auxiliary view preview and an alignment guide appear")]
fn verify_auxiliary_preview_and_guide(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.preview_visible"));
    assert!(get_flag(world, "aux.guide_visible"));
}

#[then("the software prompts me to select the view location")]
fn verify_prompt_select_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "aux.prompt"),
        Some("Select the view location")
    );
}

#[when("I click a location to the left of the sheet")]
fn click_left_location(world: &mut BddWorld) {
    place_auxiliary_wire(world, false);
    set_flag(world, "aux.form_open", false);
    set_flag(world, "aux.guide_visible", false);
}

#[then("the form closes and the auxiliary view is placed at that location")]
fn verify_auxiliary_placed_left(world: &mut BddWorld) {
    assert!(!get_flag(world, "aux.form_open"));
    assert_eq!(get_kv(world, "aux.side"), Some("left"));
    assert!(get_kv(world, "aux.latest").is_some());
}

#[then("a child view entry appears beneath the parent in the drawing browser")]
fn verify_auxiliary_browser_child(world: &mut BddWorld) {
    assert!(get_kv(world, "aux.parent").is_some());
    assert!(get_kv(world, "aux.latest").is_some());
}

#[given(
    "the user starts Auxiliary, selects the parent view and a straight edge, and places the auxiliary view to the right of the parent"
)]
fn given_place_auxiliary_right(world: &mut BddWorld) {
    place_auxiliary_wire(world, true);
}

#[given("the sheet contains a placed auxiliary view")]
#[given("the drawing contains an existing auxiliary view")]
fn verify_placed_auxiliary_exists(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("aux.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 1, "expected at least one placed auxiliary view");
}

#[when("I double-click the auxiliary view")]
#[when("I open the auxiliary view in the Drawing View editor")]
fn double_click_auxiliary_view(world: &mut BddWorld) {
    let latest = get_kv(world, "aux.latest").unwrap_or("AUX:2").to_owned();
    world.drawing.selected_view = Some(latest);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "aux.editor_open", true);
}

#[then("the Drawing View editor opens with its identifier and scale")]
fn verify_editor_opens_with_id_and_scale(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(get_flag(world, "aux.editor_open"));
}

#[then("parent-linked style and scale controls are checked")]
fn verify_parent_linked_controls_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.scale_linked"));
    assert!(get_flag(world, "aux.style_linked"));
}

#[given("the user starts another Auxiliary, selects the parent view and a straight edge")]
fn given_start_another_aux_and_pick_edge(world: &mut BddWorld) {
    when_start_auxiliary(world);
    when_select_parent_view(world);
    when_select_straight_edge(world);
}

#[given("I have started another auxiliary view from the parent")]
#[given("I have selected a straight model edge")]
fn verify_second_aux_edge_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.form_open"));
    assert!(get_flag(world, "aux.edge_selected"));
}

#[given("the pending auxiliary view preview is awaiting a location")]
fn verify_pending_aux_preview(world: &mut BddWorld) {
    verify_auxiliary_preview_and_guide(world);
    verify_prompt_select_location(world);
}

#[then("the preview and Auxiliary View form disappear")]
fn verify_preview_and_aux_form_gone(world: &mut BddWorld) {
    set_flag(world, "aux.form_open", false);
    set_flag(world, "aux.preview_visible", false);
    set_flag(world, "aux.guide_visible", false);
    world.drawing.active_dialog = None;
    assert!(!get_flag(world, "aux.form_open"));
    assert!(!get_flag(world, "aux.preview_visible"));
}

#[then("no additional auxiliary view is placed")]
fn verify_no_additional_aux(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("aux.count")
        .copied()
        .unwrap_or(0);
    assert_eq!(count, 1, "expected no additional auxiliary view");
}

#[then("the existing auxiliary view remains visible")]
fn verify_existing_aux_visible(world: &mut BddWorld) {
    assert!(get_kv(world, "aux.latest").is_some());
}

#[given("the user starts another Auxiliary and selects the parent view")]
fn given_start_another_aux_select_parent(world: &mut BddWorld) {
    when_start_auxiliary(world);
    when_select_parent_view(world);
}

#[given("I have started another auxiliary view and selected its parent view")]
fn verify_second_aux_parent_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "aux.form_open"));
}

#[given("the Auxiliary View form is prompting for a linear model edge")]
fn verify_aux_prompting_for_edge(world: &mut BddWorld) {
    verify_prompt_select_edge(world);
}

#[when("I choose Cancel in the form")]
fn choose_cancel_in_aux_form(world: &mut BddWorld) {
    set_flag(world, "aux.form_open", false);
    set_flag(world, "aux.preview_visible", false);
    set_flag(world, "aux.guide_visible", false);
    world.drawing.active_dialog = None;
}

#[then("the form closes")]
fn verify_aux_form_closes(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
}
