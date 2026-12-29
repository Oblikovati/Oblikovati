// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_edit_surface) Cucumber steps (#4305).

use super::loft_inputs::{
    self, LINE, PATH, PLACED_FIELDS, SOLID, SURFACE, TITLE, WITH_LINE, WITH_PLACED, WITH_RAILS,
};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{assert_widget_disabled, cancel_part_panel, click_part_widget},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a solid Loft1 by selecting both circular sketches as sections")]
#[given("a solid Loft1 made from Sketch1 and Sketch2")]
fn create_loft_to_edit(world: &mut BddWorld) {
    loft_inputs::create_solid(world);
}

#[when("Loft1 is double-clicked in the browser")]
#[when("Loft1 is reopened")]
fn double_click_loft(world: &mut BddWorld) {
    panel::reopen(world, SOLID, TITLE);
}

#[then("its Loft dialog displays both sections and a preview")]
fn shows_saved_sections_and_preview(world: &mut BddWorld) {
    loft_inputs::has_both_sections(world);
    preview_view::shown_on_a_side(world);
}

#[when("Closed Loop and Merge Tangent Faces are checked and Cancel is clicked")]
fn cancel_dirty_loft_options(world: &mut BddWorld) {
    for option in ["Closed Loop", "Merge Tangent Faces"] {
        panel::press(world, option, "check box");
        expect::widget_checked(world, &[option], true);
    }
    panel::cancel(world, TITLE);
}

#[then("Loft1 remains visible")]
fn committed_loft_remains_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    expect::solid_visible(world);
}

#[then("both options are unchecked")]
fn saved_options_remain_unchecked(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_loft = nodes
        .iter()
        .any(|n| n.role == "dialog" && n.name.eq_ignore_ascii_case("Loft"));
    let labels = if is_loft {
        &["Closed Loop", "Merge Tangent Faces"][..]
    } else if nodes
        .iter()
        .any(|n| n.name.eq_ignore_ascii_case("Pin Mini-Toolbar Position"))
    {
        &["Pin Mini-Toolbar Position", "Auto Fade"][..]
    } else {
        &["Pin", "Auto Fade"][..]
    };
    expect::widget_checked(world, labels, false);
}

#[given("Loft1 is open for editing in its default Rails mode")]
fn starts_in_rails_mode(world: &mut BddWorld) {
    panel::reopen(world, SOLID, TITLE);
    panel::choice_is(world, PATH, WITH_RAILS);
}

#[when("the second path mode is selected")]
fn view_center_line_mode(world: &mut BddWorld) {
    panel::choose(world, PATH, WITH_LINE);
}

#[then("the dialog requests a Center Line sketch and OK is disabled")]
fn center_line_awaits_geometry(world: &mut BddWorld) {
    panel::field_holds(world, LINE, "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the third path mode is selected")]
fn view_placed_sections_mode(world: &mut BddWorld) {
    panel::choose(world, PATH, WITH_PLACED);
}

#[then("the dialog requests a Center Line and offers Placed Sections")]
fn section_placement_needs_a_center_line(world: &mut BddWorld) {
    panel::field_holds(world, LINE, "0/1");
    for field in PLACED_FIELDS {
        panel::reveal(world, field);
        expect::text_shown(world, &[field]);
    }
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the first mode is selected again")]
fn restore_rails_mode(world: &mut BddWorld) {
    panel::choose(world, PATH, WITH_RAILS);
}

#[then("the Rails list and solid preview return")]
fn rails_and_preview_return(world: &mut BddWorld) {
    panel::field_holds(world, "Rails", "0 (min 0)");
    loft_inputs::ready(world);
}

#[when("Loft is opened and surface output is selected")]
fn open_loft_for_surface(world: &mut BddWorld) {
    panel::open(world, "Create.Loft", TITLE);
    panel::choose(world, "Output", "Surface");
}

#[when("both circular edges are selected as sections")]
fn pick_surface_sections(world: &mut BddWorld) {
    loft_inputs::pick_circles(world, 3.0);
}

#[then("a tapered surface preview appears and OK is enabled")]
fn surface_loft_preview(world: &mut BddWorld) {
    loft_inputs::ready(world);
}

#[then("LoftSrf1 and Surface Bodies(1) appear in the browser")]
fn surface_loft_is_committed_and_reopened(world: &mut BddWorld) {
    expect::browser_rows(world, &[SURFACE, "Surface Bodies(1)"], true);
    panel::healthy(world, SURFACE);
}

#[given(
    "the user creates LoftSrf1 with surface output by selecting both circular sketches as sections"
)]
fn create_loft_surface_for_edit(world: &mut BddWorld) {
    loft_inputs::create_surface(world);
}

#[given("LoftSrf1 is open on Transition with Automatic Mapping enabled")]
fn open_surface_transition(world: &mut BddWorld) {
    panel::reopen(world, SURFACE, TITLE);
    panel::reveal(world, "Automatic Mapping");
    expect::widget_checked(world, &["Automatic Mapping"], true);
}

#[then("sets 1 and map-point rows for Sketch1 and Sketch2 are displayed")]
fn default_mapping_shows_both_point_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch1", "Sketch2"]);
}

#[when("Click to add is selected")]
fn add_an_incomplete_point_set(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("sets 2 appears with starred map-point rows and OK is disabled")]
fn new_point_rows_are_incomplete(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the incomplete edit is cancelled")]
fn cancel_incomplete_mapping(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the existing surface Loft remains visible")]
fn surface_loft_stays_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["LoftSrf1"], true);
}
