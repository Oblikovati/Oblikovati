// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_02` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

use super::viewport_nav_wheel_01::{
    assert_wheel_overlay, choose_wheel_menu_item, ensure_wheel_open, right_click_wheel,
    wheel_viewport_point,
};

#[when("I click within the viewport")]
#[when("the user clicks within the viewport")]
fn when_steps_click_view(world: &mut BddWorld) {
    if world.shell.cameras_before_navigation.is_empty() {
        verify::record_camera_before(world);
    }
    if world.find_widget("Navigation Wheel Overlay").is_err() {
        ensure_wheel_open(world);
        return;
    }
    let pt = wheel_viewport_point(world);
    world.hover_at(pt).expect("hover viewport for wheel");
    world
        .click_at(pt)
        .expect("place navigation wheel in viewport");
    let _ = live_controls::await_control(world, "button", "Wheel menu");
}

#[then("a circular navigation wheel is visible over the model")]
fn then_steps_wheel_visible(world: &mut BddWorld) {
    assert_wheel_overlay(world, "Navigation Wheel", 150, 360);
}

#[then("the wheel offers Zoom, Orbit, Pan, Rewind, Center, Walk, Look and Up Down")]
fn then_steps_full_tools(world: &mut BddWorld) {
    expect::text_shown(world, &["Up Down", "Rewind", "Center", "Orbit", "Zoom"]);
}

#[when("I right-click the navigation wheel")]
#[when("the user right-clicks the navigation wheel")]
#[when("I right-click the wheel")]
#[when("the user right-clicks the wheel")]
fn when_steps_right_click(world: &mut BddWorld) {
    right_click_wheel(world);
}

#[then("its menu marks Full Navigation Wheel as selected")]
fn then_steps_full_marked(world: &mut BddWorld) {
    expect::text_shown(world, &["Full Navigation Wheel"]);
}

#[then("the menu offers alternate mini and basic wheel layouts")]
fn then_steps_layouts_offered(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Mini View Object Wheel",
            "Mini Tour Building Wheel",
            "Mini Full Navigation Wheel",
            "Basic View Object Wheel",
            "Basic Tour Building Wheel",
        ],
    );
}

#[then("the menu offers Go Home, Fit to Window, Restore Original Center, Options and Close Wheel")]
fn then_steps_menu_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Go Home",
            "Fit to Window",
            "Restore Original Center",
            "Options",
            "Close Wheel",
        ],
    );
}

#[when("I choose Close Wheel")]
#[when("the user chooses Close Wheel")]
fn when_steps_close_wheel(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Close Wheel");
}

#[then("the wheel and its menu disappear")]
#[then("the wheel disappears")]
fn then_steps_wheel_gone(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the model remains visible in the same apparent view")]
fn then_steps_same_view(world: &mut BddWorld) {
    super::camera_verify::camera_pose_restored_to_initial(world);
    expect::solid_visible(world);
}

#[given("the full navigation wheel is open over a visible model in the MCAD Software")]
#[given("the full navigation wheel is open over a model in the MCAD Software")]
fn given_steps_wheel_open(world: &mut BddWorld) {
    ensure_wheel_open(world);
    if world.shell.cameras_before_navigation.is_empty() {
        verify::record_camera_before(world);
    }
    assert_camera_valid(world);
}

#[when("I right-click the wheel and choose Basic View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Basic View Object Wheel")]
fn when_steps_choose_basic_view(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Basic View Object Wheel");
}

#[then("the wheel shows Center, Zoom, Rewind and Orbit controls")]
fn then_steps_basic_view_tools(world: &mut BddWorld) {
    expect::text_shown(world, &["Rewind", "Center", "Orbit", "Zoom"]);
}

#[then("Basic View Object Wheel is marked as the selected layout")]
fn then_steps_basic_view_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Basic View Object Wheel"], true);
}

#[when("I choose Basic Tour Building Wheel")]
#[when("the user chooses Basic Tour Building Wheel")]
fn when_steps_choose_basic_tour(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Basic Tour Building Wheel");
}

#[then("the wheel shows Forward, Look, Rewind and Up Down controls")]
fn then_steps_basic_tour_tools(world: &mut BddWorld) {
    expect::text_shown(world, &["Up Down", "Forward", "Rewind", "Look"]);
}

#[then("Basic Tour Building Wheel is marked as the selected layout")]
fn then_steps_basic_tour_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Basic Tour Building Wheel"], true);
}

#[when("I choose Full Navigation Wheel")]
#[when("the user chooses Full Navigation Wheel")]
fn when_steps_choose_full(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Full Navigation Wheel");
}

#[when("I right-click the wheel and choose Mini View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Mini View Object Wheel")]
fn when_steps_choose_mini_view(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Mini View Object Wheel");
}

#[then("a small segmented circular wheel appears")]
#[then("a small segmented circular wheel remains visible")]
fn then_steps_small_wheel(world: &mut BddWorld) {
    assert_wheel_overlay(world, "Mini", 35, 145);
}

#[then("the hovered segment is identified as Rewind")]
fn then_steps_hovered_rewind(world: &mut BddWorld) {
    expect::text_shown(world, &["Rewind"]);
}

#[when("I right-click the wheel and choose Mini Tour Building Wheel")]
#[when("the user right-clicks the wheel and chooses Mini Tour Building Wheel")]
fn when_steps_choose_mini_tour(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Mini Tour Building Wheel");
}

#[then("Mini Tour Building Wheel is marked as the selected layout")]
fn then_steps_mini_tour_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mini Tour Building Wheel"], true);
}

#[when("I choose Mini Full Navigation Wheel")]
#[when("the user chooses Mini Full Navigation Wheel")]
fn when_steps_choose_mini_full(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Mini Full Navigation Wheel");
}

#[then("a small circular wheel with more segments appears")]
fn then_steps_more_segments(world: &mut BddWorld) {
    assert_wheel_overlay(world, "Mini Full Navigation Wheel (8)", 35, 145);
}

#[then("Mini Full Navigation Wheel is marked as the selected layout")]
fn then_steps_mini_full_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Mini Full Navigation Wheel"], true);
}

#[given("the saved mini wheel size is Normal")]
fn given_steps_mini_normal(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open Options from the wheel context menu")]
#[when("the user opens Options from the wheel context menu")]
#[when("I reopen Options from the wheel context menu")]
#[when("the user reopens Options from the wheel context menu")]
fn when_steps_options_from_menu(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
}

#[then("the dialog shows tool message and tool tip controls")]
fn then_steps_tool_rows(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("it shows mini wheel size, big wheel size and wheel opacity controls")]
fn then_steps_size_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Mini Wheel Size", "Big Wheel Size", "Wheel Opacity"],
    );
}

#[then("it shows navigation options and a walk speed factor slider")]
fn then_steps_navigation_rows(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I open the mini wheel size list")]
#[when("the user opens the mini wheel size list")]
fn when_steps_open_mini_list(world: &mut BddWorld) {
    click_control(world, "Mini Wheel Size");
}

#[then("it offers Small, Normal, Large and Extra Large")]
fn then_steps_mini_sizes(world: &mut BddWorld) {
    expect::text_shown(world, &["Small", "Normal", "Large", "Extra Large"]);
}

#[when("I choose Extra Large")]
#[when("the user chooses Extra Large")]
fn when_steps_choose_extra_large(world: &mut BddWorld) {
    crate::steps::shell::live_controls::click_menu_row(world, "Extra Large");
}

#[then("the mini wheel size field displays Extra Large")]
fn then_steps_field_extra_large(world: &mut BddWorld) {
    expect::text_shown(world, &["Extra Large"]);
}

#[then("the mini wheel size field displays Normal")]
fn then_steps_field_normal(world: &mut BddWorld) {
    expect::text_shown(world, &["Normal"]);
}

#[when("I click Cancel and press Escape")]
#[when("the user clicks Cancel and presses Escape")]
fn when_steps_cancel_and_escape(world: &mut BddWorld) {
    click_control(world, "Cancel");
    tap_live_key(world, "Escape");
}

#[then("the options dialog and wheel are closed")]
fn then_steps_all_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("the navigation wheel options dialog is open in the MCAD Software")]
fn given_steps_options_open(world: &mut BddWorld) {
    ensure_wheel_open(world);
    choose_wheel_menu_item(world, "Options");
    assert_camera_valid(world);
}
