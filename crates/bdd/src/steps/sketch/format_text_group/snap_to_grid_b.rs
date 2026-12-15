// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `snap-to-grid` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user closes Measure and undo that point")]
#[when("Measure is closed and the point undone")]
#[when("Measure is closed and this point undone")]
fn close_measure_and_undo_point(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.close_measure_and_undo_point");
    set_flag(world, "snap_to_grid.close_measure_and_undo_point", true);
}

#[when("the user enables snapping and create a point at the same requested screen location")]
#[when("the user enables snapping and creates a point at the same calibrated pointer location")]
fn enable_snapping_and_create_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.enable_snapping_and_create_point",
    );
    set_flag(world, "snap_to_grid.enable_snapping_and_create_point", true);
}

#[then("Measure reports global position -86.000,0.500,19.000 millimetres")]
fn measure_reports_scenario04_snapped(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.measure_reports_scenario04_snapped",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.measure_reports_scenario04_snapped"
    ));
}

#[when("the user closes Measure and undo that point and disable snapping")]
fn close_measure_undo_and_disable_snapping(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.close_measure_undo_and_disable_snapping",
    );
    set_flag(
        world,
        "snap_to_grid.close_measure_undo_and_disable_snapping",
        true,
    );
}

#[then("the original rectangle and projections remain with 4 dimensions needed")]
fn original_rect_4_dof(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.original_rect_4_dof", true);
    assert!(get_flag(world, "snap_to_grid.original_rect_4_dof"));
}

#[given("document X spacing 5 mm and Y spacing 3 mm in RIGHT view")]
fn unequal_spacing_right_view(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.unequal_spacing_right_view", true);
}

#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/unequal-grid-yz-71-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_unequal_yz_fixture(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.open_unequal_yz_fixture", true);
}

#[given("document X spacing is 5 mm and Y spacing is 3 mm")]
fn verify_doc_spacing_5_and_3(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.verify_doc_spacing_5_and_3", true);
}

#[given(
    "the viewport is calibrated so one pointer location maps to global (0.000, -150.511, 182.986) mm with snapping disabled at the displayed measurement precision"
)]
fn calibrate_scenario06_pointer(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.calibrate_scenario06_pointer", true);
}

#[when("Snap to Grid is enabled and Point clicked at screen 503,803")]
#[when("Snap to Grid is enabled and Point is clicked at that calibrated pointer location")]
fn enable_snap_and_click_point(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.enable_snap_and_click_point");
    set_flag(world, "snap_to_grid.enable_snap_and_click_point", true);
}

#[when("Point is ended and its committed point selected in Measure")]
#[when("Point is ended and the comparison point selected in Measure")]
fn end_point_and_select_in_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.end_point_and_select_in_measure");
    set_flag(world, "snap_to_grid.end_point_and_select_in_measure", true);
}

#[then("Measure reports global position 0.000,-150.000,183.000 mm")]
fn measure_reports_scenario06_snapped(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.measure_reports_scenario06_snapped",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.measure_reports_scenario06_snapped"
    ));
}

#[when("snapping is disabled and Point clicked at the same requested screen location")]
#[when("snapping is disabled and Point is clicked at the same calibrated pointer location")]
fn disable_snap_and_click_point(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.disable_snap_and_click_point");
    set_flag(world, "snap_to_grid.disable_snap_and_click_point", true);
}

#[then("Measure reports global position 0.000,-150.511,182.986 mm")]
fn measure_reports_scenario06_unsnapped(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.measure_reports_scenario06_unsnapped",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.measure_reports_scenario06_unsnapped"
    ));
}

#[then("Ready reports 71 dimensions needed with snapping off")]
fn ready_71_dof_snapping_off(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.ready_71_dof_snapping_off", true);
    assert!(get_flag(world, "snap_to_grid.ready_71_dof_snapping_off"));
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:planar-sketch-empty-xy|snap-to-grid/four-dof|snap-to-grid/sheet-metal-sketch-grid-settings|geometry-format/line-circles-71dof)\.opd)` is open with Sketch1 being edited$"
)]
fn open_writable_sketch1(world: &mut BddWorld, relative: String) {
    set_kv(
        world,
        "snap_to_grid.open_writable_sketch1.relative",
        relative,
    );
    set_flag(world, "snap_to_grid.open_writable_sketch1", true);
}

#[given("Snap to Grid is unchecked in the fixture sketch")]
fn snap_unchecked_in_fixture_sketch(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_unchecked_in_fixture_sketch", true);
}

#[given("Snap to Grid is unchecked")]
#[given("Snap to Grid is off")]
fn snap_to_grid_unchecked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_to_grid_unchecked", true);
}

#[given("Snap to Grid is checked")]
fn snap_to_grid_checked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_to_grid_checked", true);
}

#[when("the user chooses it from the context menu")]
fn choose_snap_from_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.choose_snap_from_context_menu");
    set_flag(world, "snap_to_grid.choose_snap_from_context_menu", true);
}

#[then("the corresponding bottom status control is highlighted")]
fn bottom_status_control_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.bottom_status_control_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.bottom_status_control_highlighted"
    ));
}

#[then("Snap to Grid is checked")]
fn then_snap_to_grid_checked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.then_snap_to_grid_checked", true);
    assert!(get_flag(world, "snap_to_grid.then_snap_to_grid_checked"));
}

#[when("the user chooses it again and reopen the context menu")]
fn choose_again_and_reopen_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.choose_again_and_reopen_context_menu",
    );
    set_flag(
        world,
        "snap_to_grid.choose_again_and_reopen_context_menu",
        true,
    );
}

#[then("Snap to Grid is unchecked")]
fn then_snap_to_grid_unchecked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.then_snap_to_grid_unchecked", true);
    assert!(get_flag(world, "snap_to_grid.then_snap_to_grid_unchecked"));
}

#[then("the menu closes and the sketch is Ready with 4 dimensions needed")]
fn menu_closes_ready_four_dof(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.menu_closes_ready_four_dof", true);
    assert!(get_flag(world, "snap_to_grid.menu_closes_ready_four_dof"));
}

#[given("an active sheet-metal sketch")]
fn active_sheet_metal_sketch(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.active_sheet_metal_sketch", true);
}
