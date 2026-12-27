// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the triad origin is reset to the sketch origin, away from both diagonal endpoints")]
fn triad_reset_to_origin(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the diagonal's lower endpoint is clicked")]
fn diag_lower_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the triad origin is dragged to that endpoint")]
fn triad_origin_dragged_to_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the settled view still shows the triad at its earlier location")]
fn triad_still_at_earlier_loc(_world: &mut BddWorld) {
    expect::not_implemented("the settled view still shows the triad at its earlier location");
}

#[then("Stretch and its toolbar close without a visible geometry displacement")]
#[then("the command closes without visible geometry displacement")]
fn closes_without_displacement(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the diagonal is selected and its lower-left endpoint is set as base")]
fn diag_selected_lower_left_base(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the triad origin is clicked")]
fn triad_origin_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the opposite endpoint is clicked")]
fn opposite_endpoint_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the triad appears at the opposite endpoint")]
fn triad_at_opposite_endpoint(_world: &mut BddWorld) {
    expect::not_implemented("the triad appears at the opposite endpoint");
}

#[then("Stretch requests a base point while the diagonal remains in place")]
fn stretch_requests_base_diag_in_place(_world: &mut BddWorld) {
    expect::not_implemented("Stretch requests a base point while the diagonal remains in place");
}

#[then("the triad appears at the sketch origin")]
fn triad_at_sketch_origin(_world: &mut BddWorld) {
    expect::not_implemented("the triad appears at the sketch origin");
}

#[when("X is explicitly focused and replaced with 50")]
fn x_focused_replaced_50(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Tab selects Angle and 45 is typed")]
fn tab_angle_45_typed(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("a clearly displaced upper-left preview is visible")]
fn clearly_displaced_preview(_world: &mut BddWorld) {
    expect::not_implemented("a clearly displaced upper-left preview is visible");
}

#[when("Enter is pressed")]
fn enter_is_pressed(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch returns to selection and the displaced line remains")]
fn returns_selection_displaced_remains(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to selection and the displaced line remains");
}

#[then("the command closes with the displacement retained")]
fn cmd_closes_disp_retained(_world: &mut BddWorld) {
    expect::not_implemented("the command closes with the displacement retained");
}

#[given("Stretch is open with Precise Input disabled")]
fn stretch_open_precise_disabled(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("a right-to-left box is dragged around only the diagonal's lower endpoint")]
fn rtl_box_around_diag_lower(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("no selected curve highlight is visible")]
fn no_selected_curve_highlight(_world: &mut BddWorld) {
    expect::not_implemented("no selected curve highlight is visible");
}

#[when("Base Point is clicked")]
fn base_point_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the prompt permits a base point")]
fn prompt_permits_base_point(_world: &mut BddWorld) {
    expect::not_implemented("the prompt permits a base point");
}

#[when("the endpoint is clicked")]
fn endpoint_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch returns to geometry selection without an endpoint preview")]
fn returns_geom_no_preview(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to geometry selection without an endpoint preview");
}

#[when("the user clicks two opposite empty-canvas corners as a selection-window alternative")]
fn click_two_empty_corners(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Stretch closes without a visible geometry change")]
fn stretch_closes_no_change(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes without a visible geometry change");
}

#[given("Stretch is open in selection mode")]
fn stretch_open_selection_mode(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("empty canvas is right-clicked")]
fn empty_canvas_right_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}
