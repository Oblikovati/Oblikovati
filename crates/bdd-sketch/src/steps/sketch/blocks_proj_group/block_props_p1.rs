// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::block_props_tool::{self as props, TWO_CIRCLES};
use crate::{
    steps::{expect, sketch::panel_checks},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Geometry Properties is open for Block1:2 and shows Red with Apply disabled")]
#[given("Geometry Properties is open for Block1:2 and shows Red")]
fn props_open_block1_2_red(world: &mut BddWorld) {
    props::open(world, "Block1:2");
    props::shows(world, ["Red", "Default", "Default"]);
    props::is_applied(world);
}

#[when("the user open Geometry Properties for Block1:2")]
fn open_props_block1_2(world: &mut BddWorld) {
    props::open(world, "Block1:2");
}

#[when("the user choose Select from Line Color")]
fn choose_select_from_line_color(world: &mut BddWorld) {
    props::open_colors(world);
}

#[then("the Color window shows Basic colors and Custom colors slots")]
fn color_window_shows_slots(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Basic colors", "Custom colors", "custom color 1"]);
}

#[then("spectrum, luminance, RGB and Hue/Sat/Lum controls appear")]
fn spectrum_rgb_hsl_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Color Field", "Brightness"]);
    for field in ["Red", "Green", "Blue", "Hue", "Saturation", "Luminance"] {
        expect::field_enabled(world, field, true);
    }
}

#[when("the user select an orange basic swatch")]
fn select_orange_swatch(world: &mut BddWorld) {
    props::pick_orange(world);
}

#[then("RGB displays 255, 128, 64 and Hue/Sat/Lum displays 13, 240, 150")]
fn rgb_and_hsl_display_orange(world: &mut BddWorld) {
    let fields = [
        ("Red", 255.0),
        ("Green", 128.0),
        ("Blue", 64.0),
        ("Hue", 13.0),
        ("Saturation", 240.0),
        ("Luminance", 150.0),
    ];
    for (field, value) in fields {
        panel_checks::number_is(world, field, value);
    }
}

#[when("the user cancel the Color window")]
fn cancel_color_window(world: &mut BddWorld) {
    props::close_colors(world, false);
}

#[then("outer Line Color is Red and Apply is disabled")]
fn outer_line_color_red_apply_disabled(world: &mut BddWorld) {
    expect::field_value(world, props::COLOR, "Red");
    props::is_applied(world);
}

#[then("Default line type and weight and Scale off remain")]
fn default_type_weight_scale_off_remain(world: &mut BddWorld) {
    props::shows(world, ["Red", "Default", "Default"]);
    props::has_scale(world, false, 1.0);
}

#[when("the user cancel Geometry Properties")]
fn cancel_geometry_properties(world: &mut BddWorld) {
    props::press(world, "Cancel");
}

#[then("the dialog closes without applying a custom color")]
fn dialog_closes_without_custom_color(world: &mut BddWorld) {
    expect::panel_open(world, &[props::TITLE], false);
    props::block_is(world, &TWO_CIRCLES, crate::steps::sketch::view_colors::RED);
}

#[when("the user choose Line Color Select and select an orange basic swatch")]
#[when("the user choose Line Color Select and select the orange basic swatch")]
fn choose_select_and_orange_swatch(world: &mut BddWorld) {
    props::open_colors(world);
    props::pick_orange(world);
}

#[when("the user clicks OK in the Color window")]
fn clicks_ok_in_color_window(world: &mut BddWorld) {
    props::close_colors(world, true);
}

#[when("the user click OK in the Color window and click Apply in Geometry Properties")]
fn ok_color_and_apply_props(world: &mut BddWorld) {
    props::apply_orange(world);
}

#[then("Geometry Properties shows an orange swatch labeled (255)(128)(64)")]
fn props_shows_orange_swatch_label(world: &mut BddWorld) {
    props::shows(world, ["(255)(128)(64)", "Default", "Default"]);
}

#[then("Apply is disabled and the parent dialog remains open")]
fn apply_disabled_parent_open(world: &mut BddWorld) {
    props::is_applied(world);
}

#[then("the block rectangle and both circles display orange")]
#[then("the unselected rectangle and both inner circles display orange")]
fn block_displays_orange(world: &mut BddWorld) {
    props::block_is(world, &TWO_CIRCLES, props::ORANGE);
}
