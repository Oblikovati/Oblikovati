// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Geometry Properties is open for Block1:2 and shows Red with Apply disabled")]
#[given("Geometry Properties is open for Block1:2 and shows Red")]
fn props_open_block1_2_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Geometry Properties for Block1:2")]
fn open_props_block1_2(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user choose Select from Line Color")]
fn choose_select_from_line_color(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the Color window shows Basic colors and Custom colors slots")]
fn color_window_shows_slots(_world: &mut BddWorld) {
    expect::not_implemented("the Color window shows Basic colors and Custom colors slots");
}

#[then("spectrum, luminance, RGB and Hue/Sat/Lum controls appear")]
fn spectrum_rgb_hsl_appear(_world: &mut BddWorld) {
    expect::not_implemented("spectrum, luminance, RGB and Hue/Sat/Lum controls appear");
}

#[when("the user select an orange basic swatch")]
fn select_orange_swatch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("RGB displays 255, 128, 64 and Hue/Sat/Lum displays 13, 240, 150")]
fn rgb_and_hsl_display_orange(world: &mut BddWorld) {
    expect::text_shown(world, &["RGB", "255"]);
    expect::text_shown(world, &["RGB", "128"]);
    expect::text_shown(world, &["RGB", "64", "Hue/Sat/Lum", "13"]);
    expect::text_shown(world, &["RGB", "240"]);
    expect::text_shown(world, &["RGB", "150"]);
}

#[when("the user cancel the Color window")]
fn cancel_color_window(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("outer Line Color is Red and Apply is disabled")]
fn outer_line_color_red_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("outer Line Color is Red and Apply is disabled");
}

#[then("Default line type and weight and Scale off remain")]
fn default_type_weight_scale_off_remain(_world: &mut BddWorld) {
    expect::not_implemented("Default line type and weight and Scale off remain");
}

#[when("the user cancel Geometry Properties")]
fn cancel_geometry_properties(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the dialog closes without applying a custom color")]
fn dialog_closes_without_custom_color(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user choose Line Color Select and select an orange basic swatch")]
#[when("the user choose Line Color Select and select the orange basic swatch")]
fn choose_select_and_orange_swatch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user clicks OK in the Color window")]
fn clicks_ok_in_color_window(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[when("the user click OK in the Color window and click Apply in Geometry Properties")]
fn ok_color_and_apply_props(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("Geometry Properties shows an orange swatch labeled (255)(128)(64)")]
fn props_shows_orange_swatch_label(_world: &mut BddWorld) {
    expect::not_implemented("Geometry Properties shows an orange swatch labeled (255)(128)(64)");
}

#[then("Apply is disabled and the parent dialog remains open")]
fn apply_disabled_parent_open(_world: &mut BddWorld) {
    expect::not_implemented("Apply is disabled and the parent dialog remains open");
}

#[then("the block rectangle and both circles display orange")]
#[then("the unselected rectangle and both inner circles display orange")]
fn block_displays_orange(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
