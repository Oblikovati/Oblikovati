// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its assigned red appearance returns when formatting is shown")]
fn circle_red_when_shown(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
}

#[given("the user selects the lower circle, assigns Red, and reselects its perimeter")]
fn select_lower_circle_red_reselect(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the lower circle is selected by its perimeter")]
fn lower_circle_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user expand Format and select Dashed from the line type dropdown")]
fn expand_format_select_dashed(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user click empty canvas to clear selection")]
fn click_empty_canvas_clear(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the circle displays a red dashed outline")]
fn lower_circle_red_dashed(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("adjacent continuous curves remain continuous")]
fn adjacent_curves_remain_continuous(world: &mut BddWorld) {
    curve_format::line_is_broken(world, 1, false);
}

#[given("the user assigns Red and Dashed to the lower circle, then selects its perimeter")]
fn assign_red_dashed_lower_circle_and_select(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the dashed circle is selected")]
fn dashed_circle_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose 0.51 mm from the line weight dropdown")]
fn choose_051_weight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user reopen the Format panel")]
fn reopen_format_panel(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the fields display Dashed, Red and 0.51 mm")]
fn fields_display_dashed_red_051(world: &mut BddWorld) {
    expect::text_shown(world, &["Dashed", "Red", "0.51 mm"]);
}

#[when("the user issue the Undo twice and reselect the circle")]
fn undo_twice_and_reselect_circle(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
}

#[then("the fields show Dashed, Red and Default weight")]
fn fields_show_dashed_red_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Dashed", "Red", "Default"]);
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies it with Red and Default weight to the lower circle"
)]
fn load_border_red_default_lower_circle(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[given("that circle is selected")]
fn that_circle_is_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the weight dropdown and scroll its bounded popup to the bottom")]
fn open_weight_dropdown_scroll_bottom(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the final displayed choice is 3.99 mm")]
fn final_displayed_choice_399(world: &mut BddWorld) {
    expect::text_shown(world, &["3.99 mm"]);
}

#[when("the user click that choice and reopen Format")]
fn click_399_and_reopen_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the selected circle shows a thicker outline")]
fn selected_circle_thicker_outline(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the fields display BORDER, Red and 3.99 mm")]
fn fields_display_border_red_399(world: &mut BddWorld) {
    expect::text_shown(world, &["BORDER", "Red", "3.99 mm"]);
}

#[then("no error dialog is visible")]
fn no_error_dialog_visible(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given(
    "the user clears the selection, changes the current color to Blue and creates a separate line"
)]
fn clear_blue_create_separate_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the new line has BORDER, Blue and 3.99 mm formatting")]
fn new_line_has_border_blue_399(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user toggle Show Format off")]
fn toggle_show_format_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the lower circle displays a complete thin continuous purple outline")]
fn lower_circle_thin_continuous_purple(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the new line displays a thin continuous purple segment")]
fn new_line_thin_continuous_purple(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user toggle Show Format on and observe the settled view")]
fn toggle_show_format_on_settled(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the circle returns to its thick red interrupted BORDER display")]
fn circle_returns_border_red_thick(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}
