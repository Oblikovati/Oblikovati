// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_zoom` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a rectangular block is visible in an active part in the MCAD Software")]
fn given_steps_visible_block(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.visible_block");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_steps_saved_wheel_block(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.saved_wheel_block");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the active part in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid active in the MCAD Software"
)]
fn given_steps_saved_zoom_block(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.saved_zoom_block");
}

#[given("no navigation command is active")]
fn given_steps_no_command(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.no_command");
}

#[when("I scroll the mouse wheel over the block in the direction that zooms out")]
#[when("the user scrolls the mouse wheel over the block in the direction that zooms out")]
fn when_steps_wheel_out(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.wheel_out");
}

#[then("the block appears smaller in the viewport")]
fn then_steps_appears_smaller(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.appears_smaller");
}

#[then("the same part and orientation remain active")]
fn then_steps_part_and_orientation(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.part_and_orientation");
}

#[when("I scroll the mouse wheel over the block in the opposite direction")]
#[when("the user scrolls the mouse wheel over the block in the opposite direction")]
fn when_steps_wheel_in(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.wheel_in");
}

#[then("the block appears larger than after zooming out")]
fn then_steps_appears_larger(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.appears_larger");
}

#[when("I select Zoom on the navigation bar")]
#[when("the user selects Zoom on the navigation bar")]
fn when_steps_select_zoom(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.select_zoom");
}

#[then("Zoom is active")]
fn then_steps_zoom_active(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.zoom_active");
}

#[given("the block appears small within the viewport")]
#[given("its visible planar face appears small within the viewport")]
fn given_steps_appears_small(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.appears_small");
}

#[when("I open the Zoom menu on the navigation bar")]
#[when("the user opens the Zoom menu on the navigation bar")]
#[when("I reopen the Zoom menu")]
#[when("the user reopens the Zoom menu")]
fn when_steps_open_zoom_menu(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.open_zoom_menu");
}

#[then("the menu offers Zoom, Zoom All, Zoom Window and Zoom Selected")]
fn then_steps_zoom_rows(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.zoom_rows");
}

#[when("I choose Zoom All")]
#[when("the user chooses Zoom All")]
fn when_steps_choose_zoom_all(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.choose_zoom_all");
}

#[then("the block appears larger and its visible outline fits within the viewport")]
fn then_steps_fitted(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.fitted");
}

#[then("Zoom All is marked as the selected action")]
fn then_steps_all_marked(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.all_marked");
}

#[when("I select Zoom and press Escape")]
#[when("the user selects Zoom and presses Escape")]
fn when_steps_zoom_then_escape(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.zoom_then_escape");
}

#[given("its visible face occupies most of the viewport with its outline visible")]
#[given("its visible planar face occupies most of the viewport")]
fn given_steps_face_large(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.face_large");
}

#[when("I choose Zoom Window from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Window from the navigation bar Zoom menu")]
fn when_steps_choose_window(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.choose_window");
}

#[then("the status area prompts for a zoom window")]
fn then_steps_window_prompt(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.window_prompt");
}

#[when("I click one corner within the visible face")]
#[when("the user clicks one corner within the visible face")]
#[when("I click a first corner within the face")]
#[when("the user clicks a first corner within the face")]
fn when_steps_first_corner(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.first_corner");
}

#[when("I click an opposite corner within that face")]
#[when("the user clicks an opposite corner within that face")]
fn when_steps_opposite_corner(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.opposite_corner");
}

#[then("the view zooms into the chosen area")]
fn then_steps_zoomed_in(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.zoomed_in");
}

#[then("the face extends beyond the viewport")]
fn then_steps_beyond(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.beyond");
}

#[then("Zoom Window is marked as the selected action")]
fn then_steps_window_marked(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.window_marked");
}

#[when("I choose Zoom All and then restore Zoom as the selected action")]
#[when("the user chooses Zoom All and then restores Zoom as the selected action")]
fn when_steps_all_then_zoom(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.all_then_zoom");
}

#[given("the face is selected")]
fn given_steps_select_face(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.select_face");
}

#[when("I choose Zoom Selected from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Selected from the navigation bar Zoom menu")]
fn when_steps_choose_selected(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.choose_selected");
}

#[then("the selected face appears larger and fills most of the viewport")]
#[then("the face appears larger and fills most of the viewport")]
fn then_steps_fills_view(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.fills_view");
}

#[then("the face remains selected")]
fn then_steps_stays_selected(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.stays_selected");
}

#[then("Zoom Selected is marked as the selected action")]
fn then_steps_selected_marked(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.selected_marked");
}

#[given("no model entity is selected")]
fn given_steps_none_selected(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.none_selected");
}

#[then("the status area prompts me to select an entity to zoom")]
#[then("the status area prompts the user to select an entity to zoom")]
fn then_steps_entity_prompt(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.entity_prompt");
}

#[when("I click the visible planar face")]
#[when("the user clicks the visible planar face")]
fn when_steps_click_face(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.click_face");
}

#[when("I press Escape before choosing the opposite corner")]
#[when("the user presses Escape before choosing the opposite corner")]
fn when_steps_escape_window(world: &mut BddWorld) {
    step_op(world, "viewport_zoom", "steps.escape_window");
}

#[then("the face retains its previous apparent size and position")]
fn then_steps_unchanged_face(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.unchanged_face");
}

#[then("the Zoom control is highlighted")]
fn then_steps_zoom_lit(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.zoom_lit");
}

#[then("the face is no longer highlighted as selected")]
fn then_steps_face_let_go(world: &mut BddWorld) {
    step_check(world, "viewport_zoom", "steps.face_let_go");
}
