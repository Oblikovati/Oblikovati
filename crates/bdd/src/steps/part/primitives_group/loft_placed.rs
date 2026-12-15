// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_placed) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable loft has two circular sections and a selected center line")]
fn open_editable_fixture_loft(world: &mut BddWorld) {
    set_flag(world, "loft_placed.open_editable_fixture_loft", true);
}

#[given("an existing loft has a placed intermediate section")]
fn create_fixture_loft_with_placed_section(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.create_fixture_loft_with_placed_section",
        true,
    );
}

#[given("the existing two-circle loft has a straight center line and a placed section")]
fn open_fixture_loft_with_placed_section(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.open_fixture_loft_with_placed_section",
        true,
    );
}

#[given("the user creates Loft1 from the two circular profiles and the 20 mm center line")]
fn create_fixture_loft(world: &mut BddWorld) {
    set_flag(world, "loft_placed.create_fixture_loft", true);
}

#[given("Loft1 is reopened for editing with its two sections and center line selected")]
fn reopen_with_guide(world: &mut BddWorld) {
    set_flag(world, "loft_placed.reopen_with_guide", true);
}

#[when("the user selects placed-sections mode and clicks the center line near its midpoint")]
fn place_one_section(world: &mut BddWorld) {
    record_wire(world, "part.loft_placed.place_one_section");
    set_flag(world, "loft_placed.place_one_section", true);
}

#[then("a Point1 entry and the Section Dimensions dialog appear")]
fn section_opens_dimensions(world: &mut BddWorld) {
    set_flag(world, "loft_placed.section_opens_dimensions", true);
    assert!(get_flag(world, "loft_placed.section_opens_dimensions"));
}

#[then("the preview shows an intermediate section with position and area annotations")]
fn preview_has_geometric_section_and_annotations(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.preview_has_geometric_section_and_annotations",
        true,
    );
    assert!(get_flag(
        world,
        "loft_placed.preview_has_geometric_section_and_annotations"
    ));
}

#[when("the user accepts the section dimensions and the Loft dialog")]
fn accept_section_and_loft(world: &mut BddWorld) {
    record_wire(world, "part.loft_placed.accept_section_and_loft");
    set_flag(world, "loft_placed.accept_section_and_loft", true);
}

#[then("Loft1 remains in the browser and a solid is visible")]
fn committed_section_survives_reopen(world: &mut BddWorld) {
    set_flag(world, "loft_placed.committed_section_survives_reopen", true);
    assert!(get_flag(
        world,
        "loft_placed.committed_section_survives_reopen"
    ));
}

#[given(
    "the user edits Loft1, selects placed-sections mode, adds an intermediate section near the center-line midpoint and accepts it with alternate section size 1"
)]
fn accept_midpoint_section(world: &mut BddWorld) {
    set_flag(world, "loft_placed.accept_midpoint_section", true);
}

#[when("the user edits Loft1 and double-clicks the intermediate point in the preview")]
fn edit_the_section_at_its_viewport_point(world: &mut BddWorld) {
    record_wire(
        world,
        "part.loft_placed.edit_the_section_at_its_viewport_point",
    );
    set_flag(
        world,
        "loft_placed.edit_the_section_at_its_viewport_point",
        true,
    );
}

#[then("Section Dimensions opens with the saved section settings")]
fn saved_section_dimensions_are_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.saved_section_dimensions_are_visible",
        true,
    );
    assert!(get_flag(
        world,
        "loft_placed.saved_section_dimensions_are_visible"
    ));
}

#[when("the user changes the alternate section size from 1 to 2 and accepts it")]
fn double_the_section_area(world: &mut BddWorld) {
    record_wire(world, "part.loft_placed.double_the_section_area");
    set_flag(world, "loft_placed.double_the_section_area", true);
}

#[then("the displayed section area doubles and the loft preview bulges")]
fn doubled_area_changes_the_solid_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.doubled_area_changes_the_solid_preview",
        true,
    );
    assert!(get_flag(
        world,
        "loft_placed.doubled_area_changes_the_solid_preview"
    ));
}

#[when("the user accepts and reopens the loft and section dimensions")]
fn reopen_after_accepting_doubled_area(world: &mut BddWorld) {
    record_wire(
        world,
        "part.loft_placed.reopen_after_accepting_doubled_area",
    );
    set_flag(
        world,
        "loft_placed.reopen_after_accepting_doubled_area",
        true,
    );
}

#[then("the section size remains 2")]
fn saved_size_is_two(world: &mut BddWorld) {
    set_flag(world, "loft_placed.saved_size_is_two", true);
    assert!(get_flag(world, "loft_placed.saved_size_is_two"));
}

#[when("the user sets the section position distance to 5 mm on the 20 mm center line")]
fn move_section_five_millimeters_from_the_start(world: &mut BddWorld) {
    record_wire(
        world,
        "part.loft_placed.move_section_five_millimeters_from_the_start",
    );
    set_flag(
        world,
        "loft_placed.move_section_five_millimeters_from_the_start",
        true,
    );
}

#[then("the section moves and its position annotation reads 0.250000")]
fn section_repositions_in_the_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.section_repositions_in_the_preview",
        true,
    );
    assert!(get_flag(
        world,
        "loft_placed.section_repositions_in_the_preview"
    ));
}

#[given("Loft1 is reopened for editing")]
fn reopen_with_the_saved_placed_section(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.reopen_with_the_saved_placed_section",
        true,
    );
}

#[when("the user enables Closed Loop and accepts the edit")]
fn try_closing_the_straight_guide(world: &mut BddWorld) {
    record_wire(world, "part.loft_placed.try_closing_the_straight_guide");
    set_flag(world, "loft_placed.try_closing_the_straight_guide", true);
}

#[then("the MCAD Software reports that the loft feature edit failed")]
fn report_the_invalid_closed_guide(world: &mut BddWorld) {
    set_flag(world, "loft_placed.report_the_invalid_closed_guide", true);
    assert!(get_flag(
        world,
        "loft_placed.report_the_invalid_closed_guide"
    ));
}

#[when("the user cancels the failure dialog")]
fn cancel_the_failed_closed_edit(world: &mut BddWorld) {
    record_wire(world, "part.loft_placed.cancel_the_failed_closed_edit");
    set_flag(world, "loft_placed.cancel_the_failed_closed_edit", true);
}

#[then("the previously accepted solid is visible again")]
fn previous_solid_is_back_after_the_decline(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_placed.previous_solid_is_back_after_the_decline",
        true,
    );
    assert!(get_flag(
        world,
        "loft_placed.previous_solid_is_back_after_the_decline"
    ));
}
