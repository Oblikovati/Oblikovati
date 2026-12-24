// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_05` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the block is displayed obliquely with its top, front and right faces visible")]
fn then_navigation_block_oblique(_world: &mut BddWorld) {
    expect::not_implemented(
        "the block is displayed obliquely with its top, front and right faces visible",
    );
}

#[then("the orientation control shows the Top, Front and Right faces")]
fn then_navigation_three_faces(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control shows the Top, Front and Right faces");
}

#[given("the orientation control options are open")]
fn given_option_rows_options_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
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
fn then_option_rows_current_selected_check(_world: &mut BddWorld) {
    expect::not_implemented("Only in Current View remains selected");
}

#[when("I clear the show-on-window-creation option")]
#[when("the user clears the show-on-window-creation option")]
#[when("I enable the show-on-window-creation option")]
#[when("the user enables the show-on-window-creation option")]
fn when_option_rows_toggle_new_window(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the All 3D Views and Only in Current View choices are unavailable")]
fn then_option_rows_scope_off(_world: &mut BddWorld) {
    expect::not_implemented("the All 3D Views and Only in Current View choices are unavailable");
}

#[then("the position, size and inactive opacity controls remain available")]
fn then_option_rows_placement_on(_world: &mut BddWorld) {
    expect::not_implemented("the position, size and inactive opacity controls remain available");
}

#[then("both visibility scope choices are available")]
fn then_option_rows_scope_on(_world: &mut BddWorld) {
    expect::not_implemented("both visibility scope choices are available");
}

#[when("I select All 3D Views")]
#[when("the user selects All 3D Views")]
fn when_option_rows_select_all(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("All 3D Views is selected and Only in Current View is cleared")]
fn then_option_rows_all_selected(_world: &mut BddWorld) {
    expect::not_implemented("All 3D Views is selected and Only in Current View is cleared");
}

#[when("I select Only in Current View")]
#[when("the user selects Only in Current View")]
fn when_option_rows_select_current(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("Only in Current View is selected and All 3D Views is cleared")]
fn then_option_rows_current_only(_world: &mut BddWorld) {
    expect::not_implemented("Only in Current View is selected and All 3D Views is cleared");
}

#[when("I cancel the options")]
#[when("the user cancels the options")]
fn when_option_rows_cancel_options(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the options close and the part view remains displayed")]
fn then_option_rows_options_closed(_world: &mut BddWorld) {
    expect::not_implemented("the options close and the part view remains displayed");
}

#[given("the Front View Plane is XY(+Z) and the Top View Plane is XZ(+Y)")]
fn given_option_rows_starting_planes(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the Front View Plane list")]
#[when("the user opens the Front View Plane list")]
fn when_option_rows_open_front_list(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[then("it offers XY(+Z), XY(-Z), XZ(+Y), XZ(-Y), YZ(+X) and YZ(-X)")]
fn then_option_rows_plane_rows(_world: &mut BddWorld) {
    expect::not_implemented("it offers XY(+Z), XY(-Z), XZ(+Y), XZ(-Y), YZ(+X) and YZ(-X)");
}

#[when("I select XZ(+Y) as the Front View Plane")]
#[when("the user selects XZ(+Y) as the Front View Plane")]
fn when_option_rows_select_front_plane(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[then("the Front View Plane displays XZ(+Y)")]
fn then_option_rows_front_now_top(_world: &mut BddWorld) {
    expect::not_implemented("the Front View Plane displays XZ(+Y)");
}

#[then("the Top View Plane displays XY(+Z)")]
fn then_option_rows_top_now_front(_world: &mut BddWorld) {
    expect::not_implemented("the Top View Plane displays XY(+Z)");
}

#[when("I cancel the options and reopen them")]
#[when("the user cancels the options and reopens them")]
fn when_option_rows_cancel_and_reopen(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the Front View Plane displays XY(+Z)")]
fn then_option_rows_front_restored(_world: &mut BddWorld) {
    expect::not_implemented("the Front View Plane displays XY(+Z)");
}

#[then("the Top View Plane displays XZ(+Y)")]
fn then_option_rows_top_restored(_world: &mut BddWorld) {
    expect::not_implemented("the Top View Plane displays XZ(+Y)");
}

#[then("the active part remains visible")]
fn then_steps_visible_active_part(_world: &mut BddWorld) {
    expect::not_implemented("the active part remains visible");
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
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the options dialog displays controls for position, size and inactive opacity")]
fn then_steps_placement_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the options dialog displays controls for position, size and inactive opacity",
    );
}

#[then("it displays view transition and orientation settings")]
fn then_steps_behavior_controls(_world: &mut BddWorld) {
    expect::not_implemented("it displays view transition and orientation settings");
}

#[then("the compass option is unchecked and the north angle field is unavailable")]
#[then("the compass option is unchecked")]
fn then_steps_compass_unchecked(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the north angle field is unavailable")]
fn then_steps_north_off(_world: &mut BddWorld) {
    expect::not_implemented("the north angle field is unavailable");
}

#[when("I enable the compass option")]
#[when("the user enables the compass option")]
fn when_steps_enable_compass(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the north angle field becomes available")]
fn then_steps_north_on(_world: &mut BddWorld) {
    expect::not_implemented("the north angle field becomes available");
}

#[when("I cancel the options dialog and reopen it")]
#[when("the user cancels the options dialog and reopens it")]
fn when_steps_cancel_reopen(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[given("the orientation control and navigation bar are at the upper right of the viewport")]
fn given_steps_at_upper_right(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the on-screen position list")]
#[when("the user opens the on-screen position list")]
fn when_steps_open_position_list(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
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
    set_view_orientation(world, orientation_from_text("top"));
}

#[then("the orientation control appears at the upper left of the viewport")]
fn then_steps_at_upper_left(_world: &mut BddWorld) {
    expect::not_implemented("the orientation control appears at the upper left of the viewport");
}
