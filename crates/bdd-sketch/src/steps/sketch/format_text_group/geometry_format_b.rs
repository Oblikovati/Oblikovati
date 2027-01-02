// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::format_picture;
use super::format_picture::{Curve, NEW_LINE, is_plain, select};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::view_colors::RED;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its assigned red appearance returns when formatting is shown")]
fn circle_red_when_shown(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::UpperCircle, RED);
}

#[given("the user selects the lower circle, assigns Red, and reselects its perimeter")]
fn select_lower_circle_red_reselect(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::clear(world);
    select(world, Curve::LowerCircle);
}

#[given("the lower circle is selected by its perimeter")]
fn lower_circle_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_tool::shows(world, ["Default", "Red", "Default"]);
}

#[when("the user expand Format and select Dashed from the line type dropdown")]
fn expand_format_select_dashed(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
}

#[when("the user click empty canvas to clear selection")]
fn click_empty_canvas_clear(world: &mut BddWorld) {
    format_tool::clear(world);
}

#[then("the circle displays a red dashed outline")]
fn lower_circle_red_dashed(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::LowerCircle, RED);
    format_picture::is_broken(world, Curve::LowerCircle, true);
}

#[then("adjacent continuous curves remain continuous")]
fn adjacent_curves_remain_continuous(world: &mut BddWorld) {
    format_picture::is_broken(world, Curve::UpperCircle, false);
    format_picture::is_broken(world, Curve::Line(0), false);
}

#[given("the user assigns Red and Dashed to the lower circle, then selects its perimeter")]
fn assign_red_dashed_lower_circle_and_select(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::clear(world);
    select(world, Curve::LowerCircle);
}

#[given("the dashed circle is selected")]
fn dashed_circle_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_tool::shows(world, ["Dashed", "Red", "Default"]);
}

#[when("the user choose 0.51 mm from the line weight dropdown")]
fn choose_051_weight(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::WEIGHT, "0.51 mm");
}

#[when("the user reopen the Format panel")]
fn reopen_format_panel(world: &mut BddWorld) {
    format_tool::reopen(world);
}

#[then("the fields display Dashed, Red and 0.51 mm")]
fn fields_display_dashed_red_051(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Red", "0.51 mm"]);
}

#[when("the user issue the Undo twice and reselect the circle")]
fn undo_twice_and_reselect_circle(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
    format_tool::clear(world);
    select(world, Curve::LowerCircle);
}

#[then("the fields show Dashed, Red and Default weight")]
fn fields_show_dashed_red_default(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Red", "Default"]);
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies it with Red and Default weight to the lower circle"
)]
fn load_border_red_default_lower_circle(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::apply_loaded(world, "BORDER");
    format_tool::choose(world, format_tool::COLOR, "Red");
}

#[given("that circle is selected")]
fn that_circle_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_tool::shows(world, ["BORDER", "Red", "Default"]);
}

#[when("the user open the weight dropdown and scroll its bounded popup to the bottom")]
fn open_weight_dropdown_scroll_bottom(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::WEIGHT);
    format_tool::page_to_end(world, "Default");
}

#[then("the final displayed choice is 3.99 mm")]
fn final_displayed_choice_399(world: &mut BddWorld) {
    widget_state::last_list_row_is(world, "3.99 mm");
}

#[when("the user click that choice and reopen Format")]
fn click_399_and_reopen_format(world: &mut BddWorld) {
    format_tool::choose_row(world, "3.99 mm");
    format_tool::reopen(world);
}

#[then("the selected circle shows a thicker outline")]
fn selected_circle_thicker_outline(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_picture::is_thick(world, Curve::LowerCircle, Curve::UpperCircle, true);
}

#[then("the fields display BORDER, Red and 3.99 mm")]
fn fields_display_border_red_399(world: &mut BddWorld) {
    format_tool::shows(world, ["BORDER", "Red", "3.99 mm"]);
}

#[then("no error dialog is visible")]
fn no_error_dialog_visible(world: &mut BddWorld) {
    expect::no_dialog_except(world, &[format_tool::WINDOW]);
}

#[given(
    "the user clears the selection, changes the current color to Blue and creates a separate line"
)]
fn clear_blue_create_separate_line(world: &mut BddWorld) {
    format_tool::clear(world);
    format_tool::choose(world, format_tool::COLOR, "Blue");
    format_tool::draw_line(world);
    ops::tap_key(world, "Escape");
}

#[given("the new line has BORDER, Blue and 3.99 mm formatting")]
fn new_line_has_border_blue_399(world: &mut BddWorld) {
    select(world, NEW_LINE);
    format_tool::shows(world, ["BORDER", "Blue", "3.99 mm"]);
    format_tool::clear(world);
}

#[when("the user toggle Show Format off")]
fn toggle_show_format_off(world: &mut BddWorld) {
    format_tool::show_formats(world, false);
}

#[then("the lower circle displays a complete thin continuous purple outline")]
fn lower_circle_thin_continuous_purple(world: &mut BddWorld) {
    is_plain(world, Curve::LowerCircle);
}

#[then("the new line displays a thin continuous purple segment")]
fn new_line_thin_continuous_purple(world: &mut BddWorld) {
    is_plain(world, NEW_LINE);
}

#[when("the user toggle Show Format on and observe the settled view")]
fn toggle_show_format_on_settled(world: &mut BddWorld) {
    format_tool::show_formats(world, true);
}

#[then("the circle returns to its thick red interrupted BORDER display")]
fn circle_returns_border_red_thick(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::LowerCircle, RED);
    format_picture::is_broken(world, Curve::LowerCircle, true);
    format_picture::is_thick(world, Curve::LowerCircle, Curve::UpperCircle, true);
}
