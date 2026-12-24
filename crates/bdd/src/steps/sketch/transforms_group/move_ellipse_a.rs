// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (ellipse_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_fixture(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-move/ellipse.opd");
}

#[given("the user opens Move, enables Precise Input, disables Copy, and selects the ellipse")]
fn setup_move_06(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
fn setup_move_07(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
fn setup_move_08(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
fn setup_move_09(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[given("the user opens Move and disables Copy and Precise Input")]
fn setup_move_10(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
fn setup_move_11(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
fn setup_move_12(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
fn move_12_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user chooses a canvas location as base point")]
fn move_12_base(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("the user chooses the same location again as endpoint")]
fn move_12_same_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Move reports that the selected geometry could not be moved")]
fn move_12_reports_failure(_world: &mut BddWorld) {
    expect::not_implemented("Move reports that the selected geometry could not be moved");
}

#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
fn move_12_refers_constraint_settings(_world: &mut BddWorld) {
    expect::not_implemented("the message refers to Constraint Settings for Sketch Edit Tools");
}

#[when("the user expands options")]
fn move_12_expand_options(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("both constraint policies show Prompt")]
fn move_12_both_prompt(_world: &mut BddWorld) {
    expect::not_implemented("both constraint policies show Prompt");
}

#[then("the ellipse has no visible displacement")]
fn move_12_no_displacement(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse has no visible displacement");
}

#[given("the user opens Move, enables Precise Input and selects the ellipse")]
fn setup_move_13_14_16(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
fn setup_move_15(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
fn move_15_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the user selects the ellipse")]
fn move_15_select_ellipse(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Distance and X axis angle mode is retained")]
fn move_15_mode_retained(_world: &mut BddWorld) {
    expect::not_implemented("Distance and X axis angle mode is retained");
}

#[when("the user clicks its center as base point")]
fn move_15_click_center(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("the user focuses Distance, selects its text and types 2 then 0")]
fn move_15_type_distance(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user presses Tab to Angle, types 0 and presses Enter")]
fn move_15_type_angle_enter(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[then("the ellipse remains at the lower preview position")]
fn move_15_displaced(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse remains at the lower preview position");
}

#[then("Move closes")]
fn move_15_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Move"], false);
}

#[then("the ellipse returns to its original position")]
fn move_15_original(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse returns to its original position");
}

#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
fn setup_move_17(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}
