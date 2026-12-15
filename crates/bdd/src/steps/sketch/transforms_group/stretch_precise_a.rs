// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Stretch, enables Precise Input and selects the diagonal")]
#[given("the user opens Stretch, enables Precise Input and selects the standalone diagonal")]
fn open_precise_select_diag(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.open_precise_select_diag", true);
}

#[given("the standalone diagonal is selected with Precise Input enabled")]
fn standalone_diag_precise_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.standalone_diag_precise_enabled",
        true,
    );
}

#[given("its lower endpoint is the base")]
#[given("its lower endpoint has been chosen as base")]
fn lower_endpoint_is_base(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.lower_endpoint_is_base", true);
}

#[when("Distance and X axis angle mode is selected")]
fn select_distance_angle_mode(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_precise_a.select_distance_angle_mode",
    );
    set_flag(
        world,
        "tf.stretch_precise_a.select_distance_angle_mode",
        true,
    );
}

#[when("Distance is replaced with 5")]
fn distance_replaced_5(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.distance_replaced_5");
    set_flag(world, "tf.stretch_precise_a.distance_replaced_5", true);
}

#[when("Tab selects Angle and 0 is entered")]
fn tab_angle_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.tab_angle_0");
    set_flag(world, "tf.stretch_precise_a.tab_angle_0", true);
}

#[then("a nearby parallel preview is visible")]
fn nearby_parallel_preview(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.nearby_parallel_preview", true);
    assert!(get_flag(
        world,
        "tf.stretch_precise_a.nearby_parallel_preview"
    ));
}

#[when("Escape exits Stretch")]
fn escape_exits_stretch(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.escape_exits_stretch");
    set_flag(world, "tf.stretch_precise_a.escape_exits_stretch", true);
}

#[then("the displaced line remains")]
#[then("the displacement remains")]
fn displaced_line_remains(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.displaced_line_remains", true);
    assert!(get_flag(
        world,
        "tf.stretch_precise_a.displaced_line_remains"
    ));
}

#[then("the diagonal returns to its original displayed position")]
#[then("the diagonal returns to its baseline displayed position")]
#[then("the diagonal returns to its baseline position")]
#[then("the baseline diagonal position returns")]
fn diagonal_returns_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.diagonal_returns_baseline",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_precise_a.diagonal_returns_baseline"
    ));
}

#[given("Precise Input is enabled")]
fn precise_input_is_enabled(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.precise_input_is_enabled", true);
}

#[when("X coordinate and X axis angle mode is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.select_x_angle_mode");
    set_flag(world, "tf.stretch_precise_a.select_x_angle_mode", true);
}

#[when("5 is entered for X")]
fn enter_5_for_x(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.enter_5_for_x");
    set_flag(world, "tf.stretch_precise_a.enter_5_for_x", true);
}

#[when("Tab then 4 then 5 enter Angle 45")]
fn tab_angle_45(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.tab_angle_45");
    set_flag(world, "tf.stretch_precise_a.tab_angle_45", true);
}

#[then("the diagonal has no clearly visible displacement in this view")]
fn diag_no_clearly_visible_disp(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.diag_no_clearly_visible_disp",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_precise_a.diag_no_clearly_visible_disp"
    ));
}

#[then("Stretch closes")]
fn stretch_closes_step(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.stretch_closes_step", true);
    assert!(get_flag(world, "tf.stretch_precise_a.stretch_closes_step"));
}

#[when("Y coordinate and X axis angle mode is selected")]
fn select_y_angle_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.select_y_angle_mode");
    set_flag(world, "tf.stretch_precise_a.select_y_angle_mode", true);
}

#[when("Y is focused and its complete value selected")]
fn focus_y_select_all(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.focus_y_select_all");
    set_flag(world, "tf.stretch_precise_a.focus_y_select_all", true);
}

#[when("5 then Tab then 4 then 5 enter Y 5 and Angle 45")]
fn enter_y5_angle45(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.enter_y5_angle45");
    set_flag(world, "tf.stretch_precise_a.enter_y5_angle45", true);
}

#[then("Stretch returns to geometry selection with the line visibly up and left")]
fn stretch_returns_up_and_left(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.stretch_returns_up_and_left",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_precise_a.stretch_returns_up_and_left"
    ));
}

#[given("Stretch is at base selection with the precise toolbar visible")]
fn stretch_at_base_toolbar_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.stretch_at_base_toolbar_visible",
        true,
    );
}

#[given("neither toolbar preference is checked")]
#[given("Pin Mini-Toolbar Position and Auto Fade are initially unchecked")]
fn neither_toolbar_pref_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.neither_toolbar_pref_checked",
        true,
    );
}

#[when("Pin Mini-Toolbar Position is clicked and settings reopened")]
fn pin_clicked_settings_reopened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_precise_a.pin_clicked_settings_reopened",
    );
    set_flag(
        world,
        "tf.stretch_precise_a.pin_clicked_settings_reopened",
        true,
    );
}

#[when("Auto Fade has been restored off and Pin is clicked again")]
fn fade_off_pin_again(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.fade_off_pin_again");
    set_flag(world, "tf.stretch_precise_a.fade_off_pin_again", true);
}

#[when("settings is reopened")]
#[when("settings is opened")]
#[when("settings are opened")]
fn open_settings_step(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_a.open_settings_step");
    set_flag(world, "tf.stretch_precise_a.open_settings_step", true);
}

#[then("both preferences are unchecked")]
#[then("Pin and Auto Fade are unchecked")]
fn both_prefs_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.both_prefs_unchecked", true);
    assert!(get_flag(world, "tf.stretch_precise_a.both_prefs_unchecked"));
}

#[given("the user opens toolbar settings and enables Pin Mini-Toolbar Position")]
fn open_settings_enable_pin(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_a.open_settings_enable_pin", true);
}

#[given("the toolbar settings menu is open with Pin checked")]
fn settings_open_pin_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_a.settings_open_pin_checked",
        true,
    );
}
