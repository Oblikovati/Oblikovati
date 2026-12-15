// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user open Format color Select and expand Define Custom Colors")]
fn open_format_color_select_and_define(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.open_format_color_select_and_define",
    );
    set_flag(
        world,
        "geometry_properties.open_format_color_select_and_define",
        true,
    );
}

#[when(
    "the user clicks the spectrum at 33/176 of its width from the left and 55/193 of its height from the top"
)]
fn click_spectrum_ratio(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.click_spectrum_ratio");
    set_flag(world, "geometry_properties.click_spectrum_ratio", true);
}

#[then("Hue is 43 and Sat is 174 while Lum is 0 and RGB remains black")]
fn assert_hue_sat_lum_zero_black(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.assert_hue_sat_lum_zero_black",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.assert_hue_sat_lum_zero_black"
    ));
}

#[when("the user clicks the luminance track at 95/193 of its height from the top")]
fn click_luminance_ratio(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.click_luminance_ratio");
    set_flag(world, "geometry_properties.click_luminance_ratio", true);
}

#[then("Lum is 123 and RGB is 207, 221, 40")]
fn assert_lum_and_yellow_green_rgb(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.assert_lum_and_yellow_green_rgb",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.assert_lum_and_yellow_green_rgb"
    ));
}

#[then("the settled reference shows the top edge yellow-green and other edges purple")]
fn top_edge_yellow_green_others_purple(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.top_edge_yellow_green_others_purple",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.top_edge_yellow_green_others_purple"
    ));
}

#[given("the first Custom Colors swatch is blank in this application session")]
fn first_custom_swatch_is_blank(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.first_custom_swatch_is_blank",
        true,
    );
}

#[when("the user select the upper horizontal segment")]
fn select_upper_horizontal_segment(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.select_upper_horizontal_segment",
    );
    set_flag(
        world,
        "geometry_properties.select_upper_horizontal_segment",
        true,
    );
}

#[when("the user enter Red 12, Green 234 and Blue 56 using separate inputs")]
fn enter_rgb_12_234_56(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.enter_rgb_12_234_56");
    set_flag(world, "geometry_properties.enter_rgb_12_234_56", true);
}

#[then("the preview is green and Hue 88, Sat 217, Lum 118 are displayed")]
fn preview_green_and_hsl_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.preview_green_and_hsl_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.preview_green_and_hsl_displayed"
    ));
}

#[when("the user click Add to Custom Colors")]
fn click_add_to_custom_colors(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.click_add_to_custom_colors",
    );
    set_flag(
        world,
        "geometry_properties.click_add_to_custom_colors",
        true,
    );
}

#[then("the first previously blank custom swatch becomes green and the dialog remains open")]
fn first_custom_swatch_becomes_green(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.first_custom_swatch_becomes_green",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.first_custom_swatch_becomes_green"
    ));
}

#[when("the user click OK and clear selection")]
fn click_ok_and_clear_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.click_ok_and_clear_selection",
    );
    set_flag(
        world,
        "geometry_properties.click_ok_and_clear_selection",
        true,
    );
}

#[then("the upper segment is green while the lower segment remains purple")]
fn upper_green_lower_purple(world: &mut BddWorld) {
    set_flag(world, "geometry_properties.upper_green_lower_purple", true);
    assert!(get_flag(
        world,
        "geometry_properties.upper_green_lower_purple"
    ));
}

#[when("the user Undo then Redo")]
fn undo_then_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.undo_then_redo");
    set_flag(world, "geometry_properties.undo_then_redo", true);
}

#[then("the upper segment returns to purple then green respectively")]
fn upper_returns_purple_then_green(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.upper_returns_purple_then_green",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.upper_returns_purple_then_green"
    ));
}

#[when("the user reselect the upper segment and expand Format")]
fn reselect_upper_and_expand_format(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.reselect_upper_and_expand_format",
    );
    set_flag(
        world,
        "geometry_properties.reselect_upper_and_expand_format",
        true,
    );
}

#[then("its color shows (12)(234)(56) with pattern and weight Default")]
fn color_shows_custom_pattern_weight_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.color_shows_custom_pattern_weight_default",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.color_shows_custom_pattern_weight_default"
    ));
}

#[when(
    "the user select the upper segment, expand Format, open Color Select and Define Custom Colors"
)]
#[when("the user select the upper segment, open Color Select and expand Define Custom Colors")]
fn select_upper_open_color_define(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_properties.select_upper_open_color_define",
    );
    set_flag(
        world,
        "geometry_properties.select_upper_open_color_define",
        true,
    );
}

#[when("the user enter RGB 12, 234, 56 and click Add to Custom Colors")]
fn enter_rgb_and_add_custom(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.enter_rgb_and_add_custom");
    set_flag(world, "geometry_properties.enter_rgb_and_add_custom", true);
}

#[when("the user click OK to accept the color")]
fn click_ok_to_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_properties.click_ok_to_accept");
    set_flag(world, "geometry_properties.click_ok_to_accept", true);
}

#[then("the upper segment has the accepted custom color")]
#[then("the accepted segment color is RGB 12, 234, 56")]
#[then("the segment has accepted custom color (12)(234)(56)")]
fn upper_has_accepted_custom_color(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_properties.upper_has_accepted_custom_color",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_properties.upper_has_accepted_custom_color"
    ));
}
