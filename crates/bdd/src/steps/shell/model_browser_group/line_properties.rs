// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `line_properties` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the sketch line type is Default")]
#[given("its line color is Default")]
fn sketch_default(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open Properties from the sketch row context menu")]
#[when("the user opens Properties from the sketch row context menu")]
#[given("its geometry properties dialog is open")]
#[given("its geometry properties dialog is open with Scale unchecked")]
fn open_dialog(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the geometry properties dialog shows line color, line type and line weight controls")]
fn controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the geometry properties dialog shows line color, line type and line weight controls",
    );
}

#[then("the line type field displays Default")]
fn type_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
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
    ops::click_control(world, "Type");
}

#[then("the line type field displays Dashed and Apply is enabled")]
fn type_dashed(world: &mut BddWorld) {
    expect::text_shown(world, &["Dashed"]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("I click Cancel and reopen the sketch properties")]
#[when("the user clicks Cancel and reopens the sketch properties")]
fn cancel_reopen(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the properties dialog closes")]
#[then("the geometry properties dialog closes")]
fn dialog_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Properties", "dialog_closed");
}

#[when("I open the Line Color list")]
#[when("the user opens the Line Color list")]
fn open_colors(world: &mut BddWorld) {
    ops::click_control(world, "Color");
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
    expect::text_shown(world, &["Red"]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the Line Color field displays Default and Apply is disabled")]
fn color_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the geometry properties dialog shows Default line color")]
fn color_default_2(_world: &mut BddWorld) {
    expect::not_implemented("the geometry properties dialog shows Default line color");
}

#[when("I choose Select from the Line Color list")]
#[when("the user chooses Select from the Line Color list")]
fn choose_select(world: &mut BddWorld) {
    ops::click_control(world, "Color");
}

#[then("a color dialog opens with basic color swatches and custom color slots")]
fn color_dialog(_world: &mut BddWorld) {
    expect::not_implemented(
        "a color dialog opens with basic color swatches and custom color slots",
    );
}

#[when("I choose Define Custom Colors")]
#[when("the user chooses Define Custom Colors")]
fn define(world: &mut BddWorld) {
    ops::click_control(world, "Define Custom Colors");
}

#[then("the dialog expands to show a color field, brightness control and color preview")]
fn expanded(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog expands to show a color field, brightness control and color preview",
    );
}

#[then("it shows hue, saturation, luminance and red, green and blue fields")]
fn number_fields(_world: &mut BddWorld) {
    expect::not_implemented("it shows hue, saturation, luminance and red, green and blue fields");
}

#[then("it offers Add to Custom Colors")]
fn add_custom(world: &mut BddWorld) {
    expect::text_shown(world, &["Add to Custom Colors"]);
}

#[when("I cancel the color dialog")]
#[when("the user cancels the color dialog")]
fn cancel_colors(world: &mut BddWorld) {
    ops::click_control(world, "Color");
}

#[when("I cancel the geometry properties dialog")]
#[when("the user cancels the geometry properties dialog")]
fn cancel_properties(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("the dialog closes without applying a color change")]
fn closed_unapplied(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Color", "closed_unapplied");
}

#[when("I open the Line Weight list")]
#[when("the user opens the Line Weight list")]
fn open_weights(world: &mut BddWorld) {
    ops::click_control(world, "Weight");
}

#[then("the list shows Default and numeric millimeter weights with line samples")]
fn weights(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list shows Default and numeric millimeter weights with line samples",
    );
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
    expect::text_shown(world, &["0.25 mm"]);
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the Line Weight field displays Default and Apply is disabled")]
fn weight_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the scale value is shown as 1.00 and its field is disabled")]
#[then("the scale field is disabled and still shows 1.00")]
fn scale_off(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I check Scale")]
#[when("the user checks Scale")]
#[when("I clear Scale")]
#[when("the user clears Scale")]
fn toggle_scale(world: &mut BddWorld) {
    ops::click_control(world, "Scale");
}

#[then("the scale field is enabled and shows 1.00")]
fn scale_on(_world: &mut BddWorld) {
    expect::not_implemented("the scale field is enabled and shows 1.00");
}
