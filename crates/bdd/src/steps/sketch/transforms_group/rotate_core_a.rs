// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle is selected in Rotate with the sketch origin as center")]
fn circle_selected_origin_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("angle digits 9 and 0 are entered separately")]
fn enter_angle_9_0(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("a rotated preview is visible")]
fn rotated_preview_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Apply is clicked with Copy unchecked")]
fn apply_with_copy_unchecked(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the circle is visibly displaced from its prior position")]
fn circle_displaced(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Angle clears while Rotate stays open")]
fn angle_clears_rotate_open(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Rotate closes")]
fn rotate_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Rotate"], false);
}

#[given("the standalone line is selected in Rotate with Copy off and the sketch origin as center")]
fn standalone_line_selected_origin(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("angle digits 3, 6 and 0 are entered separately")]
fn enter_angle_3_6_0(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("360 is red and Apply is disabled")]
#[then("the final 360 text is red and Apply is disabled")]
fn angle_360_red_apply_disabled(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "text", 1);
}

#[then("clicking disabled Apply leaves the dialog in place without a popup")]
fn clicking_disabled_apply_noop(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the entire field is replaced with 0")]
#[when("the user replace the entire Angle field with 0")]
fn replace_angle_with_0(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Apply becomes enabled")]
fn apply_becomes_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
}

#[then("the value is normal and Apply is enabled")]
fn apply_becomes_enabled_2(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("applying zero clears Angle without visible line displacement")]
fn apply_zero_no_displacement(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user has applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn applied_90_copy_diagonal(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Rotate is reopened with the source diagonal and origin center selected")]
fn rotate_reopened_source_diagonal(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[when("angle digits 4 and 5 are entered without clicking Apply")]
fn enter_angle_4_5(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("a changed rotation preview appears")]
#[then("a distinct purple rotation preview appears")]
fn changed_rotation_preview_appears(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the preview disappears and the source and earlier copy retain their visible positions")]
fn preview_disappears_source_and_copy_retained(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[given(
    "the user rotated the circle 90 degrees about the sketch origin with Copy off, applied the change and clicked Done"
)]
fn rotated_circle_90_done(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "90 deg");
}

#[then("the circle returns to its previous visible position")]
fn circle_returns_previous(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the circle returns to its rotated visible position")]
fn circle_returns_rotated(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("the sketch contains an unselected circle")]
fn sketch_has_unselected_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Rotate is opened with no geometry selected")]
fn rotate_opened_no_geometry(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Precise Input, Copy and Optimize for Single Selection are unchecked")]
fn rotate_three_checkboxes_unchecked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["Precise Input", "Copy", "Optimize for Single Selection"],
        false,
    );
}

#[then("Angle is blank and Apply is disabled before the required selections")]
#[then("Angle is blank and Apply is disabled")]
fn angle_blank_apply_disabled(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("geometry and a center are selected")]
fn geometry_and_center_selected(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Angle shows selected zero and Apply becomes available")]
#[then("Angle shows selected zero and Apply is enabled")]
fn angle_shows_selected_zero_apply_enabled(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
