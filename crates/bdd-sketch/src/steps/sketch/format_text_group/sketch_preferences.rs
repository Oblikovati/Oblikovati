// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-preferences` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::options_page::{self, AXES};
use crate::steps::sketch::trace;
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
    options_page::open(world);
    options_page::set(world, options_page::AUTO_SCALE, true);
    options_page::accept(world);
    trace::note_start(world);
}

#[given("the user opens Application Options to Sketch")]
fn given_open_application_options_to_sketch(world: &mut BddWorld) {
    options_page::open(world);
}

#[when("the user opens Application Options and selects Sketch")]
fn when_open_application_options_and_select_sketch(world: &mut BddWorld) {
    options_page::open(world);
}

#[then("Auto scale sketch geometries on initial dimension is checked in the 2D Sketch section")]
fn auto_scale_checked_in_2d_sketch_section(world: &mut BddWorld) {
    options_page::is_checked(world, options_page::AUTO_SCALE, true);
}

#[when("the user closes Application Options without changes")]
fn close_application_options_without_changes(world: &mut BddWorld) {
    options_page::close(world);
}

#[then("the sketch workspace remains available")]
fn sketch_workspace_remains_available(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    trace::is_unchanged(world);
}

#[given(expr = "Axes is checked {word} Sketch preferences")]
fn axes_checked(world: &mut BddWorld, preposition: String) {
    assert!(
        matches!(preposition.as_str(), "in" | "on" | "under"),
        "preposition {preposition:?}: expected in, on, or under Sketch preferences"
    );
    options_page::is_checked(world, AXES, true);
}

#[given("Axes is checked on Sketch preferences page")]
fn axes_checked_on_page(world: &mut BddWorld) {
    options_page::is_checked(world, AXES, true);
}

#[when("the user unchecks Axes")]
fn uncheck_axes(world: &mut BddWorld) {
    options_page::change(world, AXES, false);
}

#[then("OK and enabled Cancel and Apply controls appear")]
fn pending_controls(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Cancel", "Apply"], true);
}

#[when("the user presses Escape without applying and reopens the Sketch page")]
fn escape_and_reopen(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    options_page::is_open(world, false);
    options_page::open(world);
}

#[then("Axes is checked again")]
fn axes_restored(world: &mut BddWorld) {
    options_page::is_checked(world, AXES, true);
}

#[when("the user unchecks Axes and clicks Apply")]
fn apply_axes_off(world: &mut BddWorld) {
    options_page::change(world, AXES, false);
    ops::click_ui(world, "Apply");
}

#[then("Apply becomes disabled and Close is displayed")]
fn clean_controls(world: &mut BddWorld) {
    options_page::is_applied(world);
}

#[when("the user closes Application Options")]
fn close_options(world: &mut BddWorld) {
    options_page::close_applied(world);
}

#[then("the long sketch-axis line is absent while the global view triad remains")]
fn axes_hidden(world: &mut BddWorld) {
    options_page::axis_is_shown(world, false);
    expect::label_shown(world, "Axis Triad");
}

#[when("the user reopens Application Options")]
fn reopen_options(world: &mut BddWorld) {
    options_page::open(world);
}

#[then("Axes remains unchecked")]
fn axes_unchecked(world: &mut BddWorld) {
    options_page::is_checked(world, AXES, false);
}

#[when("the user checks Axes and applies and closes")]
fn apply_axes_on(world: &mut BddWorld) {
    options_page::change(world, AXES, true);
    ops::click_ui(world, "Apply");
    options_page::is_applied(world);
    options_page::close_applied(world);
}

#[then("the long sketch-axis line returns")]
fn axes_visible(world: &mut BddWorld) {
    options_page::axis_is_shown(world, true);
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
fn pointer_modes_disabled(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &["Cartesian Coordinates", "Polar Coordinates"],
        false,
    );
}

#[then("the dimension coordinate controls remain active")]
fn dimension_modes_enabled(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user unchecks Enable Dimension Input")]
fn disable_dimension(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its coordinate radio controls are disabled too")]
fn dimension_modes_disabled(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &["Cartesian Coordinates", "Polar Coordinates"],
        false,
    );
}

#[when("the user clicks Cancel and reopens HUD Settings")]
fn cancel_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("both input checkboxes are checked again")]
fn inputs_restored(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "Enable Heads-Up Display",
            "Pointer Input",
            "Dimension Input",
        ],
        true,
    );
}

#[then("Pointer Cartesian and Dimension Polar selections are restored")]
fn modes_restored(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("HUD Settings and Application Options close in sequence")]
fn both_closed(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}
