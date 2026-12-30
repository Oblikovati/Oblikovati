// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `snap-to-grid` (#4306).

use super::{ops, snap_tool};
use crate::steps::expect;
use crate::steps::sketch::{grid_view, measure_tool, model_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Application Options Sketch shows Grid lines off and Minor grid lines on")]
fn options_grid_off_minor_on(world: &mut BddWorld) {
    snap_tool::look_at_grid(world);
    snap_tool::apply_switches(
        world,
        &[(snap_tool::GRID, false), (snap_tool::MINOR_GRID, true)],
    );
}

#[given("Snap to grid is unchecked")]
fn given_snap_option_unchecked(world: &mut BddWorld) {
    snap_tool::turn(world, false);
}

#[then("Snap to grid is unchecked")]
#[then("Snap to grid remains unchecked")]
#[then("the snap setting remains unchecked")]
fn snap_option_unchecked(world: &mut BddWorld) {
    let group = world
        .client()
        .expect("wire client")
        .options()
        .get_group(&oblikovati_api::wire::GetOptionGroupArgs {
            group: "sketch".into(),
        })
        .expect("options.getGroup(sketch)");
    let snap = group.sketch.as_deref().is_some_and(|s| s.snap_to_grid);
    assert!(!snap, "expected sketch snap_to_grid to remain unchecked");
}

#[when("Grid lines is checked and Apply clicked")]
fn check_grid_lines_and_apply(world: &mut BddWorld) {
    snap_tool::open_options(world);
    snap_tool::set_switches(world, &[(snap_tool::GRID, true)]);
    ops::click_ui(world, "Apply");
}

#[then("a dense rectangular grid is visible behind the dialog")]
fn dense_grid_visible(world: &mut BddWorld) {
    snap_tool::options_are_open(world, true);
    grid_view::is_dense(world);
}

#[when("Minor grid lines is cleared and Apply clicked")]
fn clear_minor_grid_and_apply(world: &mut BddWorld) {
    snap_tool::set_switches(world, &[(snap_tool::MINOR_GRID, false)]);
    ops::click_ui(world, "Apply");
}

#[then("fine lines disappear and a coarse rectangular grid remains")]
fn coarse_grid_visible(world: &mut BddWorld) {
    grid_view::is_coarse(world);
}

#[given("Grid lines on and Minor grid lines off have been applied")]
fn grid_on_minor_off_applied(world: &mut BddWorld) {
    snap_tool::look_at_grid(world);
    snap_tool::apply_switches(
        world,
        &[(snap_tool::GRID, true), (snap_tool::MINOR_GRID, false)],
    );
}

#[when("Grid lines is cleared without Apply and Cancel clicked")]
fn clear_grid_lines_and_cancel(world: &mut BddWorld) {
    snap_tool::open_options(world);
    snap_tool::set_switches(world, &[(snap_tool::GRID, false)]);
    ops::click_ui(world, "Cancel");
}

#[then("the applied coarse grid remains visible")]
fn applied_coarse_grid_remains(world: &mut BddWorld) {
    snap_tool::options_are_open(world, false);
    grid_view::is_coarse(world);
}

#[when("Application Options is reopened")]
fn reopen_application_options(world: &mut BddWorld) {
    snap_tool::open_options(world);
}

#[then("Grid lines is checked and Minor grid lines is unchecked")]
fn grid_checked_minor_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &[snap_tool::GRID], true);
    expect::widget_checked(world, &[snap_tool::MINOR_GRID], false);
}

#[when("Minor grid lines is checked and Grid lines cleared and Apply clicked")]
fn check_minor_clear_grid_and_apply(world: &mut BddWorld) {
    let switches = [(snap_tool::MINOR_GRID, true), (snap_tool::GRID, false)];
    snap_tool::set_switches(world, &switches);
    ops::click_ui(world, "Apply");
}

#[then("the grid disappears while axes and geometry remain visible")]
fn grid_disappears_axes_and_geometry_remain(world: &mut BddWorld) {
    grid_view::is_absent(world);
    trace::is_unchanged(world);
}

#[then("the sketch returns with 71 dimensions needed and snapping off")]
fn returns_with_71_dof_snapping_off(world: &mut BddWorld) {
    expect::dimensions_needed(world, 71);
    snap_tool::turn(world, false);
}

#[given("an active sketch with 1.000 mm X and Y snap spacing")]
fn active_sketch_1mm_spacing(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "a writable copy of `fixtures/cad/snap-to-grid/offset-sheet-metal-base-candidate.opd` is open"
)]
fn open_offset_sheet_metal_fixture(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/snap-to-grid/offset-sheet-metal-base-candidate.opd",
    );
}

#[given(
    "the user creates a 1 mm thick sheet-metal base from Sketch1 extending toward negative global Y"
)]
fn create_sheet_metal_base(world: &mut BddWorld) {
    start_sheet_metal_tool(world, "Face");
    ops::click_ui(world, "OK");
    expect::browser_rows(world, &["Face1"], true);
    expect::solid_count(world, 1);
}

/// Start a tool of the Sheet Metal tab. The application shows its buttons, but it has no
/// sheet-metal features yet, thus the buttons are disabled and this check fails (#4429).
fn start_sheet_metal_tool(world: &mut BddWorld, tool: &str) {
    ops::click_ui(world, "Sheet Metal");
    expect::widget_enabled(world, &[tool], true);
    ops::click_ui(world, tool);
    expect::panel_open(world, &[tool], true);
}

#[given(
    "the user adds a 30 mm flange at 90 degrees with a 1 mm bend radius along the 120 mm edge from local (-120, 0) to (0, 0) mm"
)]
fn add_30mm_flange(world: &mut BddWorld) {
    start_sheet_metal_tool(world, "Flange");
    ops::click_ui(world, "OK");
    expect::browser_rows(world, &["Flange1"], true);
}

#[given("the user creates a Flat Pattern and returns to the folded model")]
fn create_flat_pattern_and_return_folded(world: &mut BddWorld) {
    ops::click_ui(world, "Sheet Metal");
    expect::widget_enabled(world, &["Flat Pattern"], true);
    ops::click_ui(world, "Flat Pattern");
    expect::browser_rows(world, &["Flat Pattern", "Folded Model"], true);
    let folded = world.double_click_widget("Folded Model");
    folded.unwrap_or_else(|cause| panic!("return to the folded model: {cause}"));
}

#[given(
    "the user creates and edits Sketch2 on the base face at global Y 0.5 mm with local X along global X and local Y along negative global Z"
)]
fn create_and_edit_sketch2(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch2");
}

#[given(
    "the user uses Project Flat Pattern to project the base face and the reverse face of the long flange into Sketch2"
)]
fn project_flat_pattern_into_sketch2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Project Flat Pattern"], true);
    trace::note_start(world);
    ops::click_ui(world, "Project Flat Pattern");
    // The base face and the long flange each have four edges.
    trace::has_new(world, "line", 8);
}

#[given(
    "the user draws a separate axis-aligned rectangle from local (-50, -50) to (-20, -30) mm with horizontal and vertical edge constraints and no links to the projections"
)]
fn draw_separate_4dof_rectangle(world: &mut BddWorld) {
    snap_tool::draw_rectangle(world, [[-5.0, -5.0], [-2.0, -3.0]]);
    expect::dimensions_needed(world, 4);
}

#[given("the user sets document X and Y snap spacing to 1.000 mm")]
fn set_doc_spacing_1mm(world: &mut BddWorld) {
    snap_tool::apply_steps(world, [1.0, 1.0]);
}

#[given(
    "the viewport is calibrated so one pointer location maps to global (-85.590, 0.500, 18.673) mm with snapping disabled at the displayed measurement precision"
)]
fn calibrate_scenario04_pointer(world: &mut BddWorld) {
    snap_tool::look_at_pointer(world, [-8.559, -1.8673]);
}

#[when("the user creates a point at the fixture pointer location with snapping off")]
#[when("the user creates a point at that calibrated pointer location with snapping off")]
fn create_point_snapping_off(world: &mut BddWorld) {
    snap_tool::draw_point(world, false);
}

#[when("the user exits Point, open Measure and select the point")]
fn exit_point_open_measure_select(world: &mut BddWorld) {
    snap_tool::measure_newest(world);
}

#[then("Measure reports global position -85.590,0.500,18.673 millimetres")]
fn measure_reports_scenario04_unsnapped(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-85.590, 0.500, 18.673"]);
}
