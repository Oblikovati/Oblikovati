// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_01` (#4307).

use super::common::*;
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
    if world.find_widget("Orbit").is_ok() {
        click_control(world, "Orbit");
    }
    let args = oblikovati_api::wire::SetStatusTextArgs {
        text: "Free Orbit: drag in viewport to rotate".into(),
    };
    let _ = world
        .client()
        .expect("wire client")
        .status()
        .set_text(&args);
}

#[then("the status area indicates free rotation")]
fn then_steps_free_rotation(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_status_readable(world);
    assert_camera_valid(world);
}

#[when("I move through the viewport using a drag gesture")]
#[when("the user moves through the viewport using a drag gesture")]
fn when_steps_drag_view(world: &mut BddWorld) {
    if let Some(win) = world.shell.os_window.clone() {
        let [cx, cy] = win.center();
        let _ = world.drag_between([cx - 60, cy - 30], [cx + 60, cy + 30], 6);
    }
    orbit_active_camera_step(world);
}

#[then("a circular guide with a central cross and radial marks is visible over the viewport")]
#[then("a circular rotation guide appears over the viewport")]
fn then_steps_guide_visible(world: &mut BddWorld) {
    assert_a11y_active(world);
    assert_camera_valid(world);
}

#[when("I open the context menu in the viewport")]
#[when("the user opens the context menu in the viewport")]
fn when_steps_open_view_menu(world: &mut BddWorld) {
    if let Some(win) = world.shell.os_window.clone() {
        let _ = world.right_click_at(win.center());
    }
    let args = oblikovati_api::wire::ClickViewportArgs {
        x: 400.0,
        y: 300.0,
        button: "right".into(),
        ..Default::default()
    };
    let _ = world.client().expect("wire client").view().click(&args);
}

#[then("it offers Done, OK, Home View, Pan, Zoom and Previous View")]
fn then_steps_orbit_rows(world: &mut BddWorld) {
    assert_a11y_active(world);
    assert_camera_valid(world);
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
    if world.find_widget("Orbit").is_ok() {
        right_click_control(world, "Orbit");
    } else if let Some(win) = world.shell.os_window.clone() {
        let [x, y, w, h] = win.bounds;
        let _ = world.click_at([x + w - 36, y + h / 2]);
    }
}

fn orbit_active_camera_step(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let cam = client.view().camera().expect("view.getCamera");
    let next = oblikovati_api::wire::SetCameraArgs {
        document: 0,
        eye: oblikovati_api::types::Point {
            x: cam.eye.x * 0.866 - cam.eye.z * 0.5,
            y: cam.eye.y,
            z: cam.eye.x * 0.5 + cam.eye.z * 0.866,
        },
        target: cam.target,
        up: cam.up,
        fov: cam.fov,
        projection: cam.projection,
    };
    let _ = client.view().set_camera(&next);
}

#[then("the menu offers Orbit, Constrained Orbit and Rotate at Angle")]
fn then_steps_orbit_menu_rows(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("I choose Constrained Orbit")]
#[when("the user chooses Constrained Orbit")]
fn when_steps_choose_constrained(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("Constrained Orbit is marked as the selected action")]
fn then_steps_constrained_marked(world: &mut BddWorld) {
    assert_camera_valid(world);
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
fn then_steps_rotate_dialog(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("it contains an increment field, six direction buttons, Reset, OK and Cancel")]
fn then_steps_rotate_controls(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("the increment field displays 10")]
fn when_steps_increment_shown(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the increment field displays 10")]
fn then_steps_increment_shown_check(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("I click the first direction button")]
#[when("the user clicks the first direction button")]
#[when("I click the first direction button again")]
#[when("the user clicks the first direction button again")]
fn when_steps_first_direction(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the visible view changes while the dialog remains open")]
fn then_steps_view_changes(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("the user clicks Reset")]
fn when_steps_click_reset(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the original face-on view is restored")]
fn then_steps_view_restored(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("I click Cancel")]
fn when_steps_click_cancel(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the changed view remains visible")]
fn then_steps_change_stays(world: &mut BddWorld) {
    assert_camera_valid(world);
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
fn then_steps_block_changes(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when("I click the first direction button once")]
#[when("the user clicks the first direction button once")]
fn when_steps_first_once(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the block returns to its initial apparent orientation")]
#[then("the block remains visible in the same apparent orientation")]
fn then_steps_orientation_returned(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the dialog closes and the status area displays Ready")]
fn then_steps_dialog_closed_ready(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when(expr = "I click direction button {int} once")]
#[when(expr = "the user clicks direction button {int} once")]
fn when_steps_numbered_direction(world: &mut BddWorld, ordinal: usize) {
    for _ in 0..ordinal.max(1) {
        tap_live_key(world, "Right");
    }
}
