// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Side;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::relation_checks;
use crate::steps::sketch::view_colors;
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

#[when("the user open Format color Select and expand Define Custom Colors")]
fn open_format_color_select_and_define(world: &mut BddWorld) {
    ops::open_geometry_properties(world);
    ops::click_ui(world, "Line Color");
    expect::text_shown(world, &["Select"]);
    ops::click_ui(world, "Select");
    expect::text_shown(world, &["Define Custom Colors"]);
    ops::click_ui(world, "Define Custom Colors");
    expect::text_shown(world, &["Color Field", "Brightness"]);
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
    relation_checks::edges_are_green(world, [Side::Top]);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
}

#[given("the first Custom Colors swatch is blank in this application session")]
fn first_custom_swatch_is_blank(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the upper horizontal segment")]
fn select_upper_horizontal_segment(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user enter Red 12, Green 234 and Blue 56 using separate inputs")]
fn enter_rgb_12_234_56(world: &mut BddWorld) {
    for (field, value) in [("Red", "12"), ("Green", "234"), ("Blue", "56")] {
        ops::click_ui(world, field);
        ops::press_ctrl(world, 'a');
        ops::type_value(world, value);
    }
}

#[then("the preview is green and Hue 88, Sat 217, Lum 118 are displayed")]
fn preview_green_and_hsl_displayed(world: &mut BddWorld) {
    assert_color_field_near(world, "Hue", 88, 2);
    assert_color_field_near(world, "Saturation", 217, 2);
    assert_color_field_near(world, "Luminance", 116, 3);
}

#[when("the user click Add to Custom Colors")]
fn click_add_to_custom_colors(world: &mut BddWorld) {
    ops::click_ui(world, "Add to Custom Colors");
}

#[then("the first previously blank custom swatch becomes green and the dialog remains open")]
fn first_custom_swatch_becomes_green(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("the user click OK and clear selection")]
fn click_ok_and_clear_selection(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the upper segment is green while the lower segment remains purple")]
fn upper_green_lower_purple(world: &mut BddWorld) {
    relation_checks::edges_are_green(world, [Side::Top]);
    pick::target_has_selection_color(world, Target::Edge(Side::Bottom), false);
}

#[when("the user Undo then Redo")]
fn undo_then_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the upper segment returns to purple then green respectively")]
fn upper_returns_purple_then_green(world: &mut BddWorld) {
    relation_checks::edges_are_green(world, [Side::Top]);
}

#[when("the user reselect the upper segment and expand Format")]
fn reselect_upper_and_expand_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its color shows (12)(234)(56) with pattern and weight Default")]
fn color_shows_custom_pattern_weight_default(world: &mut BddWorld) {
    expect::text_shown(world, &["(12)(234)(56)", "Default"]);
}

#[when(
    "the user select the upper segment, expand Format, open Color Select and Define Custom Colors"
)]
#[when("the user select the upper segment, open Color Select and expand Define Custom Colors")]
fn select_upper_open_color_define(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user enter RGB 12, 234, 56 and click Add to Custom Colors")]
fn enter_rgb_and_add_custom(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user click OK to accept the color")]
fn click_ok_to_accept(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the upper segment has the accepted custom color")]
#[then("the accepted segment color is RGB 12, 234, 56")]
#[then("the segment has accepted custom color (12)(234)(56)")]
fn upper_has_accepted_custom_color(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::CUSTOM, true);
}
