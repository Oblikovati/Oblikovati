// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_02` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I click within the viewport")]
#[when("the user clicks within the viewport")]
fn when_steps_click_view(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.click_view");
}

#[then("a circular navigation wheel is visible over the model")]
fn then_steps_wheel_visible(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.wheel_visible");
}

#[then("the wheel offers Zoom, Orbit, Pan, Rewind, Center, Walk, Look and Up Down")]
fn then_steps_full_tools(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.full_tools");
}

#[when("I right-click the navigation wheel")]
#[when("the user right-clicks the navigation wheel")]
#[when("I right-click the wheel")]
#[when("the user right-clicks the wheel")]
fn when_steps_right_click(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.right_click");
}

#[then("its menu marks Full Navigation Wheel as selected")]
fn then_steps_full_marked(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.full_marked");
}

#[then("the menu offers alternate mini and basic wheel layouts")]
fn then_steps_layouts_offered(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.layouts_offered");
}

#[then("the menu offers Go Home, Fit to Window, Restore Original Center, Options and Close Wheel")]
fn then_steps_menu_rows(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.menu_rows");
}

#[when("I choose Close Wheel")]
#[when("the user chooses Close Wheel")]
fn when_steps_close_wheel(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.close_wheel");
}

#[then("the wheel and its menu disappear")]
#[then("the wheel disappears")]
fn then_steps_wheel_gone(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.wheel_gone");
}

#[then("the model remains visible in the same apparent view")]
fn then_steps_same_view(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.same_view");
}

#[given("the full navigation wheel is open over a visible model in the MCAD Software")]
#[given("the full navigation wheel is open over a model in the MCAD Software")]
fn given_steps_wheel_open(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.wheel_open");
}

#[when("I right-click the wheel and choose Basic View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Basic View Object Wheel")]
fn when_steps_choose_basic_view(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_basic_view");
}

#[then("the wheel shows Center, Zoom, Rewind and Orbit controls")]
fn then_steps_basic_view_tools(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.basic_view_tools");
}

#[then("Basic View Object Wheel is marked as the selected layout")]
fn then_steps_basic_view_marked(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.basic_view_marked");
}

#[when("I choose Basic Tour Building Wheel")]
#[when("the user chooses Basic Tour Building Wheel")]
fn when_steps_choose_basic_tour(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_basic_tour");
}

#[then("the wheel shows Forward, Look, Rewind and Up Down controls")]
fn then_steps_basic_tour_tools(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.basic_tour_tools");
}

#[then("Basic Tour Building Wheel is marked as the selected layout")]
fn then_steps_basic_tour_marked(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.basic_tour_marked");
}

#[when("I choose Full Navigation Wheel")]
#[when("the user chooses Full Navigation Wheel")]
fn when_steps_choose_full(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_full");
}

#[when("I right-click the wheel and choose Mini View Object Wheel")]
#[when("the user right-clicks the wheel and chooses Mini View Object Wheel")]
fn when_steps_choose_mini_view(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_mini_view");
}

#[then("a small segmented circular wheel appears")]
#[then("a small segmented circular wheel remains visible")]
fn then_steps_small_wheel(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.small_wheel");
}

#[then("the hovered segment is identified as Rewind")]
fn then_steps_hovered_rewind(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.hovered_rewind");
}

#[when("I right-click the wheel and choose Mini Tour Building Wheel")]
#[when("the user right-clicks the wheel and chooses Mini Tour Building Wheel")]
fn when_steps_choose_mini_tour(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_mini_tour");
}

#[then("Mini Tour Building Wheel is marked as the selected layout")]
fn then_steps_mini_tour_marked(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.mini_tour_marked");
}

#[when("I choose Mini Full Navigation Wheel")]
#[when("the user chooses Mini Full Navigation Wheel")]
fn when_steps_choose_mini_full(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_mini_full");
}

#[then("a small circular wheel with more segments appears")]
fn then_steps_more_segments(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.more_segments");
}

#[then("Mini Full Navigation Wheel is marked as the selected layout")]
fn then_steps_mini_full_marked(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.mini_full_marked");
}

#[given("the saved mini wheel size is Normal")]
fn given_steps_mini_normal(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.mini_normal");
}

#[when("I open Options from the wheel context menu")]
#[when("the user opens Options from the wheel context menu")]
#[when("I reopen Options from the wheel context menu")]
#[when("the user reopens Options from the wheel context menu")]
fn when_steps_options_from_menu(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.options_from_menu");
}

#[then("the dialog shows tool message and tool tip controls")]
fn then_steps_tool_rows(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.tool_rows");
}

#[then("it shows mini wheel size, big wheel size and wheel opacity controls")]
fn then_steps_size_rows(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.size_rows");
}

#[then("it shows navigation options and a walk speed factor slider")]
fn then_steps_navigation_rows(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.navigation_rows");
}

#[when("I open the mini wheel size list")]
#[when("the user opens the mini wheel size list")]
fn when_steps_open_mini_list(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.open_mini_list");
}

#[then("it offers Small, Normal, Large and Extra Large")]
fn then_steps_mini_sizes(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.mini_sizes");
}

#[when("I choose Extra Large")]
#[when("the user chooses Extra Large")]
fn when_steps_choose_extra_large(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_extra_large");
}

#[then("the mini wheel size field displays Extra Large")]
fn then_steps_field_extra_large(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.field_extra_large");
}

#[then("OK is enabled")]
fn then_steps_ok_enabled(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.ok_enabled");
}

#[then("the mini wheel size field displays Normal")]
fn then_steps_field_normal(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.field_normal");
}

#[when("I click Cancel and press Escape")]
#[when("the user clicks Cancel and presses Escape")]
fn when_steps_cancel_and_escape(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.cancel_and_escape");
}

#[then("the options dialog and wheel are closed")]
fn then_steps_all_closed(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.all_closed");
}

#[given("the navigation wheel options dialog is open in the MCAD Software")]
fn given_steps_options_open(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.options_open");
}
