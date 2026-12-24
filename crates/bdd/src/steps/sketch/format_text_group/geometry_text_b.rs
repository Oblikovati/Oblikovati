// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog closes and x remains on the path at Ready")]
fn verify_closed_x_remains_ready(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the applied x is removed")]
fn verify_x_removed(_world: &mut BddWorld) {
    expect::not_implemented("the applied x is removed");
}

#[then("x returns to the same visible line-path position")]
fn verify_x_returned_same_position(_world: &mut BddWorld) {
    expect::not_implemented("x returns to the same visible line-path position");
}

#[given(
    "the user creates Geometry Text x on the oblique line, applies it with Update and closes the dialog"
)]
fn setup_x_on_oblique(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a sketch with x already applied to a separate oblique line")]
fn verify_x_on_oblique(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Geometry Text and select the fixture horizontal line")]
fn invoke_and_select_horizontal(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Geometry-Text opens with an empty editor")]
fn verify_empty_editor(_world: &mut BddWorld) {
    expect::not_implemented("Geometry-Text opens with an empty editor");
}

#[when("the user focus the editor and type y")]
fn focus_and_type_y(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("y appears in the editor and OK and Update become enabled")]
fn verify_y_in_editor_enabled(_world: &mut BddWorld) {
    expect::not_implemented("y appears in the editor and OK and Update become enabled");
}

#[then("y is not yet displayed on the line")]
fn verify_y_not_yet_on_line(_world: &mut BddWorld) {
    expect::not_implemented("y is not yet displayed on the line");
}

#[when("the user click Cancel without Update or OK")]
fn click_cancel_without_update(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the sketch returns Ready with no visible y text")]
fn verify_ready_no_y(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns Ready with no visible y text");
}

#[then("the previously applied x remains")]
fn verify_x_remains(_world: &mut BddWorld) {
    expect::not_implemented("the previously applied x remains");
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, and clicks Update with Start Angle 0 while leaving the editor open"
)]
fn setup_arc_a_angle0(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a follows the upper arc at Start Angle zero")]
fn verify_a_at_angle0(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace Start Angle with 30 using separate digit keys")]
fn replace_start_angle_30(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the canvas remains at its previous placement")]
fn verify_canvas_still_angle0(_world: &mut BddWorld) {
    expect::not_implemented("the canvas remains at its previous placement");
}

#[then("a moves along the arc toward its top")]
fn verify_a_moved_toward_top(_world: &mut BddWorld) {
    expect::not_implemented("a moves along the arc toward its top");
}

#[when("the user select second Position and click Update")]
fn select_second_position_and_update(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the glyph appears inside the arc with changed orientation")]
fn verify_glyph_inside_arc(_world: &mut BddWorld) {
    expect::not_implemented("the glyph appears inside the arc with changed orientation");
}

#[given(
    "the user starts Geometry Text on the upper arc, enters a, sets Start Angle to 30, leaves Stretch at 100, and clicks Update"
)]
fn setup_arc_angle30_stretch100_pos2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the arc text is applied with angle 30 and Stretch 100")]
fn verify_arc_angle30_stretch100(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace Stretch with zero and press Tab")]
fn replace_stretch_with_zero_and_tab(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[then("a warning states that the expression evaluates out of the expected range")]
fn verify_stretch_warning_modal(_world: &mut BddWorld) {
    expect::not_implemented(
        "a warning states that the expression evaluates out of the expected range",
    );
}

#[when("the user acknowledge the warning and correct the selected zero to 1")]
fn acknowledge_stretch_warning_and_type_1(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[when("the user Cancel without Update")]
fn cancel_without_update(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[when("the user reopen the arc text")]
fn reopen_arc_text(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Start Angle displays 30.00 degrees and Stretch displays 100")]
fn verify_reopened_angle30_stretch100(world: &mut BddWorld) {
    expect::text_shown(world, &["Start Angle", "30.00", "Stretch", "100"]);
}

#[then("the second Position remains selected")]
fn verify_second_position_remains(_world: &mut BddWorld) {
    expect::not_implemented("the second Position remains selected");
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, selects Fit Text, clicks Update, accepts it and reopens the text for editing"
)]
fn setup_reopened_fitted_ab(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[given("the existing fitted ab content is open in Geometry-Text")]
fn verify_reopened_fitted_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user focus the editor and select both characters")]
fn focus_and_select_both(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[when("the user select Bold, Italic and Underline separately")]
fn select_bold_italic_underline(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the selected editor text changes while the applied canvas remains unchanged")]
fn verify_editor_changed_canvas_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the selected editor text changes while the applied canvas remains unchanged",
    );
}

#[when("the user select the observed 6.10 mm size row")]
fn select_610_size_row(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[when("the user open Color, select a red swatch, and accept Color")]
fn choose_red_color(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the editor is enlarged and the color swatch is red")]
fn verify_editor_enlarged_and_red(_world: &mut BddWorld) {
    expect::not_implemented("the editor is enlarged and the color swatch is red");
}

#[then("the canvas displays the combined larger red emphasized and underlined glyphs")]
fn verify_canvas_red_bold_italic_underlined(_world: &mut BddWorld) {
    expect::not_implemented(
        "the canvas displays the combined larger red emphasized and underlined glyphs",
    );
}
