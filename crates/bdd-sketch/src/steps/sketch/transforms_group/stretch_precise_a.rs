// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part a) (#4306).

use super::{
    ops, rotate_state, rotate_tool, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
    stretch_window,
};
use crate::steps::{expect, sketch::trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Stretch, enables Precise Input and selects the diagonal")]
#[given("the user opens Stretch, enables Precise Input and selects the standalone diagonal")]
fn open_precise_select_diag(world: &mut BddWorld) {
    stretch_tool::open_with_diagonal(world);
}

#[given("the standalone diagonal is selected with Precise Input enabled")]
fn standalone_diag_precise_enabled(world: &mut BddWorld) {
    expect::selected(world, 1);
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
}

#[given("its lower endpoint is the base")]
#[given("its lower endpoint has been chosen as base")]
fn lower_endpoint_is_base(world: &mut BddWorld) {
    stretch_tool::pick_end_of_diagonal(world, false);
    stretch_tool::is_at_end_point(world);
}

#[when("Distance and X axis angle mode is selected")]
fn select_distance_angle_mode(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::DISTANCE_ANGLE);
}

#[when("Distance is replaced with 5")]
fn distance_replaced_5(world: &mut BddWorld) {
    shift_precise::replace(world, "Distance", "5");
}

#[when("Tab selects Angle and 0 is entered")]
fn tab_angle_0(world: &mut BddWorld) {
    stretch_tool::tab_to(world, shift_precise::ANGLE, "0");
    shift_tool::typed(world, [0.5, 0.0]);
}

#[then("a nearby parallel preview is visible")]
fn nearby_parallel_preview(world: &mut BddWorld) {
    stretch_tool::preview_is_drawn(world);
}

#[when("Escape exits Stretch")]
fn escape_exits_stretch(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the displaced line remains")]
fn displaced_line_remains(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    stretch_tool::is_closed(world);
}

#[then("the displacement remains")]
fn displacement_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    stretch_tool::is_closed(world);
}

#[then("the diagonal returns to its original displayed position")]
#[then("the diagonal returns to its baseline displayed position")]
#[then("the diagonal returns to its baseline position")]
#[then("the baseline diagonal position returns")]
fn diagonal_returns_baseline(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given("Precise Input is enabled")]
fn precise_input_is_enabled(world: &mut BddWorld) {
    rotate_tool::options_are(world, &[rotate_tool::PRECISE], true);
}

#[when("X coordinate and X axis angle mode is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::X_ANGLE);
}

#[when("5 is entered for X")]
fn enter_5_for_x(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "5");
}

#[when("Tab then 4 then 5 enter Angle 45")]
fn tab_angle_45(world: &mut BddWorld) {
    stretch_tool::tab_to(world, shift_precise::ANGLE, "45");
    shift_tool::typed(world, [0.5, 0.5]);
}

#[then("the diagonal has no clearly visible displacement in this view")]
fn diag_no_clearly_visible_disp(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("Stretch closes")]
fn stretch_closes_step(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
}

#[when("Y coordinate and X axis angle mode is selected")]
fn select_y_angle_mode(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::Y_ANGLE);
}

#[when("Y is focused and its complete value selected")]
fn focus_y_select_all(world: &mut BddWorld) {
    ops::click_ui(world, "Y");
    ops::press_ctrl(world, 'a');
}

#[when("5 then Tab then 4 then 5 enter Y 5 and Angle 45")]
fn enter_y5_angle45(world: &mut BddWorld) {
    shift_precise::press_keys(world, "5");
    expect::field_value(world, "Y", "5");
    stretch_tool::tab_to(world, shift_precise::ANGLE, "45");
    shift_tool::typed(world, [0.5, 0.5]);
}

#[then("Stretch returns to geometry selection with the line visibly up and left")]
fn stretch_returns_up_and_left(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::is_displaced(world);
}

#[given("Stretch is at base selection with the precise toolbar visible")]
fn stretch_at_base_toolbar_visible(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, STRETCH);
    expect::panel_open(world, &["Precise Input"], true);
}

#[given("neither toolbar preference is checked")]
#[given("Pin Mini-Toolbar Position and Auto Fade are initially unchecked")]
fn neither_toolbar_pref_checked(world: &mut BddWorld) {
    stretch_window::settings_are_off(world);
    shift_precise::close_settings(world);
}

#[when("Pin Mini-Toolbar Position is clicked and settings reopened")]
fn pin_clicked_settings_reopened(world: &mut BddWorld) {
    shift_precise::open_settings(world);
    shift_precise::click_row(world, shift_precise::PIN);
    shift_precise::open_settings(world);
}

#[when("Auto Fade has been restored off and Pin is clicked again")]
fn fade_off_pin_again(world: &mut BddWorld) {
    expect::widget_checked(world, &[shift_precise::FADE], false);
    shift_precise::click_row(world, shift_precise::PIN);
}

#[when("settings is reopened")]
#[when("settings is opened")]
#[when("settings are opened")]
fn open_settings_step(world: &mut BddWorld) {
    shift_precise::open_settings(world);
}

#[then("both preferences are unchecked")]
fn both_prefs_unchecked(world: &mut BddWorld) {
    stretch_window::settings_are_off(world);
}

#[then("Pin and Auto Fade are unchecked")]
fn both_prefs_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pin Mini-Toolbar Position", "Auto Fade"], false);
}

#[given("the user opens toolbar settings and enables Pin Mini-Toolbar Position")]
fn open_settings_enable_pin(world: &mut BddWorld) {
    shift_precise::choose_mode(world, shift_precise::Y_ANGLE);
    shift_precise::set_row(world, shift_precise::PIN, true);
}

#[given("the toolbar settings menu is open with Pin checked")]
fn settings_open_pin_checked(world: &mut BddWorld) {
    shift_precise::row_is(world, shift_precise::PIN, true);
}
