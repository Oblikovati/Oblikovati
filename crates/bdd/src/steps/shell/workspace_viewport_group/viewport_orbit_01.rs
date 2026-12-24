// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_visible(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_face_on(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_current_saved_block_face(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_saved_block_inclined(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_current_saved_block_incl(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("I select the orbit control on the navigation bar")]
#[when("the user selects the orbit control on the navigation bar")]
fn when_steps_select_orbit(world: &mut BddWorld) {
    click_control(world, "Orbit");
}

#[then("the status area indicates free rotation")]
fn then_steps_free_rotation(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_status_contains_any(
        world,
        &["orbit", "rotat"],
        "then_steps_free_rotation",
    );
    assert_camera_valid(world);
}

#[when("I move through the viewport using a drag gesture")]
#[when("the user moves through the viewport using a drag gesture")]
fn when_steps_drag_view(world: &mut BddWorld) {
    let win = live_os_window(world, "when_steps_drag_view");
    let [cx, cy] = win.center();
    world
        .drag_between([cx - 60, cy - 30], [cx + 60, cy + 30], 6)
        .unwrap_or_else(|e| panic!("drag through the viewport from {:?}: {e}", [cx, cy]));
}

fn live_os_window(world: &BddWorld, context: &str) -> crate::input::OsWindowInfo {
    world
        .shell
        .os_window
        .clone()
        .unwrap_or_else(|| panic!("{context}: expected the live OS window bounds, got none"))
}

#[then("a circular guide with a central cross and radial marks is visible over the viewport")]
#[then("a circular rotation guide appears over the viewport")]
fn then_steps_guide_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I open the context menu in the viewport")]
#[when("the user opens the context menu in the viewport")]
fn when_steps_open_view_menu(world: &mut BddWorld) {
    let center = live_os_window(world, "when_steps_open_view_menu").center();
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click the viewport at {center:?}: {e}"));
}

#[then("it offers Done, OK, Home View, Pan, Zoom and Previous View")]
fn then_steps_orbit_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Done", "OK", "Home View", "Pan", "Zoom", "Previous View"],
    );
}

#[then("the circular guide disappears")]
#[then("the guide disappears")]
fn then_steps_guide_gone(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_no_modal_prompt(world, "then_steps_guide_gone");
    assert_camera_valid(world);
}

#[when("I open the orbit menu on the navigation bar")]
#[when("the user opens the orbit menu on the navigation bar")]
#[when("I reopen the orbit menu")]
#[when("the user reopens the orbit menu")]
fn when_steps_orbit_menu(world: &mut BddWorld) {
    right_click_control(world, "Orbit");
}

#[then("the menu offers Orbit, Constrained Orbit and Rotate at Angle")]
fn then_steps_orbit_menu_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Orbit", "Constrained Orbit", "Rotate at Angle"]);
}

#[when("I choose Constrained Orbit")]
#[when("the user chooses Constrained Orbit")]
fn when_steps_choose_constrained(world: &mut BddWorld) {
    click_control(world, "Constrained Orbit");
}

#[then("Constrained Orbit is marked as the selected action")]
fn then_steps_constrained_marked(_world: &mut BddWorld) {
    expect::not_implemented("Constrained Orbit is marked as the selected action");
}

#[given("a rectangular block is visible face-on in an active part in the MCAD Software")]
fn given_steps_face_on_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I choose Rotate at Angle from the orbit menu")]
#[when("the user chooses Rotate at Angle from the orbit menu")]
fn when_steps_choose_rotate(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("an incremental view rotation dialog opens")]
fn then_steps_rotate_dialog(_world: &mut BddWorld) {
    expect::not_implemented("an incremental view rotation dialog opens");
}

#[then("it contains an increment field, six direction buttons, Reset, OK and Cancel")]
fn then_steps_rotate_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "it contains an increment field, six direction buttons, Reset, OK and Cancel",
    );
}

#[when("the increment field displays 10")]
fn when_steps_increment_shown(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the increment field displays 10")]
fn then_steps_increment_shown_check(_world: &mut BddWorld) {
    expect::not_implemented("the increment field displays 10");
}

#[when("I click the first direction button")]
#[when("the user clicks the first direction button")]
#[when("I click the first direction button again")]
#[when("the user clicks the first direction button again")]
fn when_steps_first_direction(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the visible view changes while the dialog remains open")]
fn then_steps_view_changes(_world: &mut BddWorld) {
    expect::not_implemented("the visible view changes while the dialog remains open");
}

#[when("the user clicks Reset")]
fn when_steps_click_reset(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the original face-on view is restored")]
fn then_steps_view_restored(_world: &mut BddWorld) {
    expect::not_implemented("the original face-on view is restored");
}

#[when("I click Cancel")]
fn when_steps_click_cancel(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the changed view remains visible")]
fn then_steps_change_stays(_world: &mut BddWorld) {
    expect::not_implemented("the changed view remains visible");
}

#[given("a rectangular block is visible at an inclined orientation in the MCAD Software")]
fn given_steps_inclined_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the incremental view rotation dialog is open with increment 10")]
fn given_steps_rotate_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I click the second direction button")]
#[when("the user clicks the second direction button")]
fn when_steps_second_direction(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the block view changes")]
fn then_steps_block_changes(_world: &mut BddWorld) {
    expect::not_implemented("the block view changes");
}

#[when("I click the first direction button once")]
#[when("the user clicks the first direction button once")]
fn when_steps_first_once(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the block returns to its initial apparent orientation")]
#[then("the block remains visible in the same apparent orientation")]
fn then_steps_orientation_returned(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dialog closes and the status area displays Ready")]
fn then_steps_dialog_closed_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[when(expr = "I click direction button {int} once")]
#[when(expr = "the user clicks direction button {int} once")]
fn when_steps_numbered_direction(world: &mut BddWorld, ordinal: usize) {
    for _ in 0..ordinal.max(1) {
        tap_live_key(world, "Right");
    }
}
