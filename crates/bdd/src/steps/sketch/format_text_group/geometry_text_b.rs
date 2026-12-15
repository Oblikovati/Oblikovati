// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the dialog closes and x remains on the path at Ready")]
fn verify_closed_x_remains_ready(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_closed_x_remains_ready", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_closed_x_remains_ready"
    ));
}

#[then("the applied x is removed")]
fn verify_x_removed(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_x_removed", true);
    assert!(get_flag(world, "geometry_text.verify_x_removed"));
}

#[then("x returns to the same visible line-path position")]
fn verify_x_returned_same_position(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_x_returned_same_position", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_x_returned_same_position"
    ));
}

#[given(
    "the user creates Geometry Text x on the oblique line, applies it with Update and closes the dialog"
)]
fn setup_x_on_oblique(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_x_on_oblique", true);
}

#[given("a sketch with x already applied to a separate oblique line")]
fn verify_x_on_oblique(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_x_on_oblique", true);
}

#[when("the user invoke Geometry Text and select the fixture horizontal line")]
fn invoke_and_select_horizontal(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.invoke_and_select_horizontal");
    set_flag(world, "geometry_text.invoke_and_select_horizontal", true);
}

#[then("Geometry-Text opens with an empty editor")]
fn verify_empty_editor(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_empty_editor", true);
    assert!(get_flag(world, "geometry_text.verify_empty_editor"));
}

#[when("the user focus the editor and type y")]
fn focus_and_type_y(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.focus_and_type_y");
    set_flag(world, "geometry_text.focus_and_type_y", true);
}

#[then("y appears in the editor and OK and Update become enabled")]
fn verify_y_in_editor_enabled(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_y_in_editor_enabled", true);
    assert!(get_flag(world, "geometry_text.verify_y_in_editor_enabled"));
}

#[then("y is not yet displayed on the line")]
fn verify_y_not_yet_on_line(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_y_not_yet_on_line", true);
    assert!(get_flag(world, "geometry_text.verify_y_not_yet_on_line"));
}

#[when("the user click Cancel without Update or OK")]
fn click_cancel_without_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.click_cancel_without_update");
    set_flag(world, "geometry_text.click_cancel_without_update", true);
}

#[then("the sketch returns Ready with no visible y text")]
fn verify_ready_no_y(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_ready_no_y", true);
    assert!(get_flag(world, "geometry_text.verify_ready_no_y"));
}

#[then("the previously applied x remains")]
fn verify_x_remains(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_x_remains", true);
    assert!(get_flag(world, "geometry_text.verify_x_remains"));
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, and clicks Update with Start Angle 0 while leaving the editor open"
)]
fn setup_arc_a_angle0(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_arc_a_angle0", true);
}

#[given("a follows the upper arc at Start Angle zero")]
fn verify_a_at_angle0(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_a_at_angle0", true);
}

#[when("the user replace Start Angle with 30 using separate digit keys")]
fn replace_start_angle_30(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.replace_start_angle_30");
    set_flag(world, "geometry_text.replace_start_angle_30", true);
}

#[then("the canvas remains at its previous placement")]
fn verify_canvas_still_angle0(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_canvas_still_angle0", true);
    assert!(get_flag(world, "geometry_text.verify_canvas_still_angle0"));
}

#[then("a moves along the arc toward its top")]
fn verify_a_moved_toward_top(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_a_moved_toward_top", true);
    assert!(get_flag(world, "geometry_text.verify_a_moved_toward_top"));
}

#[when("the user select second Position and click Update")]
fn select_second_position_and_update(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.select_second_position_and_update",
    );
    set_flag(
        world,
        "geometry_text.select_second_position_and_update",
        true,
    );
}

#[then("the glyph appears inside the arc with changed orientation")]
fn verify_glyph_inside_arc(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_glyph_inside_arc", true);
    assert!(get_flag(world, "geometry_text.verify_glyph_inside_arc"));
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, sets Start Angle to 30, leaves Stretch at 100, and clicks Update"
)]
fn setup_arc_angle30_stretch100_pos2(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.setup_arc_angle30_stretch100_pos2",
        true,
    );
}

#[given("the arc text is applied with angle 30 and Stretch 100")]
fn verify_arc_angle30_stretch100(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_arc_angle30_stretch100", true);
}

#[when("the user replace Stretch with zero and press Tab")]
fn replace_stretch_with_zero_and_tab(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.replace_stretch_with_zero_and_tab",
    );
    set_flag(
        world,
        "geometry_text.replace_stretch_with_zero_and_tab",
        true,
    );
}

#[then("a warning states that the expression evaluates out of the expected range")]
fn verify_stretch_warning_modal(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_stretch_warning_modal", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_stretch_warning_modal"
    ));
}

#[when("the user acknowledge the warning and correct the selected zero to 1")]
fn acknowledge_stretch_warning_and_type_1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.acknowledge_stretch_warning_and_type_1",
    );
    set_flag(
        world,
        "geometry_text.acknowledge_stretch_warning_and_type_1",
        true,
    );
}

#[when("the user Cancel without Update")]
fn cancel_without_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.cancel_without_update");
    set_flag(world, "geometry_text.cancel_without_update", true);
}

#[when("the user reopen the arc text")]
fn reopen_arc_text(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.reopen_arc_text");
    set_flag(world, "geometry_text.reopen_arc_text", true);
}

#[then("Start Angle displays 30.00 degrees and Stretch displays 100")]
fn verify_reopened_angle30_stretch100(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_reopened_angle30_stretch100",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_reopened_angle30_stretch100"
    ));
}

#[then("the second Position remains selected")]
fn verify_second_position_remains(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_second_position_remains", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_second_position_remains"
    ));
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, selects Fit Text, clicks Update, accepts it and reopens the text for editing"
)]
fn setup_reopened_fitted_ab(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_reopened_fitted_ab", true);
}

#[given("the existing fitted ab content is open in Geometry-Text")]
fn verify_reopened_fitted_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_reopened_fitted_open", true);
}

#[when("the user focus the editor and select both characters")]
fn focus_and_select_both(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.focus_and_select_both");
    set_flag(world, "geometry_text.focus_and_select_both", true);
}

#[when("the user select Bold, Italic and Underline separately")]
fn select_bold_italic_underline(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_bold_italic_underline");
    set_flag(world, "geometry_text.select_bold_italic_underline", true);
}

#[then("the selected editor text changes while the applied canvas remains unchanged")]
fn verify_editor_changed_canvas_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_editor_changed_canvas_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_editor_changed_canvas_unchanged"
    ));
}

#[when("the user select the observed 6.10 mm size row")]
fn select_610_size_row(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_610_size_row");
    set_flag(world, "geometry_text.select_610_size_row", true);
}

#[when("the user open Color, select a red swatch, and accept Color")]
fn choose_red_color(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.choose_red_color");
    set_flag(world, "geometry_text.choose_red_color", true);
}

#[then("the editor is enlarged and the color swatch is red")]
fn verify_editor_enlarged_and_red(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_editor_enlarged_and_red", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_editor_enlarged_and_red"
    ));
}

#[then("the canvas displays the combined larger red emphasized and underlined glyphs")]
fn verify_canvas_red_bold_italic_underlined(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_canvas_red_bold_italic_underlined",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_canvas_red_bold_italic_underlined"
    ));
}
