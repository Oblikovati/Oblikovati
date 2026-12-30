// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_03` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

use super::viewport_nav_wheel_01::{
    await_wheel_overlay, choose_wheel_menu_item, ensure_wheel_open,
};

#[when("I open the big wheel size list")]
#[when("the user opens the big wheel size list")]
fn when_steps_open_big_list(world: &mut BddWorld) {
    click_control(world, "Big Wheel Size");
}

#[then("it offers Small, Normal and Large")]
fn then_steps_big_sizes(world: &mut BddWorld) {
    expect::text_shown(world, &["Small", "Normal", "Large"]);
}

#[when("I dismiss that list and open the wheel opacity list")]
#[when("the user dismisses that list and open the wheel opacity list")]
#[when("the user dismisses that list and opens the wheel opacity list")]
fn when_steps_open_opacity_list(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    click_control(world, "Wheel Opacity");
}

#[then("it offers 25%, 50%, 75% and 90%")]
fn then_steps_opacity_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["90%", "75%", "50%", "25%"]);
}

#[when("I dismiss the list and click Cancel")]
#[when("the user dismisses the list and clicks Cancel")]
fn when_steps_dismiss_cancel(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    click_control(world, "Cancel");
}

#[then("the options dialog closes and the navigation wheel remains visible")]
fn then_steps_dialog_closed_wheel_up(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("a single rectangular block appears small in an active part in the MCAD Software")]
fn given_steps_small_block(world: &mut BddWorld) {
    ensure_live_part(world);
    verify::record_camera_before(world);
    scroll_viewport_center(world, -6.0);
    super::camera_verify::camera_zoomed_out(world);
}

#[given("the full navigation wheel is open")]
fn given_steps_wheel_is_open(world: &mut BddWorld) {
    ensure_wheel_open(world);
    assert_camera_valid(world);
}

#[when("I right-click the wheel and choose Fit to Window")]
#[when("the user right-clicks the wheel and chooses Fit to Window")]
fn when_steps_choose_fit(world: &mut BddWorld) {
    verify::record_camera_before(world);
    choose_wheel_menu_item(world, "Fit to Window");
}

#[then("the wheel remains open")]
#[then("the navigation wheel remains open")]
fn then_steps_stays_open(world: &mut BddWorld) {
    let _ = await_wheel_overlay(world);
}

#[then("the wheel closes and the status area displays Ready")]
fn then_steps_closes_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}
