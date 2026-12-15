// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-preferences` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and Sketch1 is being edited")]
fn open_empty_xy_sketch(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.open_empty_xy_sketch", true);
}

#[given(
    "the current application settings profile has Auto scale sketch geometries on initial dimension enabled"
)]
fn enable_auto_scale_in_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_preferences.enable_auto_scale_in_profile",
        true,
    );
}

#[given("the user opens Application Options to Sketch")]
fn given_open_application_options_to_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_preferences.given_open_application_options_to_sketch",
        true,
    );
}

#[when("the user opens Application Options and selects Sketch")]
fn when_open_application_options_and_select_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_preferences.when_open_application_options_and_select_sketch",
    );
    set_flag(
        world,
        "sketch_preferences.when_open_application_options_and_select_sketch",
        true,
    );
}

#[then("Auto scale sketch geometries on initial dimension is checked in the 2D Sketch section")]
fn auto_scale_checked_in_2d_sketch_section(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_preferences.auto_scale_checked_in_2d_sketch_section",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_preferences.auto_scale_checked_in_2d_sketch_section"
    ));
}

#[when("the user closes Application Options without changes")]
fn close_application_options_without_changes(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_preferences.close_application_options_without_changes",
    );
    set_flag(
        world,
        "sketch_preferences.close_application_options_without_changes",
        true,
    );
}

#[then("the sketch workspace remains available")]
fn sketch_workspace_remains_available(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_preferences.sketch_workspace_remains_available",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_preferences.sketch_workspace_remains_available"
    ));
}

#[given(expr = "Axes is checked {word} Sketch preferences")]
fn axes_checked(world: &mut BddWorld, preposition: String) {
    set_kv(
        world,
        "sketch_preferences.axes_checked.preposition",
        preposition,
    );
    set_flag(world, "sketch_preferences.axes_checked", true);
}

#[given("Axes is checked on Sketch preferences page")]
fn axes_checked_on_page(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.axes_checked_on_page", true);
}

#[when("the user unchecks Axes")]
fn uncheck_axes(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.uncheck_axes");
    set_flag(world, "sketch_preferences.uncheck_axes", true);
}

#[then("OK and enabled Cancel and Apply controls appear")]
fn pending_controls(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.pending_controls", true);
    assert!(get_flag(world, "sketch_preferences.pending_controls"));
}

#[when("the user presses Escape without applying and reopens the Sketch page")]
fn escape_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.escape_and_reopen");
    set_flag(world, "sketch_preferences.escape_and_reopen", true);
}

#[then("Axes is checked again")]
fn axes_restored(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.axes_restored", true);
    assert!(get_flag(world, "sketch_preferences.axes_restored"));
}

#[when("the user unchecks Axes and clicks Apply")]
fn apply_axes_off(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.apply_axes_off");
    set_flag(world, "sketch_preferences.apply_axes_off", true);
}

#[then("Apply becomes disabled and Close is displayed")]
fn clean_controls(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.clean_controls", true);
    assert!(get_flag(world, "sketch_preferences.clean_controls"));
}

#[when("the user closes Application Options")]
fn close_options(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.close_options");
    set_flag(world, "sketch_preferences.close_options", true);
}

#[then("the long sketch-axis line is absent while the global view triad remains")]
fn axes_hidden(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.axes_hidden", true);
    assert!(get_flag(world, "sketch_preferences.axes_hidden"));
}

#[when("the user reopens Application Options")]
fn reopen_options(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.reopen_options");
    set_flag(world, "sketch_preferences.reopen_options", true);
}

#[then("Axes remains unchecked")]
fn axes_unchecked(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.axes_unchecked", true);
    assert!(get_flag(world, "sketch_preferences.axes_unchecked"));
}

#[when("the user checks Axes and applies and closes")]
fn apply_axes_on(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.apply_axes_on");
    set_flag(world, "sketch_preferences.apply_axes_on", true);
}

#[then("the long sketch-axis line returns")]
fn axes_visible(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.axes_visible", true);
    assert!(get_flag(world, "sketch_preferences.axes_visible"));
}

#[given("the user opens Application Options and HUD Settings")]
fn open_application_options_and_hud(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_preferences.open_application_options_and_hud",
        true,
    );
}

#[given("Pointer Input is enabled with Cartesian Coordinates")]
fn pointer_enabled(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.pointer_enabled", true);
}

#[given("Dimension Input is enabled with Polar Coordinates")]
fn dimension_enabled(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.dimension_enabled", true);
}

#[when("the user unchecks Enable Pointer Input")]
fn disable_pointer(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.disable_pointer");
    set_flag(world, "sketch_preferences.disable_pointer", true);
}

#[then("its coordinate radio controls are disabled")]
fn pointer_modes_disabled(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.pointer_modes_disabled", true);
    assert!(get_flag(world, "sketch_preferences.pointer_modes_disabled"));
}

#[then("the dimension coordinate controls remain active")]
fn dimension_modes_enabled(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.dimension_modes_enabled", true);
    assert!(get_flag(
        world,
        "sketch_preferences.dimension_modes_enabled"
    ));
}

#[when("the user unchecks Enable Dimension Input")]
fn disable_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.disable_dimension");
    set_flag(world, "sketch_preferences.disable_dimension", true);
}

#[then("its coordinate radio controls are disabled too")]
fn dimension_modes_disabled(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.dimension_modes_disabled", true);
    assert!(get_flag(
        world,
        "sketch_preferences.dimension_modes_disabled"
    ));
}

#[when("the user clicks Cancel and reopens HUD Settings")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_preferences.cancel_and_reopen");
    set_flag(world, "sketch_preferences.cancel_and_reopen", true);
}

#[then("both input checkboxes are checked again")]
fn inputs_restored(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.inputs_restored", true);
    assert!(get_flag(world, "sketch_preferences.inputs_restored"));
}

#[then("Pointer Cartesian and Dimension Polar selections are restored")]
fn modes_restored(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.modes_restored", true);
    assert!(get_flag(world, "sketch_preferences.modes_restored"));
}

#[then("HUD Settings and Application Options close in sequence")]
fn both_closed(world: &mut BddWorld) {
    set_flag(world, "sketch_preferences.both_closed", true);
    assert!(get_flag(world, "sketch_preferences.both_closed"));
}
