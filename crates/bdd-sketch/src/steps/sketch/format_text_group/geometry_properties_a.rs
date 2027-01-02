// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::format_picture;
use super::format_picture::{LOWER, OTHER_EDGES, TOP_EDGE, UPPER, preview_is};
use super::format_tool;
use super::geometry_properties_b::open_geometry_properties_start;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::view_colors::{CUSTOM, PURPLE};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn click_widget_ratio(world: &mut BddWorld, name: &str, rx: f64, ry: f64) {
    let node = world.find_widget(name).expect(name);
    let [x, y, w, h] = node.bounds.expect("widget bounds");
    let px = x.saturating_add((f64::from(w) * rx).round() as i16);
    let py = y.saturating_add((f64::from(h) * ry).round() as i16);
    world.click_at([px, py]).expect("click widget ratio");
}

fn assert_color_field_near(world: &BddWorld, label: &str, expected: i32, tol: i32) {
    let ok = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        let node = world.find_widget(label).ok()?;
        let val = node.value.trim().parse::<i32>().ok()?;
        ((val - expected).abs() <= tol).then_some(val)
    });
    assert!(
        ok.is_some(),
        "ColorDialog field {label:?}: expected {expected} +/- {tol}, got {:?}",
        world.find_widget(label).map(|n| n.value)
    );
}

const YELLOW_GREEN: view_colors::Color = [207, 221, 40];

#[when("the user open Format color Select and expand Define Custom Colors")]
fn open_format_color_select_and_define(world: &mut BddWorld) {
    format_tool::open_colors(world);
    format_tool::define_colors(world);
}

#[when(
    "the user clicks the spectrum at 33/176 of its width from the left and 55/193 of its height from the top"
)]
fn click_spectrum_ratio(world: &mut BddWorld) {
    click_widget_ratio(world, "Color Field", 33.0 / 176.0, 55.0 / 193.0);
}

#[then("Hue is 43 and Sat is 174 while Lum is 0 and RGB remains black")]
fn assert_hue_sat_lum_zero_black(world: &mut BddWorld) {
    assert_color_field_near(world, "Hue", 43, 3);
    assert_color_field_near(world, "Saturation", 174, 3);
    assert_color_field_near(world, "Luminance", 0, 0);
    assert_color_field_near(world, "Red", 0, 0);
    assert_color_field_near(world, "Green", 0, 0);
    assert_color_field_near(world, "Blue", 0, 0);
}

#[when("the user clicks the luminance track at 95/193 of its height from the top")]
fn click_luminance_ratio(world: &mut BddWorld) {
    click_widget_ratio(world, "Brightness", 0.5, 95.0 / 193.0);
}

#[then("Lum is 123 and RGB is 207, 221, 40")]
fn assert_lum_and_yellow_green_rgb(world: &mut BddWorld) {
    assert_color_field_near(world, "Luminance", 123, 3);
    assert_color_field_near(world, "Red", 207, 15);
    assert_color_field_near(world, "Green", 221, 10);
    assert_color_field_near(world, "Blue", 40, 10);
}

#[then("the settled reference shows the top edge yellow-green and other edges purple")]
fn top_edge_yellow_green_others_purple(world: &mut BddWorld) {
    format_picture::has_color(world, TOP_EDGE, YELLOW_GREEN);
    for edge in OTHER_EDGES {
        format_picture::has_color(world, edge, PURPLE);
    }
}

#[given("the first Custom Colors swatch is blank in this application session")]
fn first_custom_swatch_is_blank(world: &mut BddWorld) {
    // The custom colors stay for the session, and an earlier scenario can use the same session.
    world.restart_app().expect("restart the application");
    open_geometry_properties_start(world);
    format_tool::open_colors(world);
    expect::text_shown(world, &["custom color 1 (255, 255, 255)"]);
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &["Color"], false);
}

#[when("the user select the upper horizontal segment")]
fn select_upper_horizontal_segment(world: &mut BddWorld) {
    format_picture::select(world, UPPER);
}

#[when("the user enter Red 12, Green 234 and Blue 56 using separate inputs")]
fn enter_rgb_12_234_56(world: &mut BddWorld) {
    format_tool::enter_rgb(world, ["12", "234", "56"]);
}

#[then("the preview is green and Hue 88, Sat 217, Lum 118 are displayed")]
fn preview_green_and_hsl_displayed(world: &mut BddWorld) {
    preview_is(world, CUSTOM);
    format_tool::shows_hsl(world, [88, 217, 118]);
}

#[when("the user click Add to Custom Colors")]
fn click_add_to_custom_colors(world: &mut BddWorld) {
    ops::click_ui(world, "Add to Custom Colors");
}

#[then("the first previously blank custom swatch becomes green and the dialog remains open")]
fn first_custom_swatch_becomes_green(world: &mut BddWorld) {
    expect::text_shown(world, &["custom color 1 (12, 234, 56)"]);
    expect::panel_open(world, &["Color"], true);
}

#[when("the user click OK and clear selection")]
fn click_ok_and_clear_selection(world: &mut BddWorld) {
    accept_color(world);
    format_tool::clear(world);
}

#[then("the upper segment is green while the lower segment remains purple")]
fn upper_green_lower_purple(world: &mut BddWorld) {
    format_picture::has_color(world, UPPER, CUSTOM);
    format_picture::has_color(world, LOWER, PURPLE);
}

#[when("the user Undo then Redo")]
fn undo_then_redo(world: &mut BddWorld) {
    ops::undo(world);
    format_picture::has_color(world, UPPER, PURPLE);
    ops::redo(world);
}

#[then("the upper segment returns to purple then green respectively")]
fn upper_returns_purple_then_green(world: &mut BddWorld) {
    format_picture::has_color(world, UPPER, CUSTOM);
    format_picture::has_color(world, LOWER, PURPLE);
}

#[when("the user reselect the upper segment and expand Format")]
fn reselect_upper_and_expand_format(world: &mut BddWorld) {
    format_picture::select(world, UPPER);
}

#[then("its color shows (12)(234)(56) with pattern and weight Default")]
fn color_shows_custom_pattern_weight_default(world: &mut BddWorld) {
    format_tool::shows(world, ["Default", "(12)(234)(56)", "Default"]);
}

#[when(
    "the user select the upper segment, expand Format, open Color Select and Define Custom Colors"
)]
#[when("the user select the upper segment, open Color Select and expand Define Custom Colors")]
fn select_upper_open_color_define(world: &mut BddWorld) {
    format_picture::select(world, UPPER);
    format_tool::open_colors(world);
    format_tool::define_colors(world);
}

#[when("the user enter RGB 12, 234, 56 and click Add to Custom Colors")]
fn enter_rgb_and_add_custom(world: &mut BddWorld) {
    format_tool::enter_rgb(world, ["12", "234", "56"]);
    ops::click_ui(world, "Add to Custom Colors");
    expect::text_shown(world, &["custom color 1 (12, 234, 56)"]);
}

#[when("the user click OK to accept the color")]
fn click_ok_to_accept(world: &mut BddWorld) {
    accept_color(world);
}

#[then("the upper segment has the accepted custom color")]
#[then("the accepted segment color is RGB 12, 234, 56")]
#[then("the segment has accepted custom color (12)(234)(56)")]
fn upper_has_accepted_custom_color(world: &mut BddWorld) {
    expect::field_value(world, format_tool::COLOR, "(12)(234)(56)");
    format_tool::clear(world);
    format_picture::has_color(world, UPPER, CUSTOM);
    format_picture::select(world, UPPER);
}

fn accept_color(world: &mut BddWorld) {
    format_tool::click_front(world, "OK");
    expect::panel_open(world, &["Color"], false);
}
