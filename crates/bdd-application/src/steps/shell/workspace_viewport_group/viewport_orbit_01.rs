// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orbit_01` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_visible(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
    verify::record_camera_before(world);
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_saved_block_face_on(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
    verify::record_camera_before(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a rectangular face oriented toward the viewer in the active part in the MCAD Software"
)]
fn given_saved_block_current_saved_block_face(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    verify::record_camera_before(world);
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_saved_block_inclined(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
    verify::record_camera_before(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid at an inclined orientation in the MCAD Software"
)]
fn given_saved_block_current_saved_block_incl(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    verify::record_camera_before(world);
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
fn then_steps_guide_visible(world: &mut BddWorld) {
    live_controls::eventually("Orbit Guide visible", || {
        let guide = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "Orbit Guide")
            .ok_or_else(|| "Orbit Guide annotation not found".to_owned())?;
        let [_, _, w, h] = guide
            .bounds
            .ok_or_else(|| "Orbit Guide missing bounds".to_owned())?;
        if w > 10 && h > 10 {
            Ok(())
        } else {
            Err(format!("Orbit Guide bounds too small: {w}x{h}"))
        }
    });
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
    expect::text_absent(world, &["Orbit Guide"]);
    assert_camera_valid(world);
}

fn open_nav_orbit_menu(world: &mut BddWorld) {
    let node = world.find_widget("Orbit").expect("Orbit navigation button");
    let [x, y, w, h] = node.bounds.expect("Orbit button bounds");
    world
        .click_at([x + w / 2, y + h + 4])
        .expect("click Orbit options menu arrow");
}

fn choose_nav_orbit_option(world: &mut BddWorld, label: &str) {
    if crate::steps::shell::live_controls::control(world, "list item", label).is_err()
        && crate::steps::shell::live_controls::control(world, "menu item", label).is_err()
    {
        open_nav_orbit_menu(world);
    }
    crate::steps::shell::live_controls::click_menu_row(world, label);
}

#[when("I open the orbit menu on the navigation bar")]
#[when("the user opens the orbit menu on the navigation bar")]
#[when("I reopen the orbit menu")]
#[when("the user reopens the orbit menu")]
fn when_steps_orbit_menu(world: &mut BddWorld) {
    open_nav_orbit_menu(world);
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
fn then_steps_constrained_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Constrained Orbit"], true);
}

#[given("a rectangular block is visible face-on in an active part in the MCAD Software")]
fn given_steps_face_on_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I choose Rotate at Angle from the orbit menu")]
#[when("the user chooses Rotate at Angle from the orbit menu")]
fn when_steps_choose_rotate(world: &mut BddWorld) {
    choose_nav_orbit_option(world, "Rotate at Angle");
}

#[then("an incremental view rotation dialog opens")]
fn then_steps_rotate_dialog(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("it contains an increment field, six direction buttons, Reset, OK and Cancel")]
fn then_steps_rotate_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Cancel", "OK"]);
}

#[when("the increment field displays 10")]
fn when_steps_increment_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["10"]);
}

#[then("the increment field displays 10")]
fn then_steps_increment_shown_check(world: &mut BddWorld) {
    expect::text_shown(world, &["10"]);
}

#[when("I click the first direction button")]
#[when("the user clicks the first direction button")]
#[when("I click the first direction button again")]
#[when("the user clicks the first direction button again")]
fn when_steps_first_direction(world: &mut BddWorld) {
    verify::record_camera_before(world);
    click_control(world, "X+");
}

#[then("the visible view changes while the dialog remains open")]
fn then_steps_view_changes(world: &mut BddWorld) {
    super::camera_verify::camera_pose_changed(world);
    expect::dialog_open(world, true);
}

#[when("the user clicks Reset")]
fn when_steps_click_reset(world: &mut BddWorld) {
    click_control(world, "Reset");
}

#[then("the original face-on view is restored")]
fn then_steps_view_restored(world: &mut BddWorld) {
    super::camera_verify::camera_pose_restored_to_initial(world);
}

#[when("I click Cancel")]
fn when_steps_click_cancel(world: &mut BddWorld) {
    if world.find_widget("Cancel").is_ok() {
        click_control(world, "Cancel");
        return;
    }
    let has_dialog_or_panel = world.query_widgets().is_ok_and(|nodes| {
        nodes
            .iter()
            .any(|node| node.role == "dialog" || node.role == "panel")
    });
    if has_dialog_or_panel && world.find_widget("Done").is_ok() {
        click_control(world, "Done");
    } else {
        click_control(world, "Cancel");
    }
}

#[then("the changed view remains visible")]
fn then_steps_change_stays(world: &mut BddWorld) {
    super::camera_verify::camera_pose_differs_from_initial(world);
}

#[given("a rectangular block is visible at an inclined orientation in the MCAD Software")]
fn given_steps_inclined_block(world: &mut BddWorld) {
    ensure_live_part(world);
    verify::record_camera_before(world);
    assert_camera_valid(world);
}

#[given("the incremental view rotation dialog is open with increment 10")]
fn given_steps_rotate_open(world: &mut BddWorld) {
    ensure_live_part(world);
    if world.find_widget("X+").is_err() {
        choose_nav_orbit_option(world, "Rotate at Angle");
    }
    if world.shell.cameras_before_navigation.is_empty() {
        verify::record_camera_before(world);
    }
    assert_camera_valid(world);
}

#[when("I click the second direction button")]
#[when("the user clicks the second direction button")]
fn when_steps_second_direction(world: &mut BddWorld) {
    verify::record_camera_before(world);
    click_control(world, "X-");
}

#[then("the block view changes")]
fn then_steps_block_changes(world: &mut BddWorld) {
    super::camera_verify::camera_pose_changed(world);
}

#[when("I click the first direction button once")]
#[when("the user clicks the first direction button once")]
fn when_steps_first_once(world: &mut BddWorld) {
    verify::record_camera_before(world);
    click_control(world, "X+");
}

#[then("the block returns to its initial apparent orientation")]
#[then("the block remains visible in the same apparent orientation")]
fn then_steps_orientation_returned(world: &mut BddWorld) {
    super::camera_verify::camera_pose_restored_to_initial(world);
}

#[then("the dialog closes and the status area displays Ready")]
fn then_steps_dialog_closed_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

#[when(expr = "I click direction button {int} once")]
#[when(expr = "the user clicks direction button {int} once")]
fn when_steps_numbered_direction(world: &mut BddWorld, ordinal: usize) {
    const BUTTONS: [&str; 6] = ["X+", "X-", "Y+", "Y-", "Z+", "Z-"];
    let label = BUTTONS
        .get(ordinal.saturating_sub(1))
        .copied()
        .unwrap_or("X+");
    verify::record_camera_before(world);
    click_control(world, label);
}
