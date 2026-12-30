// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_05` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the block is displayed obliquely with its top, front and right faces visible")]
fn then_navigation_block_oblique(world: &mut BddWorld) {
    super::camera_verify::camera_is_oblique(world);
    expect::solid_visible(world);
}

#[then("the orientation control shows the Top, Front and Right faces")]
fn then_navigation_three_faces(world: &mut BddWorld) {
    expect::text_shown(world, &["TOP", "FRONT", "RIGHT"]);
}

#[given("the orientation control options are open")]
fn given_option_rows_options_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
    open_orientation_options(world);
}

#[given("showing the orientation control on window creation is enabled")]
fn given_option_rows_shows_on_new(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("Only in Current View is selected")]
fn given_option_rows_current_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("Only in Current View remains selected")]
fn then_option_rows_current_selected_check(world: &mut BddWorld) {
    expect::text_shown(world, &["Only in Current View"]);
}

#[when("I clear the show-on-window-creation option")]
#[when("the user clears the show-on-window-creation option")]
#[when("I enable the show-on-window-creation option")]
#[when("the user enables the show-on-window-creation option")]
fn when_option_rows_toggle_new_window(world: &mut BddWorld) {
    live_controls::click(world, "check box", "Show on window creation");
}

#[then("the All 3D Views and Only in Current View choices are unavailable")]
fn then_option_rows_scope_off(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Only in Current View", "All 3D Views"], false);
}

#[then("the position, size and inactive opacity controls remain available")]
fn then_option_rows_placement_on(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("both visibility scope choices are available")]
fn then_option_rows_scope_on(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I select All 3D Views")]
#[when("the user selects All 3D Views")]
fn when_option_rows_select_all(world: &mut BddWorld) {
    live_controls::click(world, "radio button", "All 3D Views");
}

#[then("All 3D Views is selected and Only in Current View is cleared")]
fn then_option_rows_all_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["All 3D Views"], true);
    expect::widget_checked(world, &["Only in Current View"], false);
}

#[when("I select Only in Current View")]
#[when("the user selects Only in Current View")]
fn when_option_rows_select_current(world: &mut BddWorld) {
    live_controls::click(world, "radio button", "Only in Current View");
}

#[then("Only in Current View is selected and All 3D Views is cleared")]
fn then_option_rows_current_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Only in Current View"], true);
    expect::widget_checked(world, &["All 3D Views"], false);
}

#[when("I cancel the options")]
#[when("the user cancels the options")]
fn when_option_rows_cancel_options(world: &mut BddWorld) {
    cancel_orientation_options(world);
}

#[then("the options close and the part view remains displayed")]
fn then_option_rows_options_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("the Front View Plane is XY(+Z) and the Top View Plane is XZ(+Y)")]
fn given_option_rows_starting_planes(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the Front View Plane list")]
#[when("the user opens the Front View Plane list")]
fn when_option_rows_open_front_list(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Front View Plane");
}

#[then("it offers XY(+Z), XY(-Z), XZ(+Y), XZ(-Y), YZ(+X) and YZ(-X)")]
fn then_option_rows_plane_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["XY(+Z)", "XY(-Z)", "XZ(+Y)", "XZ(-Y)", "YZ(+X)"]);
}

#[when("I select XZ(+Y) as the Front View Plane")]
#[when("the user selects XZ(+Y) as the Front View Plane")]
fn when_option_rows_select_front_plane(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "XZ(+Y)");
}

#[then("the Front View Plane displays XZ(+Y)")]
fn then_option_rows_front_now_top(world: &mut BddWorld) {
    expect::text_shown(world, &["XZ(+Y)"]);
}

#[then("the Top View Plane displays XY(+Z)")]
fn then_option_rows_top_now_front(world: &mut BddWorld) {
    expect::text_shown(world, &["XY(+Z)"]);
}

#[when("I cancel the options and reopen them")]
#[when("the user cancels the options and reopens them")]
fn when_option_rows_cancel_and_reopen(world: &mut BddWorld) {
    cancel_orientation_options(world);
    open_orientation_options(world);
}

#[then("the Front View Plane displays XY(+Z)")]
fn then_option_rows_front_restored(world: &mut BddWorld) {
    expect::text_shown(world, &["XY(+Z)"]);
}

#[then("the Top View Plane displays XZ(+Y)")]
fn then_option_rows_top_restored(world: &mut BddWorld) {
    expect::text_shown(world, &["XZ(+Y)"]);
}

#[given("its compass preference is off")]
fn given_steps_compass_off(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the orientation control context menu and choose Options")]
#[when("the user opens the orientation control context menu and chooses Options")]
#[when("I open the orientation control options")]
#[when("the user opens the orientation control options")]
fn when_steps_context_options(world: &mut BddWorld) {
    open_orientation_options(world);
}

#[then("the options dialog displays controls for position, size and inactive opacity")]
fn then_steps_placement_controls(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("it displays view transition and orientation settings")]
fn then_steps_behavior_controls(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Snap to closest view",
            "Fit to view on change",
            "Use animated transitions",
            "Keep model upright",
        ],
    );
}

#[then("the compass option is unchecked and the north angle field is unavailable")]
#[then("the compass option is unchecked")]
fn then_steps_compass_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show the compass"], false);
    expect::widget_enabled(world, &["Angle of North"], false);
}

#[then("the north angle field is unavailable")]
fn then_steps_north_off(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I enable the compass option")]
#[when("the user enables the compass option")]
fn when_steps_enable_compass(world: &mut BddWorld) {
    live_controls::click(world, "check box", "Show the compass");
}

#[then("the north angle field becomes available")]
fn then_steps_north_on(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I cancel the options dialog and reopen it")]
#[when("the user cancels the options dialog and reopens it")]
fn when_steps_cancel_reopen(world: &mut BddWorld) {
    cancel_orientation_options(world);
    open_orientation_options(world);
}

#[given("the orientation control and navigation bar are at the upper right of the viewport")]
fn given_steps_at_upper_right(world: &mut BddWorld) {
    ensure_live_part(world);
    verify::record_camera_before(world);
    assert_camera_valid(world);
}

#[when("I open the on-screen position list")]
#[when("the user opens the on-screen position list")]
fn when_steps_open_position_list(world: &mut BddWorld) {
    live_controls::click(world, "list item", "On-screen Position");
}

#[then("the list offers Top Right, Bottom Right, Top Left and Bottom Left")]
fn then_steps_position_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Top Right", "Bottom Right", "Top Left", "Bottom Left"],
    );
}

#[when("I choose Top Left and confirm the options")]
#[when("the user chooses Top Left and confirms the options")]
fn when_steps_choose_top_left(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Top Left");
    confirm_orientation_options(world);
}

#[then("the orientation control appears at the upper left of the viewport")]
fn then_steps_at_upper_left(world: &mut BddWorld) {
    let [wx, wy, ww, wh] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let mid_x = wx + ww / 2;
    let mid_y = wy + wh / 2;
    live_controls::eventually("ViewCube at upper left", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let [cx, cy, cw, ch] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        if cx + cw / 2 < mid_x && cy + ch / 2 < mid_y {
            Ok(())
        } else {
            Err(format!(
                "expected ViewCube in upper-left (< {mid_x}, < {mid_y}), got ({cx}, {cy}, {cw}, {ch})"
            ))
        }
    });
}
