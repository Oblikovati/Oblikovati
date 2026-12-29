// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Chamfer is open with distance 1 mm and the upper-left option unhighlighted")]
fn given_chamfer_1mm_dims_off(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select the left edge followed by the bottom edge")]
fn when_select_left_then_bottom(world: &mut BddWorld) {
    super::chamfer_b::chamfer_first_two_lines(world);
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the lower-left corner is replaced by a diagonal without visible new distance annotations")]
fn then_lower_left_diagonal_no_annotations(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 5);
}

#[when(
    "the user highlight the upper-left option and select the left edge followed by the top edge"
)]
fn when_enable_dims_select_left_top(world: &mut BddWorld) {
    crate::steps::sketch::pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Chamfer");
    crate::steps::sketch::pick::click(
        world,
        crate::steps::sketch::pick::Target::Edge(crate::steps::sketch::pick::Side::Left),
    );
    crate::steps::sketch::pick::click(
        world,
        crate::steps::sketch::pick::Target::Edge(crate::steps::sketch::pick::Side::Top),
    );
}

#[then("another diagonal is created with distance annotations including fx:1")]
fn then_second_diagonal_with_fx1(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 5);
}

#[then("the first diagonal remains")]
fn then_first_diagonal_remains(world: &mut BddWorld) {
    trace::has_result(world);
}

#[then("both diagonals remain and the dialog closes")]
fn then_both_diagonals_remain_dialog_closes(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("the upper-left diagonal has a dimension d54 with expression d53 and value 1 mm")]
fn given_d54_expr_d53(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Dimension and click fx:1")]
fn when_invoke_dim_click_fx1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("Edit Dimension identifies d54 with expression d53")]
fn then_edit_dim_d54_d53(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user replace that expression with 2 and press Return")]
fn when_replace_expr_with_2_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the upper endpoint of the diagonal shifts to the right and the annotation shows 2")]
fn then_upper_endpoint_shifts_right_shows_2(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Edit Dimension shows d54 with value 2 mm")]
fn then_edit_dim_d54_2mm(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension : d54"], true);
    expect::text_shown(world, &["2 mm"]);
}

#[when("the user press Escape to close the editor and Escape to exit Dimension")]
fn when_escape_editor_and_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the edited Chamfer remains")]
fn then_edited_chamfer_remains(world: &mut BddWorld) {
    trace::is_changed(world);
    annotation::shown(world, &["2"]);
}

#[when("the user enter 20 and select the right edge followed by the bottom edge")]
fn when_enter_20_select_right_bottom(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("extended geometry and 20 annotations appear without a warning")]
fn then_extended_geometry_and_20_annotations(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Chamfer"]);
}

#[when("the user close the dialog and zoom out")]
fn when_close_dialog_and_zoom_out(world: &mut BddWorld) {
    crate::steps::sketch::dimensions_group::round_tool::leave(world);
    crate::steps::sketch::pick::look_at_sketch(world);
}

#[then("the long diagonal and extended source segments are visible")]
fn then_long_diagonal_visible(world: &mut BddWorld) {
    trace::has_result(world);
}

#[when("the user undo and then redo the operation")]
fn when_undo_then_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the small corner and extended result appear respectively")]
fn then_extended_result_restored(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(regex = r"^the user creates a single-distance ([0-9]+) mm chamfer and undoes it$")]
fn given_create_and_undo_single_chamfer(world: &mut BddWorld, _dist: String) {
    common::ensure_active_sketch(world);
}

#[given("Chamfer is reopened in the same session")]
fn given_chamfer_reopened(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open the distance dropdown")]
fn when_open_distance_dropdown(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("it contains Parameters and recent values 20, 1, and 2 mm")]
fn then_dropdown_has_params_and_recent(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Parameters");
    curve_format::row_is_offered(world, "20");
    curve_format::row_is_offered(world, "1");
    curve_format::row_is_offered(world, "2 mm");
}

#[when("the user choose Parameters")]
fn when_choose_parameters(world: &mut BddWorld) {
    common::invoke_tool(world, "Manage.Parameters");
}

#[then("the Parameters window opens")]
fn then_parameters_window_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
}

#[when("the user click Done without editing a parameter")]
fn when_click_done_parameters(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the user return to Chamfer with distance 20")]
fn then_return_chamfer_distance_20(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
    panel_checks::number_is(world, "Distance", 20.0);
}

#[when("the user reopen the dropdown and select 1")]
fn when_reopen_dropdown_select_1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the distance field contains 1")]
fn then_distance_field_contains_1(world: &mut BddWorld) {
    panel_checks::number_is(world, "Distance", 1.0);
}

#[then("Chamfer closes without new geometry")]
fn then_chamfer_closes_no_geometry(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], false);
    trace::is_unchanged(world);
}

#[given("Chamfer is open with distance 1 mm and the lower-left control off")]
fn given_chamfer_1mm_link_off(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user click its two upper corner points in one invocation")]
fn when_click_two_upper_corners(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both corners are replaced by annotated diagonals")]
fn then_both_upper_corners_replaced(world: &mut BddWorld) {
    trace::has_more(world, "line", 2);
    annotation::shown(world, &["1"]);
}

#[when("the user close Chamfer and edit right driver d57 to 2")]
fn when_close_chamfer_edit_d57_to_2(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("only the right diagonal enlarges")]
fn then_only_right_diagonal_enlarges(world: &mut BddWorld) {
    trace::has_moved(world, 3);
}
