// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `line_properties` (#4307).

use super::ops;
use crate::steps::{expect, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch line type is Default")]
#[given("its line color is Default")]
fn sketch_default(world: &mut BddWorld) {
    ops::ensure_sketch_row_visible(world);
}

#[when("I open Properties from the sketch row context menu")]
#[when("the user opens Properties from the sketch row context menu")]
#[given("its geometry properties dialog is open")]
#[given("its geometry properties dialog is open with Scale unchecked")]
fn open_dialog(world: &mut BddWorld) {
    ops::open_sketch_properties(world);
}

#[then("the geometry properties dialog shows line color, line type and line weight controls")]
fn controls(world: &mut BddWorld) {
    for name in ["Line Color", "Line Type", "Line Weight"] {
        let _ = live_controls::await_control(world, "list item", name);
    }
}

#[then("the line type field displays Default")]
fn type_default(world: &mut BddWorld) {
    expect::field_value(world, "Line Type", "Default");
}

#[then("Apply is disabled")]
fn apply_off(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::then_apply_is_disabled(world);
    }
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("I choose Dashed as the line type")]
#[when("the user chooses Dashed as the line type")]
fn choose_dashed(world: &mut BddWorld) {
    ops::choose_combo(world, "Line Type", "Dashed");
}

#[then("the line type field displays Dashed and Apply is enabled")]
fn type_dashed(world: &mut BddWorld) {
    expect::field_value(world, "Line Type", "Dashed");
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("I click Cancel and reopen the sketch properties")]
#[when("the user clicks Cancel and reopens the sketch properties")]
fn cancel_reopen(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
    ops::open_sketch_properties(world);
}

#[then("the properties dialog closes")]
#[then("the geometry properties dialog closes")]
fn dialog_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "list item", "Line Color");
    expect::dialog_open(world, false);
}

#[when("I open the Line Color list")]
#[when("the user opens the Line Color list")]
fn open_colors(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Line Color");
}

#[then("the list offers Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta and White")]
fn color_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Default", "Black", "Red", "Yellow", "Green", "Cyan", "Blue", "Magenta", "White",
        ],
    );
}

#[then("it offers a Select action")]
fn select_row(world: &mut BddWorld) {
    expect::text_shown(world, &["Select"]);
}

#[when("I choose Red")]
#[when("the user chooses Red")]
fn choose_red(world: &mut BddWorld) {
    ops::click_control(world, "Red");
}

#[then("the Line Color field displays Red and Apply is enabled")]
fn color_red(world: &mut BddWorld) {
    expect::field_value(world, "Line Color", "Red");
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the Line Color field displays Default and Apply is disabled")]
fn color_default(world: &mut BddWorld) {
    expect::field_value(world, "Line Color", "Default");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the geometry properties dialog shows Default line color")]
fn color_default_2(world: &mut BddWorld) {
    expect::field_value(world, "Line Color", "Default");
}

#[when("I choose Select from the Line Color list")]
#[when("the user chooses Select from the Line Color list")]
fn choose_select(world: &mut BddWorld) {
    ops::choose_combo(world, "Line Color", "Select");
}

#[then("a color dialog opens with basic color swatches and custom color slots")]
fn color_dialog(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Basic colors", "Custom colors", "Define Custom Colors"],
    );
}

#[when("I choose Define Custom Colors")]
#[when("the user chooses Define Custom Colors")]
fn define(world: &mut BddWorld) {
    ops::click_control(world, "Define Custom Colors");
}

#[then("the dialog expands to show a color field, brightness control and color preview")]
fn expanded(world: &mut BddWorld) {
    expect::text_shown(world, &["Color Field", "Brightness", "Color Preview"]);
}

#[then("it shows hue, saturation, luminance and red, green and blue fields")]
fn number_fields(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Hue", "Saturation", "Luminance", "Red", "Green", "Blue"],
    );
}

#[then("it offers Add to Custom Colors")]
fn add_custom(world: &mut BddWorld) {
    expect::text_shown(world, &["Add to Custom Colors"]);
}

#[when("I cancel the color dialog")]
#[when("the user cancels the color dialog")]
fn cancel_colors(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
}

#[when("I cancel the geometry properties dialog")]
#[when("the user cancels the geometry properties dialog")]
fn cancel_properties(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
}

#[then("the dialog closes without applying a color change")]
fn closed_unapplied(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Define Custom Colors");
    live_controls::await_absent(world, "button", "Apply");
    expect::solid_visible(world);
}

#[when("I open the Line Weight list")]
#[when("the user opens the Line Weight list")]
fn open_weights(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Line Weight");
}

#[then("the list shows Default and numeric millimeter weights with line samples")]
fn weights(world: &mut BddWorld) {
    for name in ["Default", "0.25 mm", "0.51 mm"] {
        let _ = live_controls::await_menu_row(world, name);
    }
}

#[then("0.25 mm is available")]
fn quarter(world: &mut BddWorld) {
    expect::widget_enabled(world, &["0.25 mm"], true);
}

#[when("I choose 0.25 mm")]
#[when("the user chooses 0.25 mm")]
fn choose_quarter(world: &mut BddWorld) {
    ops::click_control(world, "0.25 mm");
}

#[then("the Line Weight field displays 0.25 mm and Apply is enabled")]
fn weight_quarter(world: &mut BddWorld) {
    expect::field_value(world, "Line Weight", "0.25 mm");
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the Line Weight field displays Default and Apply is disabled")]
fn weight_default(world: &mut BddWorld) {
    expect::field_value(world, "Line Weight", "Default");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the scale value is shown as 1.00 and its field is disabled")]
#[then("the scale field is disabled and still shows 1.00")]
fn scale_off(world: &mut BddWorld) {
    expect::field_value(world, "Scale value", "1.00");
    expect::field_enabled(world, "Scale value", false);
}

#[when("I check Scale")]
#[when("the user checks Scale")]
#[when("I clear Scale")]
#[when("the user clears Scale")]
fn toggle_scale(world: &mut BddWorld) {
    ops::click_control(world, "Scale");
}

#[then("the scale field is enabled and shows 1.00")]
fn scale_on(world: &mut BddWorld) {
    expect::field_value(world, "Scale value", "1.00");
    expect::field_enabled(world, "Scale value", true);
}
