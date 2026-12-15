// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_01` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_visible(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "saved_block.saved_block_visible");
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_face_on(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "saved_block.saved_block_face_on");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_current_saved_block_face(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orbit",
        "saved_block.current_saved_block_face_on",
    );
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_saved_block_inclined(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "saved_block.saved_block_inclined");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_current_saved_block_incl(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orbit",
        "saved_block.current_saved_block_inclined",
    );
}

#[when("I select the orbit control on the navigation bar")]
#[when("the user selects the orbit control on the navigation bar")]
fn when_steps_select_orbit(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.select_orbit");
}

#[then("the status area indicates free rotation")]
fn then_steps_free_rotation(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.free_rotation");
}

#[when("I move through the viewport using a drag gesture")]
#[when("the user moves through the viewport using a drag gesture")]
fn when_steps_drag_view(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.drag_view");
}

#[then("a circular guide with a central cross and radial marks is visible over the viewport")]
#[then("a circular rotation guide appears over the viewport")]
fn then_steps_guide_visible(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.guide_visible");
}

#[when("I open the context menu in the viewport")]
#[when("the user opens the context menu in the viewport")]
fn when_steps_open_view_menu(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.open_view_menu");
}

#[then("it offers Done, OK, Home View, Pan, Zoom and Previous View")]
fn then_steps_orbit_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.orbit_rows");
}

#[then("the circular guide disappears")]
#[then("the guide disappears")]
fn then_steps_guide_gone(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.guide_gone");
}

#[when("I open the orbit menu on the navigation bar")]
#[when("the user opens the orbit menu on the navigation bar")]
#[when("I reopen the orbit menu")]
#[when("the user reopens the orbit menu")]
fn when_steps_orbit_menu(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.orbit_menu");
}

#[then("the menu offers Orbit, Constrained Orbit and Rotate at Angle")]
fn then_steps_orbit_menu_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.orbit_menu_rows");
}

#[when("I choose Constrained Orbit")]
#[when("the user chooses Constrained Orbit")]
fn when_steps_choose_constrained(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.choose_constrained");
}

#[then("Constrained Orbit is marked as the selected action")]
fn then_steps_constrained_marked(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.constrained_marked");
}

#[given("a rectangular block is visible face-on in an active part in the MCAD Software")]
fn given_steps_face_on_block(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.face_on_block");
}

#[when("I choose Rotate at Angle from the orbit menu")]
#[when("the user chooses Rotate at Angle from the orbit menu")]
fn when_steps_choose_rotate(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.choose_rotate");
}

#[then("an incremental view rotation dialog opens")]
fn then_steps_rotate_dialog(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.rotate_dialog");
}

#[then("it contains an increment field, six direction buttons, Reset, OK and Cancel")]
fn then_steps_rotate_controls(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.rotate_controls");
}

#[when("the increment field displays 10")]
fn when_steps_increment_shown(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.increment_shown");
}

#[then("the increment field displays 10")]
fn then_steps_increment_shown_check(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.increment_shown_check");
}

#[when("I click the first direction button")]
#[when("the user clicks the first direction button")]
#[when("I click the first direction button again")]
#[when("the user clicks the first direction button again")]
fn when_steps_first_direction(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.first_direction");
}

#[then("the visible view changes while the dialog remains open")]
fn then_steps_view_changes(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.view_changes");
}

#[when("the user clicks Reset")]
fn when_steps_click_reset(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.click_reset");
}

#[then("the original face-on view is restored")]
fn then_steps_view_restored(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.view_restored");
}

#[when("I click Cancel")]
fn when_steps_click_cancel(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.click_cancel");
}

#[when("the user clicks OK")]
#[when("the user chooses OK")]
fn when_steps_click_ok(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.click_ok");
}

#[then("the changed view remains visible")]
fn then_steps_change_stays(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.change_stays");
}

#[given("a rectangular block is visible at an inclined orientation in the MCAD Software")]
fn given_steps_inclined_block(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.inclined_block");
}

#[given("the incremental view rotation dialog is open with increment 10")]
fn given_steps_rotate_open(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.rotate_open");
}

#[when("I click the second direction button")]
#[when("the user clicks the second direction button")]
fn when_steps_second_direction(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.second_direction");
}

#[then("the block view changes")]
fn then_steps_block_changes(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.block_changes");
}

#[when("I click the first direction button once")]
#[when("the user clicks the first direction button once")]
fn when_steps_first_once(world: &mut BddWorld) {
    step_op(world, "viewport_orbit", "steps.first_once");
}

#[then("the block returns to its initial apparent orientation")]
#[then("the block remains visible in the same apparent orientation")]
fn then_steps_orientation_returned(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.orientation_returned");
}

#[then("the dialog remains open")]
fn then_steps_dialog_open(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.dialog_open");
}

#[then("the dialog closes and the status area displays Ready")]
fn then_steps_dialog_closed_ready(world: &mut BddWorld) {
    step_check(world, "viewport_orbit", "steps.dialog_closed_ready");
}

#[when(expr = "I click direction button {int} once")]
#[when(expr = "the user clicks direction button {int} once")]
fn when_steps_numbered_direction(world: &mut BddWorld, ordinal: usize) {
    set_kv(
        world,
        "viewport_orbit.steps.numbered_direction",
        ordinal.to_string(),
    );
    step_op(world, "viewport_orbit", "steps.numbered_direction");
}
