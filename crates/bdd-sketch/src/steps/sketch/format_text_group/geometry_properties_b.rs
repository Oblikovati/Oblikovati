// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::format_picture;
use super::format_picture::{UPPER, preview_is};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::pick;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors::{CUSTOM, PURPLE};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopen the color dropdown")]
fn reopen_color_dropdown(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::COLOR);
}

#[then("a custom (12)(234)(56) entry is shown")]
fn custom_entry_shown_in_dropdown(world: &mut BddWorld) {
    format_tool::offers(world, &["(12)(234)(56)"]);
}

#[when("the user open Select again")]
fn open_select_again(world: &mut BddWorld) {
    format_tool::choose_row(world, "Select");
}

#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
fn first_custom_green_basic_black_highlighted(world: &mut BddWorld) {
    expect::panel_open(world, &["Color"], true);
    expect::text_shown(world, &["custom color 1 (12, 234, 56)"]);
    expect::widget_checked(world, &["custom color 1 (12, 234, 56)"], false);
    expect::widget_checked(world, &["basic color 17 (0, 0, 0)"], true);
}

#[when("the user select the first custom swatch and expand Define Custom Colors")]
fn select_first_custom_swatch_and_define(world: &mut BddWorld) {
    ops::click_ui(world, "custom color 1 (12, 234, 56)");
    format_tool::define_colors(world);
}

#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
fn rgb_and_hsl_recalled(world: &mut BddWorld) {
    panel_checks::number_is(world, "Red", 12.0);
    panel_checks::number_is(world, "Green", 234.0);
    panel_checks::number_is(world, "Blue", 56.0);
    format_tool::shows_hsl(world, [88, 217, 118]);
}

#[when("the user enter RGB 12, 234, 56, add it to Custom Colors and click OK")]
fn enter_rgb_add_and_ok(world: &mut BddWorld) {
    format_tool::enter_rgb(world, ["12", "234", "56"]);
    ops::click_ui(world, "Add to Custom Colors");
    expect::text_shown(world, &["custom color 1 (12, 234, 56)"]);
    format_tool::click_front(world, "OK");
    expect::panel_open(world, &["Color"], false);
}

#[when("the user reopen Color Select and Define Custom Colors")]
fn reopen_color_select_and_define(world: &mut BddWorld) {
    format_tool::open_colors(world);
    format_tool::define_colors(world);
}

#[when("the user press 0 to insert a leading zero in Hue")]
fn press_zero_leading_in_hue(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Hue", "text");
    clicked.expect("click the field Hue");
    ops::tap_key(world, "Home");
    ops::type_value(world, "0");
}

#[then("Hue displays 088 and the preview remains green")]
fn hue_displays_088_preview_green(world: &mut BddWorld) {
    format_tool::text_is(world, "Hue", "088");
    preview_is(world, CUSTOM);
}

#[when("Ctrl+A selects Hue and 0 replaces it")]
fn ctrl_a_hue_replace_with_zero(world: &mut BddWorld) {
    ops::press_ctrl(world, 'a');
    ops::type_value(world, "0");
}

#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
fn hue_zero_rgb_red_preview(world: &mut BddWorld) {
    for (field, text) in [
        ("Hue", "0"),
        ("Red", "235"),
        ("Green", "12"),
        ("Blue", "12"),
    ] {
        format_tool::text_is(world, field, text);
    }
    preview_is(world, [235, 12, 12]);
}

#[when("the user click Cancel and expand Format")]
fn click_cancel_and_expand_format(world: &mut BddWorld) {
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &["Color"], false);
    format_tool::reopen(world);
}

#[then("the selected segment still shows its accepted color (12)(234)(56)")]
fn selected_segment_still_shows_accepted_color(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::field_value(world, format_tool::COLOR, "(12)(234)(56)");
}

#[when("the user expand Format and choose Default from the color dropdown")]
fn expand_format_and_choose_default_color(world: &mut BddWorld) {
    format_tool::choose(world, format_tool::COLOR, "Default");
}

#[then("the color selector displays Default")]
fn color_selector_displays_default(world: &mut BddWorld) {
    expect::field_value(world, format_tool::COLOR, "Default");
}

#[then("the segment has the purple default appearance")]
fn segment_has_purple_default(world: &mut BddWorld) {
    format_picture::has_color(world, UPPER, PURPLE);
}

#[then("the Ready status remains unchanged from the fixture's initial state")]
fn ready_status_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
pub(super) fn open_geometry_properties_start(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-properties/start.opd");
    pick::look_at_sketch(world);
}

#[when("the user expand Format and open the first Default selector")]
fn expand_format_and_open_first_selector(world: &mut BddWorld) {
    format_tool::drop_list(world, format_tool::LINE_TYPE);
}

#[then("a scrollable list shows line-pattern names and samples")]
fn scrollable_line_pattern_list(world: &mut BddWorld) {
    let rows = ["Continuous", "Dashed", "Dotted", "Dash Dot", "Default"];
    format_tool::offers(world, &rows);
    format_picture::sample_is_broken(world, "Continuous", false);
    format_picture::sample_is_broken(world, "Dashed", true);
}

#[when("the user press Escape and open the bottom Default selector")]
fn escape_and_open_bottom_selector(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    format_tool::list_is_open(world, false);
    format_tool::drop_list(world, format_tool::WEIGHT);
}
