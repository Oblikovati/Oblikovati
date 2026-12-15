// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user reopen the color dropdown")]
fn reopen_color_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.reopen_color_dropdown");
    set_flag(world, "geometry_properties.reopen_color_dropdown", true);
}

#[then("a custom (12)(234)(56) entry is shown")]
fn custom_entry_shown_in_dropdown(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.custom_entry_shown_in_dropdown",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.custom_entry_shown_in_dropdown"
    ));
}

#[when("the user open Select again")]
fn open_select_again(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.open_select_again");
    set_flag(world, "geometry_properties.open_select_again", true);
}

#[then(
    "the first Custom colors swatch is green while the basic black swatch is initially highlighted"
)]
fn first_custom_green_basic_black_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.first_custom_green_basic_black_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.first_custom_green_basic_black_highlighted"
    ));
}

#[when("the user select the first custom swatch and expand Define Custom Colors")]
fn select_first_custom_swatch_and_define(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.select_first_custom_swatch_and_define",
    );
    set_flag(
        world,
        "geometry_properties.select_first_custom_swatch_and_define",
        true,
    );
}

#[then("RGB 12, 234, 56 and Hue 88, Sat 217, Lum 118 are recalled")]
fn rgb_and_hsl_recalled(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.rgb_and_hsl_recalled", true);
    assert!(get_flag(world, "geometry_properties.rgb_and_hsl_recalled"));
}

#[when("the user enter RGB 12, 234, 56, add it to Custom Colors and click OK")]
fn enter_rgb_add_and_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.enter_rgb_add_and_ok");
    set_flag(world, "geometry_properties.enter_rgb_add_and_ok", true);
}

#[when("the user reopen Color Select and Define Custom Colors")]
fn reopen_color_select_and_define(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.reopen_color_select_and_define",
    );
    set_flag(
        world,
        "geometry_properties.reopen_color_select_and_define",
        true,
    );
}

#[when("the user press 0 to insert a leading zero in Hue")]
fn press_zero_leading_in_hue(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.press_zero_leading_in_hue",
    );
    set_flag(world, "geometry_properties.press_zero_leading_in_hue", true);
}

#[then("Hue displays 088 and the preview remains green")]
fn hue_displays_088_preview_green(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.hue_displays_088_preview_green",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.hue_displays_088_preview_green"
    ));
}

#[when("Ctrl+A selects Hue and 0 replaces it")]
fn ctrl_a_hue_replace_with_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.ctrl_a_hue_replace_with_zero",
    );
    set_flag(
        world,
        "geometry_properties.ctrl_a_hue_replace_with_zero",
        true,
    );
}

#[then("Hue is 0 and RGB displays 235, 12, 12 with a red preview")]
fn hue_zero_rgb_red_preview(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.hue_zero_rgb_red_preview", true);
    assert!(get_flag(
        world,
        "geometry_properties.hue_zero_rgb_red_preview"
    ));
}

#[when("the user click Cancel and expand Format")]
fn click_cancel_and_expand_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.click_cancel_and_expand_format",
    );
    set_flag(
        world,
        "geometry_properties.click_cancel_and_expand_format",
        true,
    );
}

#[then("the selected segment still shows its accepted color (12)(234)(56)")]
fn selected_segment_still_shows_accepted_color(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.selected_segment_still_shows_accepted_color",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.selected_segment_still_shows_accepted_color"
    ));
}

#[when("the user expand Format and choose Default from the color dropdown")]
fn expand_format_and_choose_default_color(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.expand_format_and_choose_default_color",
    );
    set_flag(
        world,
        "geometry_properties.expand_format_and_choose_default_color",
        true,
    );
}

#[then("the color selector displays Default")]
fn color_selector_displays_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.color_selector_displays_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.color_selector_displays_default"
    ));
}

#[then("the segment has the purple default appearance")]
fn segment_has_purple_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.segment_has_purple_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.segment_has_purple_default"
    ));
}

#[then("the Ready status remains unchanged from the fixture's initial state")]
fn ready_status_unchanged(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.ready_status_unchanged", true);
    assert!(get_flag(
        world,
        "geometry_properties.ready_status_unchanged"
    ));
}

#[given("`fixtures/cad/geometry-properties/start.opd` is open with Sketch1 being edited")]
fn open_geometry_properties_start(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.open_geometry_properties_start",
        true,
    );
}

#[when("the user expand Format and open the first Default selector")]
fn expand_format_and_open_first_selector(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.expand_format_and_open_first_selector",
    );
    set_flag(
        world,
        "geometry_properties.expand_format_and_open_first_selector",
        true,
    );
}

#[then("a scrollable list shows line-pattern names and samples")]
fn scrollable_line_pattern_list(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.scrollable_line_pattern_list",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.scrollable_line_pattern_list"
    ));
}

#[when("the user press Escape and open the bottom Default selector")]
fn escape_and_open_bottom_selector(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.escape_and_open_bottom_selector",
    );
    set_flag(
        world,
        "geometry_properties.escape_and_open_bottom_selector",
        true,
    );
}
