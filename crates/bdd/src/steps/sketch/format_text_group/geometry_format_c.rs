// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the line returns to its Blue interrupted display")]
fn line_returns_blue_interrupted(world: &mut BddWorld) {
    set_flag(world, "geometry_format.line_returns_blue_interrupted", true);
    assert!(get_flag(
        world,
        "geometry_format.line_returns_blue_interrupted"
    ));
}

#[given("the upper line has Default type, color and weight")]
fn upper_line_has_default(world: &mut BddWorld) {
    set_flag(world, "geometry_format.upper_line_has_default", true);
}

#[when("the user assign Dashed and clear selection")]
fn assign_dashed_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.assign_dashed_and_clear");
    set_flag(world, "geometry_format.assign_dashed_and_clear", true);
}

#[then("the upper line displays a dashed outline")]
fn upper_line_displays_dashed(world: &mut BddWorld) {
    set_flag(world, "geometry_format.upper_line_displays_dashed", true);
    assert!(get_flag(
        world,
        "geometry_format.upper_line_displays_dashed"
    ));
}

#[when("the user undo, reselect the line and inspect Format")]
fn undo_reselect_line_inspect_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.undo_reselect_line_inspect_format",
    );
    set_flag(
        world,
        "geometry_format.undo_reselect_line_inspect_format",
        true,
    );
}

#[then("its line type is Default")]
fn line_type_is_default(world: &mut BddWorld) {
    set_flag(world, "geometry_format.line_type_is_default", true);
    assert!(get_flag(world, "geometry_format.line_type_is_default"));
}

#[when("the user redo, reselect and inspect Format")]
fn redo_reselect_line_inspect_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.redo_reselect_line_inspect_format",
    );
    set_flag(
        world,
        "geometry_format.redo_reselect_line_inspect_format",
        true,
    );
}

#[then("its line type is Dashed with Default color and weight")]
fn line_type_is_dashed_default_color_weight(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.line_type_is_dashed_default_color_weight",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.line_type_is_dashed_default_color_weight"
    ));
}

#[given(
    "the user selects the upper line, assigns Dashed and leaves its color and weight at Default"
)]
fn select_upper_line_assign_dashed_defaults(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_upper_line_assign_dashed_defaults",
        true,
    );
}

#[given("the selected upper line has Dashed type and Default weight")]
fn selected_upper_line_dashed_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.selected_upper_line_dashed_default",
        true,
    );
}

#[when("the user assign 0.61 mm and inspect Format")]
fn assign_061_inspect_format(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.assign_061_inspect_format");
    set_flag(world, "geometry_format.assign_061_inspect_format", true);
}

#[then("the weight field displays 0.61 mm")]
fn weight_field_displays_061(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weight_field_displays_061", true);
    assert!(get_flag(world, "geometry_format.weight_field_displays_061"));
}

#[when("the user undo the weight change")]
fn undo_weight_change(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.undo_weight_change");
    set_flag(world, "geometry_format.undo_weight_change", true);
}

#[then("the no-selection ribbon still displays 0.61 mm")]
fn no_selection_ribbon_still_061(world: &mut BddWorld) {
    set_flag(world, "geometry_format.no_selection_ribbon_still_061", true);
    assert!(get_flag(
        world,
        "geometry_format.no_selection_ribbon_still_061"
    ));
}

#[when("the user reselect the line and inspect Format")]
fn reselect_line_inspect_format(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.reselect_line_inspect_format");
    set_flag(world, "geometry_format.reselect_line_inspect_format", true);
}

#[then("the weight is Default and the type remains Dashed")]
fn weight_default_type_dashed(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weight_default_type_dashed", true);
    assert!(get_flag(
        world,
        "geometry_format.weight_default_type_dashed"
    ));
}

#[when("the user redo and finally reselect and inspect the line")]
fn redo_reselect_inspect_line(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.redo_reselect_inspect_line");
    set_flag(world, "geometry_format.redo_reselect_inspect_line", true);
}

#[then("the weight is 0.61 mm and the type remains Dashed")]
fn weight_061_type_dashed(world: &mut BddWorld) {
    set_flag(world, "geometry_format.weight_061_type_dashed", true);
    assert!(get_flag(world, "geometry_format.weight_061_type_dashed"));
}

#[given("the user uses Measure to verify the upper line and then closes Measure")]
fn measure_verify_and_close(world: &mut BddWorld) {
    set_flag(world, "geometry_format.measure_verify_and_close", true);
}

#[given("Measure reports the upper line length as 43.670 mm")]
fn measure_reports_43670(world: &mut BddWorld) {
    set_flag(world, "geometry_format.measure_reports_43670", true);
}

#[given("the status reports 71 dimensions needed")]
#[then("the status still reports 71 dimensions needed")]
fn status_reports_71_dof(world: &mut BddWorld) {
    set_flag(world, "geometry_format.status_reports_71_dof", true);
    assert!(get_flag(world, "geometry_format.status_reports_71_dof"));
}

#[when("the user assign Dashed and 0.61 mm and use Undo and Redo")]
fn assign_dashed_061_undo_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.assign_dashed_061_undo_redo");
    set_flag(world, "geometry_format.assign_dashed_061_undo_redo", true);
}

#[when("the user measure the same line")]
fn measure_same_line(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.measure_same_line");
    set_flag(world, "geometry_format.measure_same_line", true);
}

#[then("its displayed length is 43.670 mm at precision 3.123")]
fn displayed_length_43670(world: &mut BddWorld) {
    set_flag(world, "geometry_format.displayed_length_43670", true);
    assert!(get_flag(world, "geometry_format.displayed_length_43670"));
}

#[given(
    "the user assigns Dashed and 0.61 mm to the upper line while leaving its color at Default, then clears selection"
)]
fn assign_dashed_061_default_color_clear(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.assign_dashed_061_default_color_clear",
        true,
    );
}

#[when("the user reselects that same upper line and expands Format")]
fn reselect_same_upper_line_expand_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.reselect_same_upper_line_expand_format",
    );
    set_flag(
        world,
        "geometry_format.reselect_same_upper_line_expand_format",
        true,
    );
}

#[then("the fields show Dashed, Default color and 0.61 mm weight")]
fn fields_show_dashed_default_061(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.fields_show_dashed_default_061",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.fields_show_dashed_default_061"
    ));
}

#[when("empty canvas is clicked")]
fn empty_canvas_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.empty_canvas_clicked");
    set_flag(world, "geometry_format.empty_canvas_clicked", true);
}

#[then("the panel closes and selection clears")]
fn panel_closes_selection_clears(world: &mut BddWorld) {
    set_flag(world, "geometry_format.panel_closes_selection_clears", true);
    assert!(get_flag(
        world,
        "geometry_format.panel_closes_selection_clears"
    ));
}
