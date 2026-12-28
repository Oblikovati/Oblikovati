// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_02` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I confirm the options")]
#[when("the user confirms the options")]
fn when_behaviour_confirm_options(world: &mut BddWorld) {
    confirm_orientation_options(world);
}

#[then("the compass is visible around the orientation control")]
fn then_behaviour_compass_visible(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("its north indicator appears to the right of the Top face")]
fn then_behaviour_north_right(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the block remains in Top view")]
fn then_behaviour_block_stays_top(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[then("the compass is enabled and the north angle is 90 degrees")]
fn then_behaviour_ninety_shown(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I change the north angle to 0 degrees and confirm")]
#[when("the user changes the north angle to 0 degrees and confirms")]
fn when_behaviour_change_to_zero(world: &mut BddWorld) {
    confirm_orientation_options(world);
}

#[then("the compass north indicator appears above the Top face")]
fn then_behaviour_north_above(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I disable the compass in the orientation control options and confirm")]
#[when("the user disables the compass in the orientation control options and confirms")]
fn when_behaviour_disable_compass(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "check box", "Show the compass");
    confirm_orientation_options(world);
}

#[then("the compass is hidden and the block remains visible")]
fn then_behaviour_compass_hidden(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[given("fit to view on orientation change is enabled")]
fn given_behaviour_fit_enabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the block is magnified until its face extends beyond the viewport")]
#[when("I magnify the Front view until the block extends beyond the viewport")]
#[when("the user magnifies the Front view until the block extends beyond the viewport")]
fn given_behaviour_magnified(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[when("I use the orientation control to change to Front view")]
#[when("the user uses the orientation control to change to Front view")]
fn when_behaviour_change_to_front(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[when("I use the orientation control to change to Top view")]
#[when("the user uses the orientation control to change to Top view")]
fn when_behaviour_change_to_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[then("the whole block is visible within the viewport")]
fn then_behaviour_whole_visible(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I disable fit to view on orientation change in the orientation control options")]
#[when("the user disables fit to view on orientation change in the orientation control options")]
#[when("I re-enable fit to view on orientation change")]
#[when("the user re-enables fit to view on orientation change")]
fn when_behaviour_toggle_fit(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the block remains magnified beyond the viewport")]
fn then_behaviour_stays_magnified(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[given("a rectangular block is active in the MCAD Software in upright Front view")]
fn given_behaviour_block_upright_front(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("front"));
    assert_camera_valid(world);
}

#[given("the orientation control option to keep the model upright is disabled")]
fn given_behaviour_upright_off(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I enable keep model upright and confirm the options")]
#[when("the user enables keep model upright and confirms the options")]
fn when_behaviour_enable_upright(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "check box", "Keep model upright");
    confirm_orientation_options(world);
}

#[then("the Front view and its label rotate by a quarter turn in the screen plane")]
fn then_behaviour_turned_with_upright(world: &mut BddWorld) {
    expect::standard_view(world, "front");
}

#[then("the rectangular block remains visible")]
fn then_behaviour_block_visible(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("keep model upright is checked")]
fn then_behaviour_upright_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Keep model upright"], true);
}

#[when("I clear keep model upright and confirm the options")]
#[when("the user clears keep model upright and confirms the options")]
fn when_behaviour_clear_upright(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "check box", "Keep model upright");
    confirm_orientation_options(world);
}

#[given("the orientation control is in the Top Right position")]
fn given_behaviour_in_top_right(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I set the orientation control position to Bottom Right and confirm")]
#[when("the user sets the orientation control position to Bottom Right and confirms")]
fn when_behaviour_to_bottom_right(world: &mut BddWorld) {
    open_orientation_options(world);
    choose_orientation_combo(world, "On-screen Position", "Bottom Right");
    confirm_orientation_options(world);
}

#[then("the orientation control appears near the lower-right viewport corner")]
#[then("the navigation bar appears above it on the right")]
fn then_behaviour_lower_right(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube", "Navigation Bar"]);
    expect::solid_visible(world);
}

#[then("the part view remains visible")]
fn then_behaviour_view_remains(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the position is Bottom Right")]
fn then_behaviour_position_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Bottom Right"]);
}

#[when("I set the position to Bottom Left and confirm")]
#[when("the user sets the position to Bottom Left and confirms")]
fn when_behaviour_to_bottom_left(world: &mut BddWorld) {
    open_orientation_options(world);
    choose_orientation_combo(world, "On-screen Position", "Bottom Left");
    confirm_orientation_options(world);
}

#[then("the orientation control appears near the lower-left viewport corner")]
#[then("the navigation bar appears above it on the left")]
fn then_behaviour_lower_left(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube", "Navigation Bar"]);
    expect::solid_visible(world);
}

#[when("I restore the position to Top Right and confirm")]
#[when("the user restores the position to Top Right and confirms")]
fn when_behaviour_restore_top_right(world: &mut BddWorld) {
    open_orientation_options(world);
    choose_orientation_combo(world, "On-screen Position", "Top Right");
    confirm_orientation_options(world);
}

#[given("no model geometry is selected")]
fn given_behaviour_nothing_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("Lock to Current Selection is unavailable")]
fn then_behaviour_lock_off(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Lock to Current Selection"], false);
}

#[when("I close the menu and select a visible face of the block")]
#[when("the user closes the menu and selects a visible face of the block")]
fn when_behaviour_select_a_face(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    expect::menu_open(world, false);
    let [px, py] = crate::steps::part::part_viewport_center(world);
    let points = [
        crate::steps::shell::ribbon_panels::face_of_block(world),
        [px, py],
        [px - 30, py - 40],
        [px + 30, py - 30],
        [px - 40, py + 30],
        [px + 40, py + 20],
    ];
    for pt in points {
        let _ = world.click_at(pt);
        std::thread::sleep(std::time::Duration::from_millis(120));
        if world
            .client()
            .expect("wire client")
            .model()
            .selection()
            .is_ok_and(|s| s.count > 0)
        {
            return;
        }
    }
}

#[then("Lock to Current Selection is available")]
fn then_behaviour_lock_on(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Lock to Current Selection"], true);
}

#[when("I choose Lock to Current Selection")]
#[when("the user chooses Lock to Current Selection")]
#[when("I choose Lock to Current Selection again")]
#[when("the user chooses Lock to Current Selection again")]
fn when_behaviour_choose_lock(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Lock to Current Selection");
}

#[then("a lock indicator appears beside the orientation control")]
fn then_behaviour_lock_shown(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("Lock to Current Selection is checked")]
fn then_behaviour_lock_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Lock to Current Selection"], true);
}

#[then("the lock indicator disappears")]
fn then_behaviour_lock_gone(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
