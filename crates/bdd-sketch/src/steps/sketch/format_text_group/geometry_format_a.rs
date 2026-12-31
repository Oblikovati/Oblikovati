// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::curve_format;
use super::format_picture;
use super::format_picture::{Curve, NEW_LINE, select};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::shared::press_shift_f10;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors::{BLUE, PURPLE, RED};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/geometry-format/line-circles-71dof.opd` is open with Sketch1 being edited"
)]
fn open_fixture(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/line-circles-71dof.opd");
}

#[given("the user sets selection priority to Select Face and Edges")]
fn set_selection_priority_face_edges(world: &mut BddWorld) {
    press_shift_f10(world);
    curve_format::choose_row(world, "Select Face and Edges");
}

#[given("Select Face and Edges permits selecting the circle")]
fn select_face_edges_permits_circle(world: &mut BddWorld) {
    select(world, Curve::UpperCircle);
    format_tool::clear(world);
}

#[when("the user select that circle, choose Red in Format and click empty canvas")]
fn select_circle_choose_red_and_clear(world: &mut BddWorld) {
    trace::note_start(world);
    select(world, Curve::UpperCircle);
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::clear(world);
}

#[then("the unselected circle outline is red")]
fn unselected_circle_is_red(world: &mut BddWorld) {
    expect::selected(world, 0);
    format_picture::has_color(world, Curve::UpperCircle, RED);
}

#[then("neighboring geometry retains their existing colors")]
fn neighboring_retains_colors(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::LowerCircle, PURPLE);
    format_picture::has_color(world, Curve::Line(0), PURPLE);
}

#[then("the references show no visible circle displacement")]
fn no_circle_displacement(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies BORDER, Red and 3.99 mm to the lower circle"
)]
fn apply_border_red_399_to_lower_circle(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
    format_tool::apply_loaded(world, "BORDER");
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::choose(world, format_tool::WEIGHT, "3.99 mm");
}

#[given("the user clears the selection")]
fn user_clears_selection(world: &mut BddWorld) {
    format_tool::clear(world);
}

#[given("Format shows BORDER, Red and 3.99 mm")]
fn format_shows_border_red_399(world: &mut BddWorld) {
    format_tool::open(world);
    format_tool::shows(world, ["BORDER", "Red", "3.99 mm"]);
}

#[when("the user choose Blue and create a line with two canvas clicks")]
fn choose_blue_and_create_line(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::COLOR, "Blue");
    format_tool::draw_line(world);
}

#[when("the user press Escape to leave Line")]
fn press_escape_leave_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[then("the new line remains with a blue interrupted outline")]
fn new_line_blue_interrupted(world: &mut BddWorld) {
    format_picture::has_color(world, NEW_LINE, BLUE);
    format_picture::is_broken(world, NEW_LINE, true);
}

#[when("the user select that line and expand Format")]
fn select_new_line_and_expand_format(world: &mut BddWorld) {
    select(world, NEW_LINE);
}

#[then("its fields display BORDER, Blue and 3.99 mm")]
fn fields_display_border_blue_399(world: &mut BddWorld) {
    format_tool::shows(world, ["BORDER", "Blue", "3.99 mm"]);
}

#[when("the user select the earlier red circle and inspect Format")]
fn select_earlier_red_circle_inspect_format(world: &mut BddWorld) {
    select(world, Curve::LowerCircle);
}

#[then("its fields still display BORDER, Red and 3.99 mm")]
fn fields_still_display_border_red_399(world: &mut BddWorld) {
    format_tool::shows(world, ["BORDER", "Red", "3.99 mm"]);
}

#[given("the user opens Format, selects the custom-color entry and expands Define Custom Colors")]
fn open_format_custom_color_expanded(world: &mut BddWorld) {
    format_tool::open_colors(world);
    format_tool::define_colors(world);
}

#[given("the expanded custom Color dialog has been opened from Select")]
fn expanded_color_dialog_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Color Field", "Brightness"]);
}

#[then("the Color dialog closes and the sketch is visible")]
fn color_dialog_closes_sketch_visible(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], false);
    format_picture::has_color(world, Curve::UpperCircle, PURPLE);
}

#[then("no new color assignment is established by this sequence")]
fn no_new_color_assignment(world: &mut BddWorld) {
    expect::field_value(world, format_tool::COLOR, "Default");
    trace::is_unchanged(world);
}

#[given("the user assigns Red to the upper circle in this session")]
fn assign_red_to_upper_circle(world: &mut BddWorld) {
    select(world, Curve::UpperCircle);
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::clear(world);
}

#[given("the upper circle has an assigned Red appearance")]
fn upper_circle_has_red(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::UpperCircle, RED);
}

#[then("the upper circle outline is purple")]
fn upper_circle_is_purple(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::UpperCircle, PURPLE);
}

#[then("the upper circle outline is red again")]
fn upper_circle_is_red_again(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::UpperCircle, RED);
}

#[given("the user assigns Red to the upper circle and enables Show Format")]
fn assign_red_enable_show_format(world: &mut BddWorld) {
    select(world, Curve::UpperCircle);
    format_tool::choose(world, format_tool::COLOR, "Red");
    format_tool::clear(world);
    format_tool::open(world);
    expect::widget_checked(world, &["Show Format"], true);
}

#[given("the circle has an assigned Red color and Show Format displays it")]
fn circle_red_and_show_format_on(world: &mut BddWorld) {
    format_picture::has_color(world, Curve::UpperCircle, RED);
}

#[when("the user toggle Show Format off and on")]
fn toggle_show_format_off_and_on(world: &mut BddWorld) {
    format_tool::show_formats(world, false);
    format_tool::show_formats(world, true);
}

#[then("the circle uses its default purple appearance while formatting is hidden")]
fn circle_default_when_hidden(world: &mut BddWorld) {
    format_tool::show_formats(world, false);
    format_picture::has_color(world, Curve::UpperCircle, PURPLE);
    format_tool::show_formats(world, true);
}
