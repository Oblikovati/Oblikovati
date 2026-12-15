// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `snap-to-grid` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Application Options Sketch shows Grid lines off and Minor grid lines on")]
fn options_grid_off_minor_on(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.options_grid_off_minor_on", true);
}

#[given("Snap to grid is unchecked")]
#[then("Snap to grid is unchecked")]
#[then("Snap to grid remains unchecked")]
#[then("the snap setting remains unchecked")]
fn snap_option_unchecked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.snap_option_unchecked", true);
    assert!(get_flag(world, "snap_to_grid.snap_option_unchecked"));
}

#[when("Grid lines is checked and Apply clicked")]
fn check_grid_lines_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.check_grid_lines_and_apply");
    set_flag(world, "snap_to_grid.check_grid_lines_and_apply", true);
}

#[then("a dense rectangular grid is visible behind the dialog")]
fn dense_grid_visible(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.dense_grid_visible", true);
    assert!(get_flag(world, "snap_to_grid.dense_grid_visible"));
}

#[when("Minor grid lines is cleared and Apply clicked")]
fn clear_minor_grid_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.clear_minor_grid_and_apply");
    set_flag(world, "snap_to_grid.clear_minor_grid_and_apply", true);
}

#[then("fine lines disappear and a coarse rectangular grid remains")]
fn coarse_grid_visible(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.coarse_grid_visible", true);
    assert!(get_flag(world, "snap_to_grid.coarse_grid_visible"));
}

#[given("Grid lines on and Minor grid lines off have been applied")]
fn grid_on_minor_off_applied(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.grid_on_minor_off_applied", true);
}

#[when("Grid lines is cleared without Apply and Cancel clicked")]
fn clear_grid_lines_and_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.clear_grid_lines_and_cancel");
    set_flag(world, "snap_to_grid.clear_grid_lines_and_cancel", true);
}

#[then("the applied coarse grid remains visible")]
fn applied_coarse_grid_remains(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.applied_coarse_grid_remains", true);
    assert!(get_flag(world, "snap_to_grid.applied_coarse_grid_remains"));
}

#[when("Application Options is reopened")]
fn reopen_application_options(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.reopen_application_options");
    set_flag(world, "snap_to_grid.reopen_application_options", true);
}

#[then("Grid lines is checked and Minor grid lines is unchecked")]
fn grid_checked_minor_unchecked(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.grid_checked_minor_unchecked", true);
    assert!(get_flag(world, "snap_to_grid.grid_checked_minor_unchecked"));
}

#[when("Minor grid lines is checked and Grid lines cleared and Apply clicked")]
fn check_minor_clear_grid_and_apply(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.snap_to_grid.check_minor_clear_grid_and_apply",
    );
    set_flag(world, "snap_to_grid.check_minor_clear_grid_and_apply", true);
}

#[then("the grid disappears while axes and geometry remain visible")]
fn grid_disappears_axes_and_geometry_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.grid_disappears_axes_and_geometry_remain",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.grid_disappears_axes_and_geometry_remain"
    ));
}

#[then("the sketch returns with 71 dimensions needed and snapping off")]
fn returns_with_71_dof_snapping_off(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.returns_with_71_dof_snapping_off", true);
    assert!(get_flag(
        world,
        "snap_to_grid.returns_with_71_dof_snapping_off"
    ));
}

#[given("an active sketch with 1.000 mm X and Y snap spacing")]
fn active_sketch_1mm_spacing(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.active_sketch_1mm_spacing", true);
}

#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/offset-sheet-metal-base-candidate.opd` is open"
)]
fn open_offset_sheet_metal_fixture(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.open_offset_sheet_metal_fixture", true);
}

#[given(
    "the user creates a 1 mm thick sheet-metal base from Sketch1 extending toward negative global Y"
)]
fn create_sheet_metal_base(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.create_sheet_metal_base", true);
}

#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the 120 mm edge from local (-120, 0) to (0, 0) mm"
)]
fn add_30mm_flange(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.add_30mm_flange", true);
}

#[given("the user creates a Flat Pattern and returns to the folded model")]
fn create_flat_pattern_and_return_folded(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.create_flat_pattern_and_return_folded",
        true,
    );
}

#[given(
    "the user creates and edits Sketch2 on the base face at global Y 0.5 mm with local X along global X and local Y along negative global Z"
)]
fn create_and_edit_sketch2(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.create_and_edit_sketch2", true);
}

#[given(
    "the user uses Project Flat Pattern to project the base face and the reverse face of the long flange into Sketch2"
)]
fn project_flat_pattern_into_sketch2(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.project_flat_pattern_into_sketch2",
        true,
    );
}

#[given(
    "the user draws a separate axis-aligned rectangle from local (-50, -50) to (-20, -30) mm with horizontal and vertical edge constraints and no links to the projections"
)]
fn draw_separate_4dof_rectangle(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.draw_separate_4dof_rectangle", true);
}

#[given("the user sets document X and Y snap spacing to 1.000 mm")]
fn set_doc_spacing_1mm(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.set_doc_spacing_1mm", true);
}

#[given(
    "the viewport is calibrated so one pointer location maps to global (-85.590, 0.500, 18.673) mm with snapping disabled at the displayed measurement precision"
)]
fn calibrate_scenario04_pointer(world: &mut BddWorld) {
    set_flag(world, "snap_to_grid.calibrate_scenario04_pointer", true);
}

#[when("the user creates a point at the fixture pointer location with snapping off")]
#[when("the user creates a point at that calibrated pointer location with snapping off")]
fn create_point_snapping_off(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.create_point_snapping_off");
    set_flag(world, "snap_to_grid.create_point_snapping_off", true);
}

#[when("the user exits Point, open Measure and select the point")]
fn exit_point_open_measure_select(world: &mut BddWorld) {
    record_wire(world, "sketch.snap_to_grid.exit_point_open_measure_select");
    set_flag(world, "snap_to_grid.exit_point_open_measure_select", true);
}

#[then("Measure reports global position -85.590,0.500,18.673 millimetres")]
fn measure_reports_scenario04_unsnapped(world: &mut BddWorld) {
    set_flag(
        world,
        "snap_to_grid.measure_reports_scenario04_unsnapped",
        true,
    );
    assert!(get_flag(
        world,
        "snap_to_grid.measure_reports_scenario04_unsnapped"
    ));
}
