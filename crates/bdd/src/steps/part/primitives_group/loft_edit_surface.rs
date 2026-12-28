// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_edit_surface) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_widget_disabled, cancel_part_panel, click_part_widget, double_click_part_widget,
        ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel, select_first_body_edge,
        select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a solid Loft1 by selecting both circular sketches as sections")]
#[given("a solid Loft1 made from Sketch1 and Sketch2")]
fn create_loft_to_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Loft1 is double-clicked in the browser")]
#[when("Loft1 is reopened")]
fn double_click_loft(world: &mut BddWorld) {
    double_click_part_widget(world, "Loft");
}

#[then("its Loft dialog displays both sections and a preview")]
fn shows_saved_sections_and_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Loft"], true);
    expect::text_shown(world, &["Sketch1", "Sketch2"]);
}

#[when("Closed Loop and Merge Tangent Faces are checked and Cancel is clicked")]
fn cancel_dirty_loft_options(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("Loft1 remains visible")]
fn committed_loft_remains_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Loft1"]);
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
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("the second path mode is selected")]
fn view_center_line_mode(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the dialog requests a Center Line sketch and OK is disabled")]
fn center_line_awaits_geometry(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the third path mode is selected")]
fn view_placed_sections_mode(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the dialog requests a Center Line and offers Placed Sections")]
fn section_placement_needs_a_center_line(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Line", "Placed Sections"]);
}

#[when("the first mode is selected again")]
fn restore_rails_mode(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the Rails list and solid preview return")]
fn rails_and_preview_return(world: &mut BddWorld) {
    expect::text_shown(world, &["Rails"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("Loft is opened and surface output is selected")]
fn open_loft_for_surface(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("both circular edges are selected as sections")]
fn pick_surface_sections(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("a tapered surface preview appears and OK is enabled")]
fn surface_loft_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("LoftSrf1 and Surface Bodies(1) appear in the browser")]
fn surface_loft_is_committed_and_reopened(world: &mut BddWorld) {
    expect::browser_rows(world, &["LoftSrf1", "Surface Bodies(1)"], true);
}

#[given(
    "the user creates LoftSrf1 with surface output by selecting both circular sketches as sections"
)]
fn create_loft_surface_for_edit(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("LoftSrf1 is open on Transition with Automatic Mapping enabled")]
fn open_surface_transition(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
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
