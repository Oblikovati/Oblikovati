// SPDX-License-Identifier: GPL-2.0-only
//! The user makes an overlay, and changes its tangent edges.

use super::{
    ENTRY, FORESHORTENED, LABEL, PANEL, TANGENT, accept, assert_placed, expect_checked,
    expect_foreshortened_enabled, open_editor, select_base, set_checked, start_overlay,
};
use crate::{
    steps::{
        drawing::view_ui::{panel_offers, view_of_kind, view_on_screen},
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a native drawing sheet contains a placed model view")]
fn sheet_has_view(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    let _ = view_on_screen(world, &base);
}

#[when("I start Overlay from Place Views")]
fn start(world: &mut BddWorld) {
    start_overlay(world);
}

#[when("I select the placed model view")]
fn select_view(world: &mut BddWorld) {
    select_base(world);
}

#[then("the Overlay View form opens")]
#[given("the Overlay View form is open for a placed model view")]
fn form_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[then("it offers model state and design view representation lists")]
fn offers_lists(world: &mut BddWorld) {
    panel_offers(world, &["Model State", "Design View"]);
}

#[then("it offers tangent edges, foreshortened and user work features display controls")]
fn offers_display(world: &mut BddWorld) {
    panel_offers(world, &[TANGENT, FORESHORTENED, "User Work Features"]);
}

#[then("it offers label, style and layer controls")]
fn offers_label(world: &mut BddWorld) {
    panel_offers(world, &[LABEL, "Edit View Label", "Style", "Layer"]);
}

#[given("the user starts Overlay from Place Views and selects the base view")]
#[given("the user starts another Overlay and selects the same parent view")]
fn start_on_base(world: &mut BddWorld) {
    start_overlay(world);
    select_base(world);
}

#[given("its model state and design view are Primary")]
fn states_are_primary(world: &mut BddWorld) {
    expect::field_value(world, "Model State", "Primary");
    expect::field_value(world, "Design View", "Primary");
}

#[when("I confirm the overlay settings")]
fn confirm(world: &mut BddWorld) {
    accept(world);
}

#[then("a view entry appears beneath the selected parent in the drawing browser")]
#[given("a drawing contains a placed overlay view")]
#[then("the existing overlay remains in the drawing browser")]
fn entry_is_below_parent(world: &mut BddWorld) {
    assert_placed(world);
}

#[given("the user selects Primary for the model state and design view, then confirms the overlay")]
fn place_primary(world: &mut BddWorld) {
    states_are_primary(world);
    accept(world);
    assert_placed(world);
}

#[given("the user opens the overlay editor, clears Tangent Edges if necessary and confirms")]
fn clear_tangent(world: &mut BddWorld) {
    open_editor(world);
    set_checked(world, TANGENT, false);
    accept(world);
}

#[given("a placed overlay view has tangent edges turned off")]
fn tangent_is_off(world: &mut BddWorld) {
    open_editor(world);
    expect_checked(world, TANGENT, false);
    accept(world);
}

#[when("I double-click its drawing browser entry")]
#[when("I reopen the overlay from its drawing browser entry")]
fn reopen(world: &mut BddWorld) {
    open_editor(world);
}

#[then("the Overlay View form opens with its view identifier")]
fn form_has_identifier(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::field_value(world, "View Identifier", ENTRY);
}

#[then("Foreshortened is disabled")]
fn foreshortened_is_disabled(world: &mut BddWorld) {
    expect_foreshortened_enabled(world, false);
}

#[when("I enable Tangent Edges")]
fn enable_tangent(world: &mut BddWorld) {
    set_checked(world, TANGENT, true);
}

#[then("Foreshortened becomes available")]
fn foreshortened_is_enabled(world: &mut BddWorld) {
    expect_foreshortened_enabled(world, true);
}

#[when("I enable Foreshortened")]
fn enable_foreshortened(world: &mut BddWorld) {
    set_checked(world, FORESHORTENED, true);
}

#[when("I disable Tangent Edges")]
fn disable_tangent(world: &mut BddWorld) {
    set_checked(world, TANGENT, false);
}
