// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::format_picture;
use super::format_picture::{Curve, NEW_LINE, select};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors::BLUE;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the line returns to its Blue interrupted display")]
fn line_returns_blue_interrupted(world: &mut BddWorld) {
    format_picture::has_color(world, NEW_LINE, BLUE);
    format_picture::is_broken(world, NEW_LINE, true);
}

#[given("the upper line has Default type, color and weight")]
fn upper_line_has_default(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::shows(world, ["Default"; 3]);
}

#[when("the user assign Dashed and clear selection")]
fn assign_dashed_and_clear(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::clear(world);
}

#[then("the upper line displays a dashed outline")]
fn upper_line_displays_dashed(world: &mut BddWorld) {
    format_picture::is_broken(world, Curve::Line(0), true);
}

#[when("the user undo, reselect the line and inspect Format")]
fn undo_reselect_line_inspect_format(world: &mut BddWorld) {
    ops::undo(world);
    select(world, Curve::Line(0));
}

#[then("its line type is Default")]
fn line_type_is_default(world: &mut BddWorld) {
    format_tool::shows(world, ["Default"; 3]);
    format_tool::clear(world);
    format_picture::is_broken(world, Curve::Line(0), false);
}

#[when("the user redo, reselect and inspect Format")]
fn redo_reselect_line_inspect_format(world: &mut BddWorld) {
    ops::redo(world);
    select(world, Curve::Line(0));
}

#[then("its line type is Dashed with Default color and weight")]
fn line_type_is_dashed_default_color_weight(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Default", "Default"]);
}

#[given(
    "the user selects the upper line, assigns Dashed and leaves its color and weight at Default"
)]
fn select_upper_line_assign_dashed_defaults(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
}

#[given("the selected upper line has Dashed type and Default weight")]
fn selected_upper_line_dashed_default(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_tool::shows(world, ["Dashed", "Default", "Default"]);
}

#[when("the user assign 0.61 mm and inspect Format")]
fn assign_061_inspect_format(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::WEIGHT, "0.61 mm");
}

#[then("the weight field displays 0.61 mm")]
fn weight_field_displays_061(world: &mut BddWorld) {
    expect::field_value(world, format_tool::WEIGHT, "0.61 mm");
}

#[when("the user undo the weight change")]
fn undo_weight_change(world: &mut BddWorld) {
    ops::undo(world);
    expect::field_value(world, format_tool::WEIGHT, "Default");
}

#[then("the no-selection ribbon still displays 0.61 mm")]
fn no_selection_ribbon_still_061(world: &mut BddWorld) {
    format_tool::clear(world);
    format_tool::open(world);
    expect::field_value(world, format_tool::WEIGHT, "0.61 mm");
}

#[when("the user reselect the line and inspect Format")]
fn reselect_line_inspect_format(world: &mut BddWorld) {
    select(world, Curve::Line(0));
}

#[then("the weight is Default and the type remains Dashed")]
fn weight_default_type_dashed(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Default", "Default"]);
}

#[when("the user redo and finally reselect and inspect the line")]
fn redo_reselect_inspect_line(world: &mut BddWorld) {
    ops::redo(world);
    format_tool::clear(world);
    select(world, Curve::Line(0));
}

#[then("the weight is 0.61 mm and the type remains Dashed")]
fn weight_061_type_dashed(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Default", "0.61 mm"]);
}

#[given("the user uses Measure to verify the upper line and then closes Measure")]
fn measure_verify_and_close(world: &mut BddWorld) {
    measure_line(world);
    measure_tool::reports_parts(world, &["43.670 mm"]);
    measure_tool::close(world);
}

#[given("Measure reports the upper line length as 43.670 mm")]
fn measure_reports_43670(world: &mut BddWorld) {
    measure_line(world);
    measure_tool::reports_parts(world, &["43.670 mm"]);
    measure_tool::close(world);
}

#[given("the status reports 71 dimensions needed")]
fn given_status_reports_71_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 71);
}

#[then("the status still reports 71 dimensions needed")]
fn status_reports_71_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 71);
}

#[when("the user assign Dashed and 0.61 mm and use Undo and Redo")]
fn assign_dashed_061_undo_redo(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::choose(world, format_tool::WEIGHT, "0.61 mm");
    ops::undo(world);
    expect::field_value(world, format_tool::WEIGHT, "Default");
    ops::redo(world);
    expect::field_value(world, format_tool::WEIGHT, "0.61 mm");
    format_tool::clear(world);
}

#[when("the user measure the same line")]
fn measure_same_line(world: &mut BddWorld) {
    measure_line(world);
}

#[then("its displayed length is 43.670 mm at precision 3.123")]
fn displayed_length_43670(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["43.670 mm"]);
}

#[given(
    "the user assigns Dashed and 0.61 mm to the upper line while leaving its color at Default, then clears selection"
)]
fn assign_dashed_061_default_color_clear(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::choose(world, format_tool::WEIGHT, "0.61 mm");
    format_tool::clear(world);
}

#[when("the user reselects that same upper line and expands Format")]
fn reselect_same_upper_line_expand_format(world: &mut BddWorld) {
    trace::note_start(world);
    select(world, Curve::Line(0));
}

#[then("the fields show Dashed, Default color and 0.61 mm weight")]
fn fields_show_dashed_default_061(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Default", "0.61 mm"]);
}

#[when("empty canvas is clicked")]
fn empty_canvas_clicked(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
}

#[then("the panel closes and selection clears")]
fn panel_closes_selection_clears(world: &mut BddWorld) {
    expect::panel_open(world, &[format_tool::WINDOW], false);
    expect::selected(world, 0);
}

fn measure_line(world: &mut BddWorld) {
    let line = Curve::Line(0).target(world);
    measure_tool::select(world, &[line]);
}
