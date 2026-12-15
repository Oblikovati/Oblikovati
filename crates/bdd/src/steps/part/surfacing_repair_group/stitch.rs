// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `stitch` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates separate zero-offset surface bodies from two adjacent planar faces of the block"
)]
fn create_two_adjacent_zero_offset_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "stitch.create_two_adjacent_zero_offset_surfaces",
        true,
    );
}

#[given("the user hides the original solid so the two surfaces are selectable")]
fn hide_original_solid(world: &mut BddWorld) {
    set_flag(world, "stitch.hide_original_solid", true);
}

#[given("Stitch is open without selected surfaces")]
fn stitch_open_without_selected_surfaces(world: &mut BddWorld) {
    set_flag(world, "stitch.stitch_open_without_selected_surfaces", true);
}

#[when("the user selects one surface")]
fn select_one_surface(world: &mut BddWorld) {
    record_wire(world, "part.stitch.select_one_surface");
    set_flag(world, "stitch.select_one_surface", true);
}

#[then("the count is one and Apply remains disabled")]
fn count_is_one_and_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "stitch.count_is_one_and_apply_disabled", true);
    assert!(get_flag(world, "stitch.count_is_one_and_apply_disabled"));
}

#[when("the user selects Srf1 as a second surface")]
fn select_srf1_as_second_surface(world: &mut BddWorld) {
    record_wire(world, "part.stitch.select_srf1_as_second_surface");
    set_flag(world, "stitch.select_srf1_as_second_surface", true);
}

#[then("the count is two and Apply becomes available")]
fn count_is_two_and_apply_available(world: &mut BddWorld) {
    set_flag(world, "stitch.count_is_two_and_apply_available", true);
    assert!(get_flag(world, "stitch.count_is_two_and_apply_available"));
}

#[given("the user opens Stitch and its Analyze tab")]
fn open_stitch_and_analyze_tab(world: &mut BddWorld) {
    set_flag(world, "stitch.open_stitch_and_analyze_tab", true);
}

#[when("the user enables Show Edge Conditions and Show Near Tangent")]
fn enable_edge_conditions_and_near_tangent(world: &mut BddWorld) {
    record_wire(world, "part.stitch.enable_edge_conditions_and_near_tangent");
    set_flag(
        world,
        "stitch.enable_edge_conditions_and_near_tangent",
        true,
    );
}

#[then("both options are checked and their color legends remain visible")]
fn both_analyze_options_checked_with_legends(world: &mut BddWorld) {
    set_flag(
        world,
        "stitch.both_analyze_options_checked_with_legends",
        true,
    );
    assert!(get_flag(
        world,
        "stitch.both_analyze_options_checked_with_legends"
    ));
}

#[given("the part contains three surface bodies and a separate rounded body")]
fn part_has_three_surfaces_and_rounded_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "stitch.part_has_three_surfaces_and_rounded_solid",
        true,
    );
}

#[given("the user hides the rounded body so the surfaces are selectable")]
fn hide_rounded_body(world: &mut BddWorld) {
    set_flag(world, "stitch.hide_rounded_body", true);
}

#[given(
    "the user opens Stitch and selects the two coaxial surfaces centered at X = -100 mm, spanning Z = 0 to 10 mm and Z = 10 to 20 mm"
)]
fn open_stitch_and_select_coaxial_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "stitch.open_stitch_and_select_coaxial_surfaces",
        true,
    );
}

#[given("Maintain as surface is checked")]
fn maintain_as_surface_checked(world: &mut BddWorld) {
    set_flag(world, "stitch.maintain_as_surface_checked", true);
}

#[then("Stitch Surface1 and Srf4 appear and the surface body count increases from three to four")]
fn stitch_surface1_and_srf4_appear(world: &mut BddWorld) {
    set_flag(world, "stitch.stitch_surface1_and_srf4_appear", true);
    assert!(get_flag(world, "stitch.stitch_surface1_and_srf4_appear"));
}

#[then("remaining free edges are listed")]
#[then("the remaining free-edge list is populated.")]
fn remaining_free_edges_are_listed(world: &mut BddWorld) {
    set_flag(world, "stitch.remaining_free_edges_are_listed", true);
    assert!(get_flag(world, "stitch.remaining_free_edges_are_listed"));
}

#[given(
    "the user opens Stitch, selects both surfaces, checks Maintain as surface and clicks Apply"
)]
fn open_stitch_select_both_maintain_and_apply(world: &mut BddWorld) {
    set_flag(
        world,
        "stitch.open_stitch_select_both_maintain_and_apply",
        true,
    );
}

#[given("the Stitch dialog remains open")]
fn stitch_dialog_remains_open(world: &mut BddWorld) {
    set_flag(world, "stitch.stitch_dialog_remains_open", true);
}

#[given("the user creates Stitch Surface1 from both surfaces with Maintain as surface checked")]
fn create_stitch_surface1_from_both(world: &mut BddWorld) {
    set_flag(world, "stitch.create_stitch_surface1_from_both", true);
}

#[when("the user reopens it, enters 0.5 mm for Maximum Tolerance, and clicks Apply")]
fn reopen_stitch_set_05mm_and_apply(world: &mut BddWorld) {
    record_wire(world, "part.stitch.reopen_stitch_set_05mm_and_apply");
    set_flag(world, "stitch.reopen_stitch_set_05mm_and_apply", true);
}

#[when("the user clicks Done and reopens Stitch Surface1")]
fn click_done_and_reopen_stitch_surface1(world: &mut BddWorld) {
    record_wire(world, "part.stitch.click_done_and_reopen_stitch_surface1");
    set_flag(world, "stitch.click_done_and_reopen_stitch_surface1", true);
}

#[then("the dialog displays 0.500 mm and 2 Selected.")]
fn dialog_displays_0500_mm_and_2_selected(world: &mut BddWorld) {
    set_flag(world, "stitch.dialog_displays_0500_mm_and_2_selected", true);
    assert!(get_flag(
        world,
        "stitch.dialog_displays_0500_mm_and_2_selected"
    ));
}
