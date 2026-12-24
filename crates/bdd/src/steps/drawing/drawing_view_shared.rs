// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.

use crate::{
    steps::{
        drawing::{
            helpers::list_views,
            projected_view::place_above,
            section_view::{open_section_panel, place_section},
            view_ui::{VIEW_PANEL, open_view, view_of_kind, view_on_screen},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user leaves the placed base view visible")]
fn leave_base_view(world: &mut BddWorld) {
    view_on_screen(world, &view_of_kind(world, "base").name);
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_above(world: &mut BddWorld) {
    place_above(world);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn section_to_the_right(world: &mut BddWorld) {
    open_section_panel(world);
    place_section(world);
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn sheet_has_view(world: &mut BddWorld, kind: String) {
    view_on_screen(world, &view_of_kind(world, &kind).name);
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view(world: &mut BddWorld, kind: String) {
    let view = view_of_kind(world, &kind);
    // The middle of a base view can be on the cutting line of its section.
    open_view(world, &view);
    world.drawing.selected_view = Some(view.name);
}

#[then("the Drawing View editor shows its identifier and scale")]
fn editor_shows_view(world: &mut BddWorld) {
    let name = world.drawing.selected_view.clone().expect("an open view");
    let view = list_views(world).into_iter().find(|view| view.name == name);
    let view = view.unwrap_or_else(|| panic!("view {name:?}: expected it on the sheet"));
    let identifier = if view.type_ == "section" { "A" } else { &name };
    expect::field_value(world, "View Identifier", identifier);
    expect::field_value(world, "Scale", "1:1");
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn view_remains(world: &mut BddWorld, kind: String) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    view_on_screen(world, &view_of_kind(world, &kind).name);
}
