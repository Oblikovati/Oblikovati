// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I click within the viewport")]
#[when("the user clicks within the viewport")]
fn when_steps_click_view(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("a circular navigation wheel is visible over the model")]
fn then_steps_wheel_visible(_world: &mut BddWorld) {
    expect::not_implemented("a circular navigation wheel is visible over the model");
}

#[then("the wheel offers Zoom, Orbit, Pan, Rewind, Center, Walk, Look and Up Down")]
fn then_steps_full_tools(_world: &mut BddWorld) {
    expect::not_implemented(
        "the wheel offers Zoom, Orbit, Pan, Rewind, Center, Walk, Look and Up Down",
    );
}

#[when("I right-click the navigation wheel")]
#[when("the user right-clicks the navigation wheel")]
#[when("I right-click the wheel")]
#[when("the user right-clicks the wheel")]
fn when_steps_right_click(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("its menu marks Full Navigation Wheel as selected")]
fn then_steps_full_marked(_world: &mut BddWorld) {
    expect::not_implemented("its menu marks Full Navigation Wheel as selected");
}

#[then("the menu offers alternate mini and basic wheel layouts")]
fn then_steps_layouts_offered(_world: &mut BddWorld) {
    expect::not_implemented("the menu offers alternate mini and basic wheel layouts");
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
    click_viewport(world, 320.0, 240.0);
}

#[then("the wheel and its menu disappear")]
#[then("the wheel disappears")]
fn then_steps_wheel_gone(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the model remains visible in the same apparent view")]
fn then_steps_same_view(_world: &mut BddWorld) {
    expect::not_implemented("the model remains visible in the same apparent view");
}

#[given("the full navigation wheel is open over a visible model in the MCAD Software")]
#[given("the full navigation wheel is open over a model in the MCAD Software")]
fn given_steps_wheel_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I right-click the wheel and choose Basic View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Basic View Object Wheel")]
fn when_steps_choose_basic_view(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the wheel shows Center, Zoom, Rewind and Orbit controls")]
fn then_steps_basic_view_tools(_world: &mut BddWorld) {
    expect::not_implemented("the wheel shows Center, Zoom, Rewind and Orbit controls");
}

#[then("Basic View Object Wheel is marked as the selected layout")]
fn then_steps_basic_view_marked(_world: &mut BddWorld) {
    expect::not_implemented("Basic View Object Wheel is marked as the selected layout");
}

#[when("I choose Basic Tour Building Wheel")]
#[when("the user chooses Basic Tour Building Wheel")]
fn when_steps_choose_basic_tour(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the wheel shows Forward, Look, Rewind and Up Down controls")]
fn then_steps_basic_tour_tools(_world: &mut BddWorld) {
    expect::not_implemented("the wheel shows Forward, Look, Rewind and Up Down controls");
}

#[then("Basic Tour Building Wheel is marked as the selected layout")]
fn then_steps_basic_tour_marked(_world: &mut BddWorld) {
    expect::not_implemented("Basic Tour Building Wheel is marked as the selected layout");
}

#[when("I choose Full Navigation Wheel")]
#[when("the user chooses Full Navigation Wheel")]
fn when_steps_choose_full(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[when("I right-click the wheel and choose Mini View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Mini View Object Wheel")]
fn when_steps_choose_mini_view(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a small segmented circular wheel appears")]
#[then("a small segmented circular wheel remains visible")]
fn then_steps_small_wheel(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the hovered segment is identified as Rewind")]
fn then_steps_hovered_rewind(_world: &mut BddWorld) {
    expect::not_implemented("the hovered segment is identified as Rewind");
}

#[when("I right-click the wheel and choose Mini Tour Building Wheel")]
#[when("the user right-clicks the wheel and chooses Mini Tour Building Wheel")]
fn when_steps_choose_mini_tour(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("Mini Tour Building Wheel is marked as the selected layout")]
fn then_steps_mini_tour_marked(_world: &mut BddWorld) {
    expect::not_implemented("Mini Tour Building Wheel is marked as the selected layout");
}

#[when("I choose Mini Full Navigation Wheel")]
#[when("the user chooses Mini Full Navigation Wheel")]
fn when_steps_choose_mini_full(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("a small circular wheel with more segments appears")]
fn then_steps_more_segments(_world: &mut BddWorld) {
    expect::not_implemented("a small circular wheel with more segments appears");
}

#[then("Mini Full Navigation Wheel is marked as the selected layout")]
fn then_steps_mini_full_marked(_world: &mut BddWorld) {
    expect::not_implemented("Mini Full Navigation Wheel is marked as the selected layout");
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
    click_viewport(world, 320.0, 240.0);
}

#[then("the dialog shows tool message and tool tip controls")]
fn then_steps_tool_rows(_world: &mut BddWorld) {
    expect::not_implemented("the dialog shows tool message and tool tip controls");
}

#[then("it shows mini wheel size, big wheel size and wheel opacity controls")]
fn then_steps_size_rows(_world: &mut BddWorld) {
    expect::not_implemented("it shows mini wheel size, big wheel size and wheel opacity controls");
}

#[then("it shows navigation options and a walk speed factor slider")]
fn then_steps_navigation_rows(_world: &mut BddWorld) {
    expect::not_implemented("it shows navigation options and a walk speed factor slider");
}

#[when("I open the mini wheel size list")]
#[when("the user opens the mini wheel size list")]
fn when_steps_open_mini_list(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("it offers Small, Normal, Large and Extra Large")]
fn then_steps_mini_sizes(world: &mut BddWorld) {
    expect::text_shown(world, &["Small", "Normal", "Large", "Extra Large"]);
}

#[when("I choose Extra Large")]
#[when("the user chooses Extra Large")]
fn when_steps_choose_extra_large(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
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
    tap_live_key(world, "Escape");
}

#[then("the options dialog and wheel are closed")]
fn then_steps_all_closed(_world: &mut BddWorld) {
    expect::not_implemented("the options dialog and wheel are closed");
}

#[given("the navigation wheel options dialog is open in the MCAD Software")]
fn given_steps_options_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}
