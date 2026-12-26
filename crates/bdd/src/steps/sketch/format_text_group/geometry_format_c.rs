// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the line returns to its Blue interrupted display")]
fn line_returns_blue_interrupted(_world: &mut BddWorld) {
    expect::not_implemented("the line returns to its Blue interrupted display");
}

#[given("the upper line has Default type, color and weight")]
fn upper_line_has_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user assign Dashed and clear selection")]
fn assign_dashed_and_clear(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the upper line displays a dashed outline")]
fn upper_line_displays_dashed(_world: &mut BddWorld) {
    expect::not_implemented("the upper line displays a dashed outline");
}

#[when("the user undo, reselect the line and inspect Format")]
fn undo_reselect_line_inspect_format(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("its line type is Default")]
fn line_type_is_default(_world: &mut BddWorld) {
    expect::not_implemented("its line type is Default");
}

#[when("the user redo, reselect and inspect Format")]
fn redo_reselect_line_inspect_format(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("its line type is Dashed with Default color and weight")]
fn line_type_is_dashed_default_color_weight(_world: &mut BddWorld) {
    expect::not_implemented("its line type is Dashed with Default color and weight");
}

#[given(
    "the user selects the upper line, assigns Dashed and leaves its color and weight at Default"
)]
fn select_upper_line_assign_dashed_defaults(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the selected upper line has Dashed type and Default weight")]
fn selected_upper_line_dashed_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user assign 0.61 mm and inspect Format")]
fn assign_061_inspect_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the weight field displays 0.61 mm")]
fn weight_field_displays_061(world: &mut BddWorld) {
    expect::text_shown(world, &["0.61 mm"]);
}

#[when("the user undo the weight change")]
fn undo_weight_change(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the no-selection ribbon still displays 0.61 mm")]
fn no_selection_ribbon_still_061(world: &mut BddWorld) {
    expect::text_shown(world, &["0.61 mm"]);
}

#[when("the user reselect the line and inspect Format")]
fn reselect_line_inspect_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the weight is Default and the type remains Dashed")]
fn weight_default_type_dashed(_world: &mut BddWorld) {
    expect::not_implemented("the weight is Default and the type remains Dashed");
}

#[when("the user redo and finally reselect and inspect the line")]
fn redo_reselect_inspect_line(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the weight is 0.61 mm and the type remains Dashed")]
fn weight_061_type_dashed(_world: &mut BddWorld) {
    expect::not_implemented("the weight is 0.61 mm and the type remains Dashed");
}

#[given("the user uses Measure to verify the upper line and then closes Measure")]
fn measure_verify_and_close(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Measure reports the upper line length as 43.670 mm")]
fn measure_reports_43670(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the status reports 71 dimensions needed")]
fn given_status_reports_71_dof(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the status still reports 71 dimensions needed")]
fn status_reports_71_dof(world: &mut BddWorld) {
    ops::verify_dof_queried(world, Some(71));
}

#[when("the user assign Dashed and 0.61 mm and use Undo and Redo")]
fn assign_dashed_061_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user measure the same line")]
fn measure_same_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("its displayed length is 43.670 mm at precision 3.123")]
fn displayed_length_43670(_world: &mut BddWorld) {
    expect::not_implemented("its displayed length is 43.670 mm at precision 3.123");
}

#[given(
    "the user assigns Dashed and 0.61 mm to the upper line while leaving its color at Default, then clears selection"
)]
fn assign_dashed_061_default_color_clear(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reselects that same upper line and expands Format")]
fn reselect_same_upper_line_expand_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the fields show Dashed, Default color and 0.61 mm weight")]
fn fields_show_dashed_default_061(_world: &mut BddWorld) {
    expect::not_implemented("the fields show Dashed, Default color and 0.61 mm weight");
}

#[when("empty canvas is clicked")]
fn empty_canvas_clicked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the panel closes and selection clears")]
fn panel_closes_selection_clears(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}
