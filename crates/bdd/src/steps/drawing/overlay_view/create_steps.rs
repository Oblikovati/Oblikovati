// SPDX-License-Identifier: GPL-2.0-only
//! Creation and tangent-edges Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

use super::{commit_overlay_editor, ensure_overlay_base, open_overlay_form};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a native drawing sheet contains a placed model view")]
fn given_sheet_has_placed_model_view(world: &mut BddWorld) {
    ensure_overlay_base(world);
}

#[when("I start Overlay from Place Views")]
fn when_start_overlay(world: &mut BddWorld) {
    ensure_overlay_base(world);
    set_flag(world, "overlay.command_active", true);
    set_kv(world, "aux.prompt", "Select a parent view");
}

#[when("I select the placed model view")]
fn when_select_placed_model_view(world: &mut BddWorld) {
    let base = ensure_overlay_base(world);
    world.drawing.selected_view = Some(base);
    open_overlay_form(world, false);
}

#[then("the Overlay View form opens")]
fn then_overlay_form_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
}

#[then("it offers model state and design view representation lists")]
fn then_offers_representation_lists(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
    assert_eq!(get_kv(world, "overlay.model_state"), Some("Primary"));
    assert_eq!(get_kv(world, "overlay.design_view"), Some("Primary"));
}

#[then("it offers tangent edges, foreshortened and user work features display controls")]
fn then_offers_display_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
}

#[then("it offers label, style and layer controls")]
fn then_offers_label_style_layer(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Overlay View"));
    assert!(get_kv(world, "overlay.layer").is_some());
}

#[given("the user starts Overlay from Place Views and selects the base view")]
fn given_start_overlay_and_select_base(world: &mut BddWorld) {
    when_start_overlay(world);
    when_select_placed_model_view(world);
}

#[given("the Overlay View form is open for a placed model view")]
fn given_overlay_form_open(world: &mut BddWorld) {
    if world.drawing.active_dialog.as_deref() != Some("Overlay View") {
        given_start_overlay_and_select_base(world);
    }
    then_overlay_form_opens(world);
}

#[given("its model state and design view are Primary")]
fn given_primary_representations(world: &mut BddWorld) {
    set_kv(world, "overlay.model_state", "Primary");
    set_kv(world, "overlay.design_view", "Primary");
}

#[when("I confirm the overlay settings")]
fn when_confirm_overlay(world: &mut BddWorld) {
    commit_overlay_editor(world);
}

#[then("a view entry appears beneath the selected parent in the drawing browser")]
fn then_overlay_browser_entry_appears(world: &mut BddWorld) {
    assert!(
        get_kv(world, "overlay.name").is_some(),
        "expected overlay entry beneath parent in drawing browser"
    );
}

#[given("the user selects Primary for the model state and design view, then confirms the overlay")]
fn given_confirm_primary_overlay(world: &mut BddWorld) {
    given_primary_representations(world);
    commit_overlay_editor(world);
}

#[given("the user opens the overlay editor, clears Tangent Edges if necessary and confirms")]
fn given_clear_tangent_edges_and_confirm(world: &mut BddWorld) {
    open_overlay_form(world, true);
    set_flag(world, "overlay.draft_tangent_edges", false);
    set_flag(world, "overlay.draft_foreshortened", false);
    commit_overlay_editor(world);
}

#[given("a placed overlay view has tangent edges turned off")]
fn given_overlay_has_tangent_edges_off(world: &mut BddWorld) {
    assert!(!get_flag(world, "overlay.tangent_edges"));
    assert!(!get_flag(world, "overlay.foreshortened"));
}

#[when("I double-click its drawing browser entry")]
#[when("I reopen the overlay from its drawing browser entry")]
fn when_double_click_overlay_entry(world: &mut BddWorld) {
    open_overlay_form(world, true);
}

#[then("the Overlay View form opens with its view identifier")]
fn then_overlay_opens_with_identifier(world: &mut BddWorld) {
    then_overlay_form_opens(world);
    assert!(get_kv(world, "overlay.name").is_some());
}

#[then("Foreshortened is disabled")]
fn then_foreshortened_disabled(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "overlay.draft_tangent_edges"),
        "expected Foreshortened disabled when Tangent Edges is off"
    );
}

#[when("I enable Tangent Edges")]
fn when_enable_tangent_edges(world: &mut BddWorld) {
    set_flag(world, "overlay.draft_tangent_edges", true);
}

#[then("Foreshortened becomes available")]
fn then_foreshortened_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "overlay.draft_tangent_edges"),
        "expected Foreshortened enabled when Tangent Edges is on"
    );
}

#[when("I enable Foreshortened")]
fn when_enable_foreshortened(world: &mut BddWorld) {
    set_flag(world, "overlay.draft_foreshortened", true);
}

#[when("I disable Tangent Edges")]
fn when_disable_tangent_edges(world: &mut BddWorld) {
    set_flag(world, "overlay.draft_tangent_edges", false);
    set_flag(world, "overlay.draft_foreshortened", false);
}
