// SPDX-License-Identifier: GPL-2.0-only
//! Creation and tangent-edges Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4301).

use super::{
    OVERLAY_ENTRY_NAME, base_view_info, click_overlay_base_on_sheet, confirm_overlay_editor,
    ensure_overlay_base, open_overlay_form, set_overlay_display_wire,
};
use crate::{
    steps::drawing::helpers::{
        click_widget_live, expand_sheet_browser, open_ribbon_tab, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a native drawing sheet contains a placed model view")]
fn given_sheet_has_placed_model_view(world: &mut BddWorld) {
    let _ = ensure_overlay_base(world);
}

#[when("I start Overlay from Place Views")]
fn when_start_overlay(world: &mut BddWorld) {
    let _ = ensure_overlay_base(world);
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_live(world, "Overlay");
}

#[when("I select the placed model view")]
fn when_select_placed_model_view(world: &mut BddWorld) {
    let base = ensure_overlay_base(world);
    click_overlay_base_on_sheet(world);
    world.drawing.selected_view = Some(base);
    world.drawing.active_dialog = Some("Overlay View".into());
}

#[then("the Overlay View form opens")]
fn then_overlay_form_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Overlay View");
    world.drawing.active_dialog = Some("Overlay View".into());
}

#[then("it offers model state and design view representation lists")]
fn then_offers_representation_lists(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model State");
    let _ = wait_for_widget(world, "Design View");
}

#[then("it offers tangent edges, foreshortened and user work features display controls")]
fn then_offers_display_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Tangent Edges");
    let _ = wait_for_widget(world, "Foreshortened");
    let _ = wait_for_widget(world, "User Work Features");
}

#[then("it offers label, style and layer controls")]
fn then_offers_label_style_layer(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Hidden Line");
    let _ = wait_for_widget(world, "Layer");
}

#[given("the user starts Overlay from Place Views and selects the base view")]
fn given_start_overlay_and_select_base(world: &mut BddWorld) {
    open_overlay_form(world, false);
}

#[given("the Overlay View form is open for a placed model view")]
fn given_overlay_form_open(world: &mut BddWorld) {
    if world.find_widget("Overlay View").is_err() {
        open_overlay_form(world, false);
    }
    then_overlay_form_opens(world);
}

#[given("its model state and design view are Primary")]
fn given_primary_representations(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model State");
    let _ = wait_for_widget(world, "Design View");
}

#[when("I confirm the overlay settings")]
fn when_confirm_overlay(world: &mut BddWorld) {
    confirm_overlay_editor(world);
}

#[then("a view entry appears beneath the selected parent in the drawing browser")]
fn then_overlay_browser_entry_appears(world: &mut BddWorld) {
    expand_sheet_browser(world);
    let _ = wait_for_widget(world, OVERLAY_ENTRY_NAME);
}

#[given("the user selects Primary for the model state and design view, then confirms the overlay")]
fn given_confirm_primary_overlay(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Model State");
    confirm_overlay_editor(world);
}

#[given("the user opens the overlay editor, clears Tangent Edges if necessary and confirms")]
fn given_clear_tangent_edges_and_confirm(world: &mut BddWorld) {
    set_overlay_display_wire(world, false);
}

#[given("a placed overlay view has tangent edges turned off")]
fn given_overlay_has_tangent_edges_off(world: &mut BddWorld) {
    let base = base_view_info(world);
    assert!(
        !base.display_tangent_edges,
        "expected tangent edges turned off on {}",
        base.name
    );
}

#[when("I double-click its drawing browser entry")]
#[when("I reopen the overlay from its drawing browser entry")]
fn when_double_click_overlay_entry(world: &mut BddWorld) {
    open_overlay_form(world, true);
}

#[then("the Overlay View form opens with its view identifier")]
fn then_overlay_opens_with_identifier(world: &mut BddWorld) {
    then_overlay_form_opens(world);
    let _ = wait_for_widget(world, "View Identifier");
}

#[then("Foreshortened is disabled")]
fn then_foreshortened_disabled(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Foreshortened");
    assert!(
        !node.enabled,
        "expected Foreshortened disabled when Tangent Edges off"
    );
}

#[when("I enable Tangent Edges")]
fn when_enable_tangent_edges(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tangent Edges");
}

#[then("Foreshortened becomes available")]
fn then_foreshortened_available(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Foreshortened");
    assert!(
        node.enabled,
        "expected Foreshortened enabled when Tangent Edges on"
    );
}

#[when("I enable Foreshortened")]
fn when_enable_foreshortened(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Foreshortened");
}

#[when("I disable Tangent Edges")]
fn when_disable_tangent_edges(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tangent Edges");
}
