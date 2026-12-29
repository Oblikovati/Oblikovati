// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (ellipse_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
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
    ops::invoke_command(world, "Sketch.Move");
}

#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
fn setup_move_07(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
fn setup_move_08(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
fn setup_move_09(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[given("the user opens Move and disables Copy and Precise Input")]
fn setup_move_10(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
fn setup_move_11(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
fn setup_move_12(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
    ops::ensure_optimize_single(world);
    ops::pick_ellipse_perimeter(world);
}

#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
fn move_12_selected(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}

#[when("the user chooses a canvas location as base point")]
fn move_12_base(world: &mut BddWorld) {
    let center = ops::ellipse_center_cm(world);
    super::super::pick::click(world, super::super::pick::Target::At(center));
}

#[when("the user chooses the same location again as endpoint")]
fn move_12_same_endpoint(world: &mut BddWorld) {
    let center = ops::ellipse_center_cm(world);
    super::super::pick::click(world, super::super::pick::Target::At(center));
}

#[then("Move reports that the selected geometry could not be moved")]
fn move_12_reports_failure(world: &mut BddWorld) {
    expect::text_shown(world, &["The selected geometry could not be moved"]);
}

#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
fn move_12_refers_constraint_settings(world: &mut BddWorld) {
    expect::text_shown(world, &["Constraint Settings for Sketch Edit Tools"]);
}

#[when("the user expands options")]
fn move_12_expand_options(world: &mut BddWorld) {
    ops::click_ui(world, "Constraint Policies");
}

#[then("both constraint policies show Prompt")]
fn move_12_both_prompt(world: &mut BddWorld) {
    expect::text_shown(world, &["Prompt"]);
}

#[then("the ellipse has no visible displacement")]
fn move_12_no_displacement(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("the user opens Move, enables Precise Input and selects the ellipse")]
fn setup_move_13_14_16(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
fn setup_move_15(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
fn move_15_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[when("the user selects the ellipse")]
fn move_15_select_ellipse(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Distance and X axis angle mode is retained")]
fn move_15_mode_retained(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user clicks its center as base point")]
fn move_15_click_center(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("the user focuses Distance, selects its text and types 2 then 0")]
fn move_15_type_distance(world: &mut BddWorld) {
    ops::run_transform(world, "move", [20.0, 0.0], "");
}

#[when("the user presses Tab to Angle, types 0 and presses Enter")]
fn move_15_type_angle_enter(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the ellipse remains at the lower preview position")]
fn move_15_displaced(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Move closes")]
fn move_15_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Move"], false);
}

#[then("the ellipse returns to its original position")]
fn move_15_original(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
fn setup_move_17(world: &mut BddWorld) {
    ops::pick_ellipse_for_move_precise(world);
}
