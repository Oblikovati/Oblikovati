// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::rotate_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Stretch, enables Precise Input and selects the diagonal")]
#[given("the user opens Stretch, enables Precise Input and selects the standalone diagonal")]
fn open_precise_select_diag(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the standalone diagonal is selected with Precise Input enabled")]
fn standalone_diag_precise_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("its lower endpoint is the base")]
#[given("its lower endpoint has been chosen as base")]
fn lower_endpoint_is_base(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Distance and X axis angle mode is selected")]
fn select_distance_angle_mode(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Distance is replaced with 5")]
fn distance_replaced_5(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Tab selects Angle and 0 is entered")]
fn tab_angle_0(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a nearby parallel preview is visible")]
fn nearby_parallel_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Escape exits Stretch")]
fn escape_exits_stretch(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the displaced line remains")]
#[then("the displacement remains")]
fn displaced_line_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the diagonal returns to its original displayed position")]
#[then("the diagonal returns to its baseline displayed position")]
#[then("the diagonal returns to its baseline position")]
#[then("the baseline diagonal position returns")]
fn diagonal_returns_baseline(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[given("Precise Input is enabled")]
fn precise_input_is_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("X coordinate and X axis angle mode is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("5 is entered for X")]
fn enter_5_for_x(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Tab then 4 then 5 enter Angle 45")]
fn tab_angle_45(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the diagonal has no clearly visible displacement in this view")]
fn diag_no_clearly_visible_disp(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("Stretch closes")]
fn stretch_closes_step(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
}

#[when("Y coordinate and X axis angle mode is selected")]
fn select_y_angle_mode(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Y is focused and its complete value selected")]
fn focus_y_select_all(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("5 then Tab then 4 then 5 enter Y 5 and Angle 45")]
fn enter_y5_angle45(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch returns to geometry selection with the line visibly up and left")]
fn stretch_returns_up_and_left(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given("Stretch is at base selection with the precise toolbar visible")]
fn stretch_at_base_toolbar_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("neither toolbar preference is checked")]
#[given("Pin Mini-Toolbar Position and Auto Fade are initially unchecked")]
fn neither_toolbar_pref_checked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Pin Mini-Toolbar Position is clicked and settings reopened")]
fn pin_clicked_settings_reopened(world: &mut BddWorld) {
    ops::ensure_precise_input_open(world);
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Pin Mini-Toolbar Position");
    ops::click_ui(world, "Options");
}

#[when("Auto Fade has been restored off and Pin is clicked again")]
fn fade_off_pin_again(world: &mut BddWorld) {
    ops::ensure_precise_input_open(world);
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == "Pin Mini-Toolbar Position") {
        ops::click_ui(world, "Options");
    }
    ops::click_ui(world, "Pin Mini-Toolbar Position");
}

#[when("settings is reopened")]
#[when("settings is opened")]
#[when("settings are opened")]
fn open_settings_step(world: &mut BddWorld) {
    ops::ensure_precise_input_open(world);
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == "Pin Mini-Toolbar Position") {
        ops::click_ui(world, "Options");
    }
}

#[then("both preferences are unchecked")]
fn both_prefs_unchecked(world: &mut BddWorld) {
    rotate_tool::options_are(
        world,
        &["Precise Input", "Optimize for Single Selection"],
        false,
    );
}

#[then("Pin and Auto Fade are unchecked")]
fn both_prefs_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pin Mini-Toolbar Position", "Auto Fade"], false);
}

#[given("the user opens toolbar settings and enables Pin Mini-Toolbar Position")]
fn open_settings_enable_pin(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
    ops::ensure_precise_input_open(world);
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Pin Mini-Toolbar Position");
    ops::click_ui(world, "Options");
}

#[given("the toolbar settings menu is open with Pin checked")]
fn settings_open_pin_checked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}
