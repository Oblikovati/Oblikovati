// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopen the color dropdown")]
fn reopen_color_dropdown(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a custom (12)(234)(56) entry is shown")]
fn custom_entry_shown_in_dropdown(_world: &mut BddWorld) {
    expect::not_implemented("a custom (12)(234)(56) entry is shown");
}

#[when("the user open Select again")]
fn open_select_again(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
fn first_custom_green_basic_black_highlighted(_world: &mut BddWorld) {
    expect::not_implemented(
        "the first Custom colors swatch is green while the basic black swatch is initially highlighted",
    );
}

#[when("the user select the first custom swatch and expand Define Custom Colors")]
fn select_first_custom_swatch_and_define(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
fn rgb_and_hsl_recalled(_world: &mut BddWorld) {
    expect::not_implemented("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled");
}

#[when("the user enter RGB 12, 234, 56, add it to Custom Colors and click OK")]
fn enter_rgb_add_and_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[when("the user reopen Color Select and Define Custom Colors")]
fn reopen_color_select_and_define(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user press 0 to insert a leading zero in Hue")]
fn press_zero_leading_in_hue(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Hue displays 088 and the preview remains green")]
fn hue_displays_088_preview_green(_world: &mut BddWorld) {
    expect::not_implemented("Hue displays 088 and the preview remains green");
}

#[when("Ctrl+A selects Hue and 0 replaces it")]
fn ctrl_a_hue_replace_with_zero(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
fn hue_zero_rgb_red_preview(_world: &mut BddWorld) {
    expect::not_implemented("Hue is 0 and RGB displays 235, 12, 12 with a red preview");
}

#[when("the user click Cancel and expand Format")]
fn click_cancel_and_expand_format(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the selected segment still shows its accepted color (12)(234)(56)")]
fn selected_segment_still_shows_accepted_color(_world: &mut BddWorld) {
    expect::not_implemented("the selected segment still shows its accepted color (12)(234)(56)");
}

#[when("the user expand Format and choose Default from the color dropdown")]
fn expand_format_and_choose_default_color(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the color selector displays Default")]
fn color_selector_displays_default(world: &mut BddWorld) {
    expect::text_shown(world, &["Default"]);
}

#[then("the segment has the purple default appearance")]
fn segment_has_purple_default(_world: &mut BddWorld) {
    expect::not_implemented("the segment has the purple default appearance");
}

#[then("the Ready status remains unchanged from the fixture's initial state")]
fn ready_status_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the Ready status remains unchanged from the fixture's initial state");
}

#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
fn open_geometry_properties_start(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-properties/start.opd");
}

#[when("the user expand Format and open the first Default selector")]
fn expand_format_and_open_first_selector(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a scrollable list shows line-pattern names and samples")]
fn scrollable_line_pattern_list(_world: &mut BddWorld) {
    expect::not_implemented("a scrollable list shows line-pattern names and samples");
}

#[when("the user press Escape and open the bottom Default selector")]
fn escape_and_open_bottom_selector(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
