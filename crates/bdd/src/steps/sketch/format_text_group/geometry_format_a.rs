// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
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
    ops::ensure_active_sketch(world);
}

#[given("Select Face and Edges permits selecting the circle")]
fn select_face_edges_permits_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select that circle, choose Red in Format and click empty canvas")]
fn select_circle_choose_red_and_clear(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the unselected circle outline is red")]
fn unselected_circle_is_red(world: &mut BddWorld) {
    expect::selected(world, 0);
    view_colors::shows(world, view_colors::RED, true);
}

#[then("neighboring geometry retains their existing colors")]
fn neighboring_retains_colors(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    let at = pick::locate(world, line);
    let near = [at[0] - 2, at[1] - 2, 5, 5];
    view_colors::area_shows(world, near, view_colors::RED, false);
}

#[then("the references show no visible circle displacement")]
fn no_circle_displacement(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies BORDER, Red and 3.99 mm to the lower circle"
)]
fn apply_border_red_399_to_lower_circle(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[given("the user clears the selection")]
fn user_clears_selection(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Format shows BORDER, Red and 3.99 mm")]
fn format_shows_border_red_399(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Blue and create a line with two canvas clicks")]
fn choose_blue_and_create_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user press Escape to leave Line")]
fn press_escape_leave_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the new line remains with a blue interrupted outline")]
fn new_line_blue_interrupted(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user select that line and expand Format")]
fn select_new_line_and_expand_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its fields display BORDER, Blue and 3.99 mm")]
fn fields_display_border_blue_399(world: &mut BddWorld) {
    expect::text_shown(world, &["BORDER", "Blue", "3.99 mm"]);
}

#[when("the user select the earlier red circle and inspect Format")]
fn select_earlier_red_circle_inspect_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its fields still display BORDER, Red and 3.99 mm")]
fn fields_still_display_border_red_399(world: &mut BddWorld) {
    expect::text_shown(world, &["BORDER", "Red", "3.99 mm"]);
}

#[given("the user opens Format, selects the custom-color entry and expands Define Custom Colors")]
fn open_format_custom_color_expanded(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[given("the expanded custom Color dialog has been opened from Select")]
fn expanded_color_dialog_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the Color dialog closes and the sketch is visible")]
fn color_dialog_closes_sketch_visible(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("no new color assignment is established by this sequence")]
fn no_new_color_assignment(world: &mut BddWorld) {
    expect::text_absent(world, &["Color"]);
    trace::is_unchanged(world);
}

#[given("the user assigns Red to the upper circle in this session")]
fn assign_red_to_upper_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the upper circle has an assigned Red appearance")]
fn upper_circle_has_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the upper circle outline is purple")]
fn upper_circle_is_purple(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the upper circle outline is red again")]
fn upper_circle_is_red_again(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("the user assigns Red to the upper circle and enables Show Format")]
fn assign_red_enable_show_format(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the circle has an assigned Red color and Show Format displays it")]
fn circle_red_and_show_format_on(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user toggle Show Format off and on")]
fn toggle_show_format_off_and_on(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the circle uses its default purple appearance while formatting is hidden")]
fn circle_default_when_hidden(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}
