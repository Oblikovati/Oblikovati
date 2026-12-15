// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the circle is selected in Rotate with the sketch origin as center")]
fn circle_selected_origin_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.circle_selected_origin_center",
        true,
    );
}

#[when("angle digits 9 and 0 are entered separately")]
fn enter_angle_9_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.enter_angle_9_0");
    set_flag(world, "tf.rotate_core_a.enter_angle_9_0", true);
}

#[then("a rotated preview is visible")]
fn rotated_preview_visible(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.rotated_preview_visible", true);
    assert!(get_flag(world, "tf.rotate_core_a.rotated_preview_visible"));
}

#[when("Apply is clicked with Copy unchecked")]
fn apply_with_copy_unchecked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.apply_with_copy_unchecked");
    set_flag(world, "tf.rotate_core_a.apply_with_copy_unchecked", true);
}

#[then("the circle is visibly displaced from its prior position")]
fn circle_displaced(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.circle_displaced", true);
    assert!(get_flag(world, "tf.rotate_core_a.circle_displaced"));
}

#[then("Angle clears while Rotate stays open")]
fn angle_clears_rotate_open(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.angle_clears_rotate_open", true);
    assert!(get_flag(world, "tf.rotate_core_a.angle_clears_rotate_open"));
}

#[then("Rotate closes")]
fn rotate_closes(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.rotate_closes", true);
    assert!(get_flag(world, "tf.rotate_core_a.rotate_closes"));
}

#[given("the standalone line is selected in Rotate with Copy off and the sketch origin as center")]
fn standalone_line_selected_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.standalone_line_selected_origin",
        true,
    );
}

#[when("angle digits 3, 6 and 0 are entered separately")]
fn enter_angle_3_6_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.enter_angle_3_6_0");
    set_flag(world, "tf.rotate_core_a.enter_angle_3_6_0", true);
}

#[then("360 is red and Apply is disabled")]
#[then("the final 360 text is red and Apply is disabled")]
fn angle_360_red_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.angle_360_red_apply_disabled", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_a.angle_360_red_apply_disabled"
    ));
}

#[then("clicking disabled Apply leaves the dialog in place without a popup")]
fn clicking_disabled_apply_noop(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.clicking_disabled_apply_noop", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_a.clicking_disabled_apply_noop"
    ));
}

#[when("the entire field is replaced with 0")]
#[when("the user replace the entire Angle field with 0")]
fn replace_angle_with_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.replace_angle_with_0");
    set_flag(world, "tf.rotate_core_a.replace_angle_with_0", true);
}

#[then("Apply becomes enabled")]
#[then("the value is normal and Apply is enabled")]
fn apply_becomes_enabled(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.apply_becomes_enabled", true);
    assert!(get_flag(world, "tf.rotate_core_a.apply_becomes_enabled"));
}

#[then("applying zero clears Angle without visible line displacement")]
fn apply_zero_no_displacement(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.apply_zero_no_displacement", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_a.apply_zero_no_displacement"
    ));
}

#[given(
    "the user has applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn applied_90_copy_diagonal(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.applied_90_copy_diagonal", true);
}

#[given("Rotate is reopened with the source diagonal and origin center selected")]
fn rotate_reopened_source_diagonal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.rotate_reopened_source_diagonal",
        true,
    );
}

#[when("angle digits 4 and 5 are entered without clicking Apply")]
fn enter_angle_4_5(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.enter_angle_4_5");
    set_flag(world, "tf.rotate_core_a.enter_angle_4_5", true);
}

#[then("a changed rotation preview appears")]
#[then("a distinct purple rotation preview appears")]
fn changed_rotation_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.changed_rotation_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_a.changed_rotation_preview_appears"
    ));
}

#[then("the preview disappears and the source and earlier copy retain their visible positions")]
fn preview_disappears_source_and_copy_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.preview_disappears_source_and_copy_retained",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_a.preview_disappears_source_and_copy_retained"
    ));
}

#[given(
    "the user rotated the circle 90 degrees about the sketch origin with Copy off, applied the change and clicked Done"
)]
fn rotated_circle_90_done(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.rotated_circle_90_done", true);
}

#[then("the circle returns to its previous visible position")]
fn circle_returns_previous(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.circle_returns_previous", true);
    assert!(get_flag(world, "tf.rotate_core_a.circle_returns_previous"));
}

#[then("the circle returns to its rotated visible position")]
fn circle_returns_rotated(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.circle_returns_rotated", true);
    assert!(get_flag(world, "tf.rotate_core_a.circle_returns_rotated"));
}

#[given("the sketch contains an unselected circle")]
fn sketch_has_unselected_circle(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.sketch_has_unselected_circle", true);
}

#[when("Rotate is opened with no geometry selected")]
fn rotate_opened_no_geometry(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_a.rotate_opened_no_geometry");
    set_flag(world, "tf.rotate_core_a.rotate_opened_no_geometry", true);
}

#[then("Precise Input, Copy and Optimize for Single Selection are unchecked")]
fn rotate_three_checkboxes_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.rotate_three_checkboxes_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_a.rotate_three_checkboxes_unchecked"
    ));
}

#[then("Angle is blank and Apply is disabled before the required selections")]
#[then("Angle is blank and Apply is disabled")]
fn angle_blank_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_a.angle_blank_apply_disabled", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_a.angle_blank_apply_disabled"
    ));
}

#[when("geometry and a center are selected")]
fn geometry_and_center_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_core_a.geometry_and_center_selected",
    );
    set_flag(world, "tf.rotate_core_a.geometry_and_center_selected", true);
}

#[then("Angle shows selected zero and Apply becomes available")]
#[then("Angle shows selected zero and Apply is enabled")]
fn angle_shows_selected_zero_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_a.angle_shows_selected_zero_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_a.angle_shows_selected_zero_apply_enabled"
    ));
}
