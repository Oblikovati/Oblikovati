// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_placed) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, double_click_part_widget,
        ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an editable loft has two circular sections and a selected center line")]
fn open_editable_fixture_loft(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("an existing loft has a placed intermediate section")]
fn create_fixture_loft_with_placed_section(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the existing two-circle loft has a straight center line and a placed section")]
fn open_fixture_loft_with_placed_section(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user creates Loft1 from the two circular profiles and the 20 mm center line")]
fn create_fixture_loft(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("Loft1 is reopened for editing with its two sections and center line selected")]
fn reopen_with_guide(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("the user selects placed-sections mode and clicks the center line near its midpoint")]
fn place_one_section(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("a Point1 entry and the Section Dimensions dialog appear")]
fn section_opens_dimensions(world: &mut BddWorld) {
    expect::text_shown(world, &["Point1", "Section Dimensions"]);
}

#[then("the preview shows an intermediate section with position and area annotations")]
fn preview_has_geometric_section_and_annotations(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview shows an intermediate section with position and area annotations",
    );
}

#[when("the user accepts the section dimensions and the Loft dialog")]
fn accept_section_and_loft(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Loft1 remains in the browser and a solid is visible")]
fn committed_section_survives_reopen(world: &mut BddWorld) {
    expect::browser_rows(world, &["Loft1"], true);
    expect::solid_visible(world);
}

#[given(
    "the user edits Loft1, selects placed-sections mode, adds an intermediate section near the center-line midpoint and accepts it with alternate section size 1"
)]
fn accept_midpoint_section(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("the user edits Loft1 and double-clicks the intermediate point in the preview")]
fn edit_the_section_at_its_viewport_point(world: &mut BddWorld) {
    double_click_part_widget(world, "Loft");
}

#[then("Section Dimensions opens with the saved section settings")]
fn saved_section_dimensions_are_visible(_world: &mut BddWorld) {
    expect::not_implemented("Section Dimensions opens with the saved section settings");
}

#[when("the user changes the alternate section size from 1 to 2 and accepts it")]
fn double_the_section_area(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the displayed section area doubles and the loft preview bulges")]
fn doubled_area_changes_the_solid_preview(_world: &mut BddWorld) {
    expect::not_implemented("the displayed section area doubles and the loft preview bulges");
}

#[when("the user accepts and reopens the loft and section dimensions")]
fn reopen_after_accepting_doubled_area(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the section size remains 2")]
fn saved_size_is_two(_world: &mut BddWorld) {
    expect::not_implemented("the section size remains 2");
}

#[when("the user sets the section position distance to 5 mm on the 20 mm center line")]
fn move_section_five_millimeters_from_the_start(world: &mut BddWorld) {
    type_part_text(world, "5");
}

#[then("the section moves and its position annotation reads 0.250000")]
fn section_repositions_in_the_preview(_world: &mut BddWorld) {
    expect::not_implemented("the section moves and its position annotation reads 0.250000");
}

#[given("Loft1 is reopened for editing")]
fn reopen_with_the_saved_placed_section(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("the user enables Closed Loop and accepts the edit")]
fn try_closing_the_straight_guide(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports that the loft feature edit failed")]
fn report_the_invalid_closed_guide(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software reports that the loft feature edit failed");
}

#[when("the user cancels the failure dialog")]
fn cancel_the_failed_closed_edit(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the previously accepted solid is visible again")]
fn previous_solid_is_back_after_the_decline(_world: &mut BddWorld) {
    expect::not_implemented("the previously accepted solid is visible again");
}
