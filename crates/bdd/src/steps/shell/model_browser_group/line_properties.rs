// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `line_properties` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the sketch line type is Default")]
#[given("its line color is Default")]
fn sketch_default(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "sketch_default");
}

#[when("I open Properties from the sketch row context menu")]
#[when("the user opens Properties from the sketch row context menu")]
#[given("its geometry properties dialog is open")]
#[given("its geometry properties dialog is open with Scale unchecked")]
fn open_dialog(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "open_dialog");
}

#[then("the geometry properties dialog shows line color, line type and line weight controls")]
fn controls(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "controls");
}

#[then("the line type field displays Default")]
fn type_default(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "type_default");
}

#[then("Apply is disabled")]
fn apply_off(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "apply_off");
}

#[then("Apply is enabled")]
fn apply_on(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "apply_on");
}

#[when("I choose Dashed as the line type")]
#[when("the user chooses Dashed as the line type")]
fn choose_dashed(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "choose_dashed");
}

#[then("the line type field displays Dashed and Apply is enabled")]
fn type_dashed(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "type_dashed");
}

#[when("I click Cancel and reopen the sketch properties")]
#[when("the user clicks Cancel and reopens the sketch properties")]
fn cancel_reopen(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "cancel_reopen");
}

#[then("the properties dialog closes")]
#[then("the geometry properties dialog closes")]
fn dialog_closed(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "dialog_closed");
}

#[when("I open the Line Color list")]
#[when("the user opens the Line Color list")]
fn open_colors(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "open_colors");
}

#[then("the list offers Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta and White")]
fn color_rows(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "color_rows");
}

#[then("it offers a Select action")]
fn select_row(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "select_row");
}

#[when("I choose Red")]
#[when("the user chooses Red")]
fn choose_red(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "choose_red");
}

#[then("the Line Color field displays Red and Apply is enabled")]
fn color_red(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "color_red");
}

#[then("the Line Color field displays Default and Apply is disabled")]
#[then("the geometry properties dialog shows Default line color")]
fn color_default(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "color_default");
}

#[when("I choose Select from the Line Color list")]
#[when("the user chooses Select from the Line Color list")]
fn choose_select(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "choose_select");
}

#[then("a color dialog opens with basic color swatches and custom color slots")]
fn color_dialog(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "color_dialog");
}

#[when("I choose Define Custom Colors")]
#[when("the user chooses Define Custom Colors")]
fn define(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "define");
}

#[then("the dialog expands to show a color field, brightness control and color preview")]
fn expanded(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "expanded");
}

#[then("it shows hue, saturation, luminance and red, green and blue fields")]
fn number_fields(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "number_fields");
}

#[then("it offers Add to Custom Colors")]
fn add_custom(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "add_custom");
}

#[when("I cancel the color dialog")]
#[when("the user cancels the color dialog")]
fn cancel_colors(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "cancel_colors");
}

#[when("I cancel the geometry properties dialog")]
#[when("the user cancels the geometry properties dialog")]
fn cancel_properties(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "cancel_properties");
}

#[then("the dialog closes without applying a color change")]
fn closed_unapplied(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "closed_unapplied");
}

#[when("I open the Line Weight list")]
#[when("the user opens the Line Weight list")]
fn open_weights(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "open_weights");
}

#[then("the list shows Default and numeric millimeter weights with line samples")]
fn weights(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "weights");
}

#[then("0.25 mm is available")]
fn quarter(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "quarter");
}

#[when("I choose 0.25 mm")]
#[when("the user chooses 0.25 mm")]
fn choose_quarter(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "choose_quarter");
}

#[then("the Line Weight field displays 0.25 mm and Apply is enabled")]
fn weight_quarter(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "weight_quarter");
}

#[then("the Line Weight field displays Default and Apply is disabled")]
fn weight_default(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "weight_default");
}

#[then("the scale value is shown as 1.00 and its field is disabled")]
#[then("the scale field is disabled and still shows 1.00")]
fn scale_off(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "scale_off");
}

#[when("I check Scale")]
#[when("the user checks Scale")]
#[when("I clear Scale")]
#[when("the user clears Scale")]
fn toggle_scale(world: &mut BddWorld) {
    step_op(world, "mb.line_props", "toggle_scale");
}

#[then("the scale field is enabled and shows 1.00")]
fn scale_on(world: &mut BddWorld) {
    step_check(world, "mb.line_props", "scale_on");
}
