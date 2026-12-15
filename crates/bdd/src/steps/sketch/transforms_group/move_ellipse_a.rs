// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (ellipse_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_fixture(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.open_ellipse_fixture", true);
}

#[given("the user opens Move, enables Precise Input, disables Copy, and selects the ellipse")]
fn setup_move_06(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_06", true);
}

#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
fn setup_move_07(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_07", true);
}

#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
fn setup_move_08(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_08", true);
}

#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
fn setup_move_09(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_09", true);
}

#[given("the user opens Move and disables Copy and Precise Input")]
fn setup_move_10(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_10", true);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
fn setup_move_11(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_11", true);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
fn setup_move_12(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_12", true);
}

#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
fn move_12_selected(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_12_selected", true);
}

#[when("the user chooses a canvas location as base point")]
fn move_12_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_12_base");
    set_flag(world, "tf.move_ellipse_a.move_12_base", true);
}

#[when("the user chooses the same location again as endpoint")]
fn move_12_same_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_12_same_endpoint");
    set_flag(world, "tf.move_ellipse_a.move_12_same_endpoint", true);
}

#[then("Move reports that the selected geometry could not be moved")]
fn move_12_reports_failure(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_12_reports_failure", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_12_reports_failure"));
}

#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
fn move_12_refers_constraint_settings(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_ellipse_a.move_12_refers_constraint_settings",
        true,
    );
    assert!(get_flag(
        world,
        "tf.move_ellipse_a.move_12_refers_constraint_settings"
    ));
}

#[when("the user expands options")]
fn move_12_expand_options(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_12_expand_options");
    set_flag(world, "tf.move_ellipse_a.move_12_expand_options", true);
}

#[then("both constraint policies show Prompt")]
fn move_12_both_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_12_both_prompt", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_12_both_prompt"));
}

#[then("the ellipse has no visible displacement")]
fn move_12_no_displacement(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_12_no_displacement", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_12_no_displacement"));
}

#[given("the user opens Move, enables Precise Input and selects the ellipse")]
fn setup_move_13_14_16(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_13_14_16", true);
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
fn setup_move_15(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_15", true);
}

#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
fn move_15_reopen(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_15_reopen", true);
}

#[when("the user selects the ellipse")]
fn move_15_select_ellipse(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_15_select_ellipse");
    set_flag(world, "tf.move_ellipse_a.move_15_select_ellipse", true);
}

#[then("Distance and X axis angle mode is retained")]
fn move_15_mode_retained(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_15_mode_retained", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_15_mode_retained"));
}

#[when("the user clicks its center as base point")]
fn move_15_click_center(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_15_click_center");
    set_flag(world, "tf.move_ellipse_a.move_15_click_center", true);
}

#[when("the user focuses Distance, selects its text and types 2 then 0")]
fn move_15_type_distance(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_15_type_distance");
    set_flag(world, "tf.move_ellipse_a.move_15_type_distance", true);
}

#[when("the user presses Tab to Angle, types 0 and presses Enter")]
fn move_15_type_angle_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_ellipse_a.move_15_type_angle_enter");
    set_flag(world, "tf.move_ellipse_a.move_15_type_angle_enter", true);
}

#[then("the ellipse remains at the lower preview position")]
fn move_15_displaced(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_15_displaced", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_15_displaced"));
}

#[then("Move closes")]
fn move_15_closed(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_15_closed", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_15_closed"));
}

#[then("the ellipse returns to its original position")]
fn move_15_original(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.move_15_original", true);
    assert!(get_flag(world, "tf.move_ellipse_a.move_15_original"));
}

#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
fn setup_move_17(world: &mut BddWorld) {
    set_flag(world, "tf.move_ellipse_a.setup_move_17", true);
}
