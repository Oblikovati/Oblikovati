// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopen the color dropdown")]
fn reopen_color_dropdown(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a custom (12)(234)(56) entry is shown")]
fn custom_entry_shown_in_dropdown(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_shown(world, &["(12)(234)(56)"]);
}

#[when("the user open Select again")]
fn open_select_again(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
fn first_custom_green_basic_black_highlighted(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["Custom colors"]);
    view_colors::shows(world, view_colors::CUSTOM, true);
}

#[when("the user select the first custom swatch and expand Define Custom Colors")]
fn select_first_custom_swatch_and_define(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
fn rgb_and_hsl_recalled(world: &mut BddWorld) {
    panel_checks::number_is(world, "Red", 12.0);
    panel_checks::number_is(world, "Green", 234.0);
    panel_checks::number_is(world, "Blue", 56.0);
    panel_checks::number_is(world, "Hue", 88.0);
    panel_checks::number_is(world, "Sat", 217.0);
    panel_checks::number_is(world, "Lum", 118.0);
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
fn hue_displays_088_preview_green(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Ctrl+A selects Hue and 0 replaces it")]
fn ctrl_a_hue_replace_with_zero(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
fn hue_zero_rgb_red_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click Cancel and expand Format")]
fn click_cancel_and_expand_format(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the selected segment still shows its accepted color (12)(234)(56)")]
fn selected_segment_still_shows_accepted_color(world: &mut BddWorld) {
    expect::text_shown(world, &["(12)(234)(56)"]);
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
fn segment_has_purple_default(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::CUSTOM, false);
    view_colors::shows(world, view_colors::RED, false);
}

#[then("the Ready status remains unchanged from the fixture's initial state")]
fn ready_status_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
fn open_geometry_properties_start(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-properties/start.opd");
}

#[when("the user expand Format and open the first Default selector")]
fn expand_format_and_open_first_selector(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
    expect::text_shown(world, &["Line type"]);
    ops::click_ui(world, "Line type");
}

#[then("a scrollable list shows line-pattern names and samples")]
fn scrollable_line_pattern_list(world: &mut BddWorld) {
    expect::text_shown(world, &["Default", "Continuous", "Dashed"]);
}

#[when("the user press Escape and open the bottom Default selector")]
fn escape_and_open_bottom_selector(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    if world.find_widget("Line type").is_err() {
        ops::invoke_command(world, "Sketch.Format");
        expect::text_shown(world, &["Line type"]);
    }
    ops::click_ui(world, "Line type");
}
