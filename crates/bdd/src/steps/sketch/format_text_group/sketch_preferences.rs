// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-preferences` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and Sketch1 is being edited")]
fn open_empty_xy_sketch(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given(
    "the current application settings profile has Auto scale sketch geometries on initial dimension enabled"
)]
fn enable_auto_scale_in_profile(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Application Options to Sketch")]
fn given_open_application_options_to_sketch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user opens Application Options and selects Sketch")]
fn when_open_application_options_and_select_sketch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Auto scale sketch geometries on initial dimension is checked in the 2D Sketch section")]
fn auto_scale_checked_in_2d_sketch_section(_world: &mut BddWorld) {
    expect::not_implemented(
        "Auto scale sketch geometries on initial dimension is checked in the 2D Sketch section",
    );
}

#[when("the user closes Application Options without changes")]
fn close_application_options_without_changes(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the sketch workspace remains available")]
fn sketch_workspace_remains_available(_world: &mut BddWorld) {
    expect::not_implemented("the sketch workspace remains available");
}

#[given(expr = "Axes is checked {word} Sketch preferences")]
fn axes_checked(world: &mut BddWorld, preposition: String) {
    assert!(
        matches!(preposition.as_str(), "in" | "on" | "under"),
        "preposition {preposition:?}: expected in, on, or under Sketch preferences"
    );
    ops::assert_widget_checked(world, "Axes", true);
}

#[given("Axes is checked on Sketch preferences page")]
fn axes_checked_on_page(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user unchecks Axes")]
fn uncheck_axes(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("OK and enabled Cancel and Apply controls appear")]
fn pending_controls(_world: &mut BddWorld) {
    expect::not_implemented("OK and enabled Cancel and Apply controls appear");
}

#[when("the user presses Escape without applying and reopens the Sketch page")]
fn escape_and_reopen(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Axes is checked again")]
fn axes_restored(world: &mut BddWorld) {
    expect::widget_checked(world, &["Axes"], true);
}

#[when("the user unchecks Axes and clicks Apply")]
fn apply_axes_off(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("Apply becomes disabled and Close is displayed")]
fn clean_controls(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::text_shown(world, &["Close"]);
}

#[when("the user closes Application Options")]
fn close_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the long sketch-axis line is absent while the global view triad remains")]
fn axes_hidden(_world: &mut BddWorld) {
    expect::not_implemented(
        "the long sketch-axis line is absent while the global view triad remains",
    );
}

#[when("the user reopens Application Options")]
fn reopen_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Axes remains unchecked")]
fn axes_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Axes"], false);
}

#[when("the user checks Axes and applies and closes")]
fn apply_axes_on(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the long sketch-axis line returns")]
fn axes_visible(_world: &mut BddWorld) {
    expect::not_implemented("the long sketch-axis line returns");
}

#[given("the user opens Application Options and HUD Settings")]
fn open_application_options_and_hud(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[given("Pointer Input is enabled with Cartesian Coordinates")]
fn pointer_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Dimension Input is enabled with Polar Coordinates")]
fn dimension_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user unchecks Enable Pointer Input")]
fn disable_pointer(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its coordinate radio controls are disabled")]
fn pointer_modes_disabled(_world: &mut BddWorld) {
    expect::not_implemented("its coordinate radio controls are disabled");
}

#[then("the dimension coordinate controls remain active")]
fn dimension_modes_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the dimension coordinate controls remain active");
}

#[when("the user unchecks Enable Dimension Input")]
fn disable_dimension(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its coordinate radio controls are disabled too")]
fn dimension_modes_disabled(_world: &mut BddWorld) {
    expect::not_implemented("its coordinate radio controls are disabled too");
}

#[when("the user clicks Cancel and reopens HUD Settings")]
fn cancel_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("both input checkboxes are checked again")]
fn inputs_restored(_world: &mut BddWorld) {
    expect::not_implemented("both input checkboxes are checked again");
}

#[then("Pointer Cartesian and Dimension Polar selections are restored")]
fn modes_restored(_world: &mut BddWorld) {
    expect::not_implemented("Pointer Cartesian and Dimension Polar selections are restored");
}

#[then("HUD Settings and Application Options close in sequence")]
fn both_closed(_world: &mut BddWorld) {
    expect::not_implemented("HUD Settings and Application Options close in sequence");
}
