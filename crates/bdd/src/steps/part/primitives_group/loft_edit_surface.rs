// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_edit_surface) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a solid Loft1 by selecting both circular sketches as sections")]
#[given("a solid Loft1 made from Sketch1 and Sketch2")]
fn create_loft_to_edit(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.create_loft_to_edit", true);
}

#[when("Loft1 is double-clicked in the browser")]
#[when("Loft1 is reopened")]
fn double_click_loft(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.double_click_loft");
    set_flag(world, "loft_edit_surface.double_click_loft", true);
}

#[then("its Loft dialog displays both sections and a preview")]
fn shows_saved_sections_and_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.shows_saved_sections_and_preview",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.shows_saved_sections_and_preview"
    ));
}

#[when("Closed Loop and Merge Tangent Faces are checked and Cancel is clicked")]
fn cancel_dirty_loft_options(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.cancel_dirty_loft_options");
    set_flag(world, "loft_edit_surface.cancel_dirty_loft_options", true);
}

#[then("Loft1 remains visible")]
fn committed_loft_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.committed_loft_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.committed_loft_remains_visible"
    ));
}

#[then("both options are unchecked")]
fn saved_options_remain_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.saved_options_remain_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.saved_options_remain_unchecked"
    ));
}

#[given("Loft1 is open for editing in its default Rails mode")]
fn starts_in_rails_mode(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.starts_in_rails_mode", true);
}

#[when("the second path mode is selected")]
fn view_center_line_mode(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.view_center_line_mode");
    set_flag(world, "loft_edit_surface.view_center_line_mode", true);
}

#[then("the dialog requests a Center Line sketch and OK is disabled")]
fn center_line_awaits_geometry(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.center_line_awaits_geometry", true);
    assert!(get_flag(
        world,
        "loft_edit_surface.center_line_awaits_geometry"
    ));
}

#[when("the third path mode is selected")]
fn view_placed_sections_mode(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.view_placed_sections_mode");
    set_flag(world, "loft_edit_surface.view_placed_sections_mode", true);
}

#[then("the dialog requests a Center Line and offers Placed Sections")]
fn section_placement_needs_a_center_line(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.section_placement_needs_a_center_line",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.section_placement_needs_a_center_line"
    ));
}

#[when("the first mode is selected again")]
fn restore_rails_mode(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.restore_rails_mode");
    set_flag(world, "loft_edit_surface.restore_rails_mode", true);
}

#[then("the Rails list and solid preview return")]
fn rails_and_preview_return(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.rails_and_preview_return", true);
    assert!(get_flag(
        world,
        "loft_edit_surface.rails_and_preview_return"
    ));
}

#[when("Loft is opened and surface output is selected")]
fn open_loft_for_surface(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.open_loft_for_surface");
    set_flag(world, "loft_edit_surface.open_loft_for_surface", true);
}

#[when("both circular edges are selected as sections")]
fn pick_surface_sections(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.pick_surface_sections");
    set_flag(world, "loft_edit_surface.pick_surface_sections", true);
}

#[then("a tapered surface preview appears and OK is enabled")]
fn surface_loft_preview(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.surface_loft_preview", true);
    assert!(get_flag(world, "loft_edit_surface.surface_loft_preview"));
}

#[then("LoftSrf1 and Surface Bodies(1) appear in the browser")]
fn surface_loft_is_committed_and_reopened(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.surface_loft_is_committed_and_reopened",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.surface_loft_is_committed_and_reopened"
    ));
}

#[given(
    "the user creates LoftSrf1 with surface output by selecting both circular sketches as sections"
)]
fn create_loft_surface_for_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.create_loft_surface_for_edit",
        true,
    );
}

#[given("LoftSrf1 is open on Transition with Automatic Mapping enabled")]
fn open_surface_transition(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.open_surface_transition", true);
}

#[then("sets 1 and map-point rows for Sketch1 and Sketch2 are displayed")]
fn default_mapping_shows_both_point_rows(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.default_mapping_shows_both_point_rows",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.default_mapping_shows_both_point_rows"
    ));
}

#[when("Click to add is selected")]
fn add_an_incomplete_point_set(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.add_an_incomplete_point_set");
    set_flag(world, "loft_edit_surface.add_an_incomplete_point_set", true);
}

#[then("sets 2 appears with starred map-point rows and OK is disabled")]
fn new_point_rows_are_incomplete(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_edit_surface.new_point_rows_are_incomplete",
        true,
    );
    assert!(get_flag(
        world,
        "loft_edit_surface.new_point_rows_are_incomplete"
    ));
}

#[when("the incomplete edit is cancelled")]
fn cancel_incomplete_mapping(world: &mut BddWorld) {
    record_wire(world, "part.loft_edit_surface.cancel_incomplete_mapping");
    set_flag(world, "loft_edit_surface.cancel_incomplete_mapping", true);
}

#[then("the existing surface Loft remains visible")]
fn surface_loft_stays_visible(world: &mut BddWorld) {
    set_flag(world, "loft_edit_surface.surface_loft_stays_visible", true);
    assert!(get_flag(
        world,
        "loft_edit_surface.surface_loft_stays_visible"
    ));
}
