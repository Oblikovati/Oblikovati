// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_a) Cucumber steps (#4306).

use super::{
    chamfer_tool::{self, DISTANCE},
    common,
};
use crate::steps::expect;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::done_button::close_parameters;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Chamfer is open with distance 1 mm and the upper-left option unhighlighted")]
fn given_chamfer_1mm_dims_off(world: &mut BddWorld) {
    chamfer_tool::open(world);
    chamfer_tool::enter(world, &[(DISTANCE, "1")]);
    common::click_ui(world, "Create Dimensions");
    expect::widget_checked(world, &["Create Dimensions"], false);
}

#[when("the user select the left edge followed by the bottom edge")]
fn when_select_left_then_bottom(world: &mut BddWorld) {
    chamfer_tool::click_edges(world, "left", "bottom");
}

#[then("the lower-left corner is replaced by a diagonal without visible new distance annotations")]
fn then_lower_left_diagonal_no_annotations(world: &mut BddWorld) {
    trace::has_more(world, "line", 1);
    annotation::absent(world, "1");
}

#[when(
    "the user highlight the upper-left option and select the left edge followed by the top edge"
)]
fn when_enable_dims_select_left_top(world: &mut BddWorld) {
    // The panel must have this option. Without it, the step tells which control is missing.
    common::click_ui(world, "Create Dimensions");
    chamfer_tool::click_edges(world, "left", "top");
}

#[then("another diagonal is created with distance annotations including fx:1")]
fn then_second_diagonal_with_fx1(world: &mut BddWorld) {
    trace::has_more(world, "line", 2);
    annotation::shown(world, &["fx:1"]);
}

#[then("the first diagonal remains")]
fn then_first_diagonal_remains(world: &mut BddWorld) {
    // Each chamfer trims its edges, thus the old lines are not equal. Four edges and two diagonals
    // are in the sketch only when the first diagonal is still there.
    trace::has_more(world, "line", 2);
}

#[then("both diagonals remain and the dialog closes")]
fn then_both_diagonals_remain_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], false);
    trace::has_more(world, "line", 2);
}

#[given("the upper-left diagonal has a dimension d54 with expression d53 and value 1 mm")]
fn given_d54_expr_d53(world: &mut BddWorld) {
    annotation::shown(world, &["fx:1"]);
}

#[when("the user invoke Dimension and click fx:1")]
fn when_invoke_dim_click_fx1(world: &mut BddWorld) {
    round_tool::reopen(world, "fx:1");
}

#[then("Edit Dimension identifies d54 with expression d53")]
fn then_edit_dim_d54_d53(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d54", "d53");
}

#[when("the user replace that expression with 2 and press Return")]
fn when_replace_expr_with_2_return(world: &mut BddWorld) {
    annotation::type_value(world, "2");
}

#[then("the upper endpoint of the diagonal shifts to the right and the annotation shows 2")]
fn then_upper_endpoint_shifts_right_shows_2(world: &mut BddWorld) {
    trace::is_changed(world);
    annotation::note_text(world, "2");
}

#[then("Edit Dimension shows d54 with value 2 mm")]
fn then_edit_dim_d54_2mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d54", "2 mm");
}

#[when("the user press Escape to close the editor and Escape to exit Dimension")]
fn when_escape_editor_and_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::text_absent(world, &["Edit Dimension"]);
    round_tool::leave(world);
}

#[then("the edited Chamfer remains")]
fn then_edited_chamfer_remains(world: &mut BddWorld) {
    trace::is_changed(world);
    annotation::shown(world, &["2"]);
}

#[when("the user enter 20 and select the right edge followed by the bottom edge")]
fn when_enter_20_select_right_bottom(world: &mut BddWorld) {
    chamfer_tool::enter(world, &[(DISTANCE, "20")]);
    chamfer_tool::click_edges(world, "right", "bottom");
}

#[then("extended geometry and 20 annotations appear without a warning")]
fn then_extended_geometry_and_20_annotations(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Chamfer"]);
    trace::has_more(world, "line", 1);
    annotation::shown(world, &["20"]);
}

#[when("the user close the dialog and zoom out")]
fn when_close_dialog_and_zoom_out(world: &mut BddWorld) {
    round_tool::leave(world);
    crate::steps::sketch::pick::look_at_sketch(world);
}

#[then("the long diagonal and extended source segments are visible")]
fn then_long_diagonal_visible(world: &mut BddWorld) {
    let [diagonals, sides] = chamfer_tool::lengths(world);
    let [diagonal] = diagonals[..] else {
        panic!("sketch: expected one diagonal, got the lengths {diagonals:?} cm");
    };
    // Both setbacks are 20 mm.
    let long = 2.0 * std::f64::consts::SQRT_2;
    assert!(
        (diagonal - long).abs() < 0.001,
        "diagonal: expected {long} cm, got {diagonal} cm"
    );
    let before = trace::start_lines(world).into_iter();
    let longest = before
        .map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]))
        .fold(0.0, f64::max);
    let extended = sides.iter().filter(|side| **side > longest).count();
    assert_eq!(
        extended, 2,
        "sides longer than {longest} cm: got the lengths {sides:?} cm"
    );
}

#[when("the user undo and then redo the operation")]
fn when_undo_then_redo(world: &mut BddWorld) {
    // The next step sees only the last state, thus this step sees the corner between the two.
    common::undo_step(world);
    trace::is_reverted(world);
    common::redo_step(world);
}

#[then("the small corner and extended result appear respectively")]
fn then_extended_result_restored(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(regex = r"^the user creates a single-distance ([0-9]+) mm chamfer and undoes it$")]
fn given_create_and_undo_single_chamfer(world: &mut BddWorld, distance: String) {
    chamfer_tool::create(world, &[(DISTANCE, &distance)], ["top", "left"]);
    common::undo_step(world);
    trace::is_reverted(world);
}

#[given("Chamfer is reopened in the same session")]
fn given_chamfer_reopened(world: &mut BddWorld) {
    chamfer_tool::open(world);
}

#[when("the user open the distance dropdown")]
fn when_open_distance_dropdown(world: &mut BddWorld) {
    chamfer_tool::open_value_menu(world, DISTANCE);
}

#[then("it contains Parameters and recent values 20, 1, and 2 mm")]
fn then_dropdown_has_params_and_recent(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Parameters");
    curve_format::row_is_offered(world, "20");
    curve_format::row_is_offered(world, "1");
    curve_format::row_is_offered(world, "2");
}

#[when("the user choose Parameters")]
fn when_choose_parameters(world: &mut BddWorld) {
    curve_format::choose_row(world, "Parameters");
}

#[then("the Parameters window opens")]
fn then_parameters_window_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
}

#[when("the user click Done without editing a parameter")]
fn when_click_done_parameters(world: &mut BddWorld) {
    // The panel of Chamfer also has a Done button, and the Parameters window can cover it.
    close_parameters(world);
}

#[then("the user return to Chamfer with distance 20")]
fn then_return_chamfer_distance_20(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
    panel_checks::number_is(world, "Distance", 20.0);
}

#[when("the user reopen the dropdown and select 1")]
fn when_reopen_dropdown_select_1(world: &mut BddWorld) {
    chamfer_tool::choose_recent(world, DISTANCE, "1");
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
    chamfer_tool::open(world);
    chamfer_tool::enter(world, &[(DISTANCE, "1")]);
}

#[when("the user click its two upper corner points in one invocation")]
fn when_click_two_upper_corners(world: &mut BddWorld) {
    chamfer_tool::click_corners(world, "top");
}

#[then("both corners are replaced by annotated diagonals")]
fn then_both_upper_corners_replaced(world: &mut BddWorld) {
    trace::has_more(world, "line", 2);
    annotation::shown(world, &["1"]);
}

#[when("the user close Chamfer and edit right driver d57 to 2")]
fn when_close_chamfer_edit_d57_to_2(world: &mut BddWorld) {
    chamfer_tool::edit_named(world, "d57", "1");
    annotation::type_value(world, "2");
    round_tool::leave(world);
}

#[then("only the right diagonal enlarges")]
fn then_only_right_diagonal_enlarges(world: &mut BddWorld) {
    let [diagonals, _] = chamfer_tool::lengths(world);
    let [left, right] = diagonals[..] else {
        panic!("sketch: expected two diagonals, got the lengths {diagonals:?} cm");
    };
    let first = 0.1 * std::f64::consts::SQRT_2;
    assert!(
        (left - first).abs() < 0.001,
        "left diagonal: expected {first} cm, got {left} cm"
    );
    // One of its two setbacks grows from 1 mm to 2 mm.
    assert!(
        right > first + 0.05,
        "right diagonal: expected more than {first} cm, got {right} cm"
    );
}
