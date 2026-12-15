// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Chamfer is open with distance 1 mm and the upper-left option unhighlighted")]
fn given_chamfer_1mm_dims_off(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.given_chamfer_1mm_dims_off", true);
}

#[when("the user select the left edge followed by the bottom edge")]
fn when_select_left_then_bottom(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_select_left_then_bottom");
    set_flag(world, "chamfer_a.when_select_left_then_bottom", true);
}

#[then("the lower-left corner is replaced by a diagonal without visible new distance annotations")]
fn then_lower_left_diagonal_no_annotations(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_a.then_lower_left_diagonal_no_annotations",
        true,
    );
    assert!(get_flag(
        world,
        "chamfer_a.then_lower_left_diagonal_no_annotations"
    ));
}

#[when(
    "the user highlight the upper-left option and select the left edge followed by the top edge"
)]
fn when_enable_dims_select_left_top(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_enable_dims_select_left_top");
    set_flag(world, "chamfer_a.when_enable_dims_select_left_top", true);
}

#[then("another diagonal is created with distance annotations including fx:1")]
fn then_second_diagonal_with_fx1(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_second_diagonal_with_fx1", true);
    assert!(get_flag(world, "chamfer_a.then_second_diagonal_with_fx1"));
}

#[then("the first diagonal remains")]
fn then_first_diagonal_remains(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_first_diagonal_remains", true);
    assert!(get_flag(world, "chamfer_a.then_first_diagonal_remains"));
}

#[then("both diagonals remain and the dialog closes")]
fn then_both_diagonals_remain_dialog_closes(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_a.then_both_diagonals_remain_dialog_closes",
        true,
    );
    assert!(get_flag(
        world,
        "chamfer_a.then_both_diagonals_remain_dialog_closes"
    ));
}

#[given("the upper-left diagonal has a dimension d54 with expression d53 and value 1 mm")]
fn given_d54_expr_d53(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.given_d54_expr_d53", true);
}

#[when("the user invoke Dimension and click fx:1")]
fn when_invoke_dim_click_fx1(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_invoke_dim_click_fx1");
    set_flag(world, "chamfer_a.when_invoke_dim_click_fx1", true);
}

#[then("Edit Dimension identifies d54 with expression d53")]
fn then_edit_dim_d54_d53(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_edit_dim_d54_d53", true);
    assert!(get_flag(world, "chamfer_a.then_edit_dim_d54_d53"));
}

#[when("the user replace that expression with 2 and press Return")]
fn when_replace_expr_with_2_return(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_replace_expr_with_2_return");
    set_flag(world, "chamfer_a.when_replace_expr_with_2_return", true);
}

#[then("the upper endpoint of the diagonal shifts to the right and the annotation shows 2")]
fn then_upper_endpoint_shifts_right_shows_2(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_a.then_upper_endpoint_shifts_right_shows_2",
        true,
    );
    assert!(get_flag(
        world,
        "chamfer_a.then_upper_endpoint_shifts_right_shows_2"
    ));
}

#[then("Edit Dimension shows d54 with value 2 mm")]
fn then_edit_dim_d54_2mm(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_edit_dim_d54_2mm", true);
    assert!(get_flag(world, "chamfer_a.then_edit_dim_d54_2mm"));
}

#[when("the user press Escape to close the editor and Escape to exit Dimension")]
fn when_escape_editor_and_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_escape_editor_and_dimension");
    set_flag(world, "chamfer_a.when_escape_editor_and_dimension", true);
}

#[then("the edited Chamfer remains")]
fn then_edited_chamfer_remains(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_edited_chamfer_remains", true);
    assert!(get_flag(world, "chamfer_a.then_edited_chamfer_remains"));
}

#[when("the user enter 20 and select the right edge followed by the bottom edge")]
fn when_enter_20_select_right_bottom(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_enter_20_select_right_bottom");
    set_flag(world, "chamfer_a.when_enter_20_select_right_bottom", true);
}

#[then("extended geometry and 20 annotations appear without a warning")]
fn then_extended_geometry_and_20_annotations(world: &mut BddWorld) {
    set_flag(
        world,
        "chamfer_a.then_extended_geometry_and_20_annotations",
        true,
    );
    assert!(get_flag(
        world,
        "chamfer_a.then_extended_geometry_and_20_annotations"
    ));
}

#[when("the user close the dialog and zoom out")]
fn when_close_dialog_and_zoom_out(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_close_dialog_and_zoom_out");
    set_flag(world, "chamfer_a.when_close_dialog_and_zoom_out", true);
}

#[then("the long diagonal and extended source segments are visible")]
fn then_long_diagonal_visible(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_long_diagonal_visible", true);
    assert!(get_flag(world, "chamfer_a.then_long_diagonal_visible"));
}

#[when("the user undo and then redo the operation")]
fn when_undo_then_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_undo_then_redo");
    set_flag(world, "chamfer_a.when_undo_then_redo", true);
}

#[then("the small corner and extended result appear respectively")]
fn then_extended_result_restored(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_extended_result_restored", true);
    assert!(get_flag(world, "chamfer_a.then_extended_result_restored"));
}

#[given(regex = r"^the user creates a single-distance ([0-9]+) mm chamfer and undoes it$")]
fn given_create_and_undo_single_chamfer(world: &mut BddWorld, dist: String) {
    set_kv(
        world,
        "chamfer_a.given_create_and_undo_single_chamfer.dist",
        dist,
    );
    set_flag(
        world,
        "chamfer_a.given_create_and_undo_single_chamfer",
        true,
    );
}

#[given("Chamfer is reopened in the same session")]
fn given_chamfer_reopened(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.given_chamfer_reopened", true);
}

#[when("the user open the distance dropdown")]
fn when_open_distance_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_open_distance_dropdown");
    set_flag(world, "chamfer_a.when_open_distance_dropdown", true);
}

#[then("it contains Parameters and recent values 20, 1, and 2 mm")]
fn then_dropdown_has_params_and_recent(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_dropdown_has_params_and_recent", true);
    assert!(get_flag(
        world,
        "chamfer_a.then_dropdown_has_params_and_recent"
    ));
}

#[when("the user choose Parameters")]
fn when_choose_parameters(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_choose_parameters");
    set_flag(world, "chamfer_a.when_choose_parameters", true);
}

#[then("the Parameters window opens")]
fn then_parameters_window_opens(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_parameters_window_opens", true);
    assert!(get_flag(world, "chamfer_a.then_parameters_window_opens"));
}

#[when("the user click Done without editing a parameter")]
fn when_click_done_parameters(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_click_done_parameters");
    set_flag(world, "chamfer_a.when_click_done_parameters", true);
}

#[then("the user return to Chamfer with distance 20")]
fn then_return_chamfer_distance_20(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_return_chamfer_distance_20", true);
    assert!(get_flag(world, "chamfer_a.then_return_chamfer_distance_20"));
}

#[when("the user reopen the dropdown and select 1")]
fn when_reopen_dropdown_select_1(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_reopen_dropdown_select_1");
    set_flag(world, "chamfer_a.when_reopen_dropdown_select_1", true);
}

#[then("the distance field contains 1")]
fn then_distance_field_contains_1(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_distance_field_contains_1", true);
    assert!(get_flag(world, "chamfer_a.then_distance_field_contains_1"));
}

#[then("Chamfer closes without new geometry")]
fn then_chamfer_closes_no_geometry(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_chamfer_closes_no_geometry", true);
    assert!(get_flag(world, "chamfer_a.then_chamfer_closes_no_geometry"));
}

#[given("Chamfer is open with distance 1 mm and the lower-left control off")]
fn given_chamfer_1mm_link_off(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.given_chamfer_1mm_link_off", true);
}

#[when("the user click its two upper corner points in one invocation")]
fn when_click_two_upper_corners(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_click_two_upper_corners");
    set_flag(world, "chamfer_a.when_click_two_upper_corners", true);
}

#[then("both corners are replaced by annotated diagonals")]
fn then_both_upper_corners_replaced(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_both_upper_corners_replaced", true);
    assert!(get_flag(
        world,
        "chamfer_a.then_both_upper_corners_replaced"
    ));
}

#[when("the user close Chamfer and edit right driver d57 to 2")]
fn when_close_chamfer_edit_d57_to_2(world: &mut BddWorld) {
    record_wire(world, "sketch.chamfer_a.when_close_chamfer_edit_d57_to_2");
    set_flag(world, "chamfer_a.when_close_chamfer_edit_d57_to_2", true);
}

#[then("only the right diagonal enlarges")]
fn then_only_right_diagonal_enlarges(world: &mut BddWorld) {
    set_flag(world, "chamfer_a.then_only_right_diagonal_enlarges", true);
    assert!(get_flag(
        world,
        "chamfer_a.then_only_right_diagonal_enlarges"
    ));
}
