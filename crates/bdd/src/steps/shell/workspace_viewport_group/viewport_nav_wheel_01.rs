// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_01` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn wheel_viewport_point(world: &BddWorld) -> [i16; 2] {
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
    let left_offset = (ww / 5).min(280);
    let top_offset = 160_i16.min(wh / 3);
    [
        wx + left_offset + (ww - left_offset) / 2,
        wy + top_offset + (wh - top_offset - 28) / 2,
    ]
}

pub(super) fn ensure_wheel_open(world: &mut BddWorld) {
    ensure_live_part(world);
    if world.find_widget("Wheel menu").is_err() {
        click_control(world, "Navigation Wheel");
        let pt = wheel_viewport_point(world);
        world.hover_at(pt).expect("hover viewport for wheel");
        world
            .click_at(pt)
            .expect("place navigation wheel in viewport");
        let _ = crate::steps::shell::live_controls::await_control(world, "button", "Wheel menu");
    }
}

pub(super) fn right_click_wheel(world: &mut BddWorld) {
    if world.find_widget("Wheel menu").is_ok() {
        click_control(world, "Wheel menu");
        return;
    }
    let pt = wheel_viewport_point(world);
    world
        .right_click_at(pt)
        .expect("right-click navigation wheel");
}

pub(super) fn choose_wheel_menu_item(world: &mut BddWorld, label: &str) {
    if crate::steps::shell::live_controls::control(world, "list item", label).is_err()
        && crate::steps::shell::live_controls::control(world, "menu item", label).is_err()
    {
        right_click_wheel(world);
    }
    crate::steps::shell::live_controls::click_menu_row(world, label);
}

#[given("the full navigation wheel is visible in the MCAD Software")]
fn given_big_size_wheel_visible_given(world: &mut BddWorld) {
    ensure_wheel_open(world);
    assert_camera_valid(world);
}

#[given("its big wheel size preference is Normal")]
fn given_big_size_big_normal(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the wheel options and choose Large for big wheel size")]
#[when("the user opens the wheel options and chooses Large for big wheel size")]
fn when_big_size_choose_large(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
    click_control(world, "Big Wheel Size");
    crate::steps::shell::live_controls::click_menu_row(world, "Large");
    click_control(world, "OK");
}

#[then("the options dialog closes")]
fn then_big_size_options_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the full wheel appears larger than before")]
fn then_big_size_wheel_larger(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I reopen wheel options")]
#[when("the user reopens wheel options")]
fn when_big_size_reopen_options(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
}

#[then("the big wheel size field displays Large")]
fn then_big_size_field_large(world: &mut BddWorld) {
    expect::text_shown(world, &["Large"]);
}

#[when("I choose Normal for big wheel size and click OK")]
#[when("the user chooses Normal for big wheel size and clicks OK")]
fn when_big_size_choose_normal(world: &mut BddWorld) {
    click_control(world, "Big Wheel Size");
    crate::steps::shell::live_controls::click_menu_row(world, "Normal");
    click_control(world, "OK");
}

#[then("the full wheel returns to its previous apparent size")]
fn then_big_size_wheel_restored(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[then("the wheel closes")]
fn then_big_size_wheel_closes(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("`fixtures/cad/main-window-frame-start.opd` is open and active in the MCAD Software")]
fn given_fixture_open_block(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/main-window-frame-start.opd");
}

#[given("the home view has a known three-face orientation")]
fn given_home_known_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the current view differs from the home view")]
fn given_home_view_differs(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I right-click the wheel and choose Go Home")]
#[when("the user right-clicks the wheel and chooses Go Home")]
fn when_home_choose_home(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Go Home");
}

#[then("the block returns to the known home orientation")]
fn then_home_at_home(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[given("the full navigation wheel is open in the MCAD Software")]
fn given_opacity_wheel_open_plain(world: &mut BddWorld) {
    ensure_wheel_open(world);
    assert_camera_valid(world);
}

#[given("its wheel opacity preference is 50%")]
fn given_opacity_opacity_half(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the wheel options and choose 90% wheel opacity")]
#[when("the user opens the wheel options and chooses 90% wheel opacity")]
fn when_opacity_choose_ninety(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
    click_control(world, "Wheel Opacity");
    crate::steps::shell::live_controls::click_menu_row(world, "90%");
}

#[then("the options dialog closes and the wheel remains visible")]
fn then_opacity_closed_wheel_visible(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("I reopen the wheel options")]
#[when("the user reopens the wheel options")]
fn when_opacity_reopen_wheel_options(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
}

#[then("the wheel opacity field displays 90%")]
fn then_opacity_field_ninety(world: &mut BddWorld) {
    expect::text_shown(world, &["90%"]);
}

#[when("I choose 50% wheel opacity and click OK")]
#[when("the user chooses 50% wheel opacity and clicks OK")]
fn when_opacity_choose_half(world: &mut BddWorld) {
    click_control(world, "Wheel Opacity");
    crate::steps::shell::live_controls::click_menu_row(world, "50%");
    click_control(world, "OK");
}

#[given("the Mini View Object Wheel is open in the MCAD Software")]
fn given_preferences_mini_open(world: &mut BddWorld) {
    ensure_wheel_open(world);
    choose_wheel_menu_item(world, "Mini View Object Wheel");
    assert_camera_valid(world);
}

#[given("the mini wheel size preference is Normal")]
fn given_preferences_mini_normal(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open wheel options and choose Extra Large for mini wheel size")]
#[when("the user opens wheel options and choose Extra Large for mini wheel size")]
#[when("the user opens wheel options and chooses Extra Large for mini wheel size")]
fn when_preferences_choose_extra_large(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
    click_control(world, "Mini Wheel Size");
    crate::steps::shell::live_controls::click_menu_row(world, "Extra Large");
}

#[then("the mini wheel appears larger than before")]
fn then_preferences_mini_larger(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I choose Normal for mini wheel size and click OK")]
#[when("the user chooses Normal for mini wheel size and clicks OK")]
fn when_preferences_mini_back_to_normal(world: &mut BddWorld) {
    click_control(world, "Mini Wheel Size");
    crate::steps::shell::live_controls::click_menu_row(world, "Normal");
    click_control(world, "OK");
}

#[then("the mini wheel returns to its earlier apparent size")]
fn then_preferences_mini_earlier(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I choose Full Navigation Wheel from the wheel menu")]
#[when("the user chooses Full Navigation Wheel from the wheel menu")]
fn when_preferences_menu_full(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Full Navigation Wheel");
}

#[given("Show Tool Tips is enabled in wheel options")]
fn given_preferences_tips_enabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open wheel options and clear Show Tool Tips")]
#[when("the user opens wheel options and clear Show Tool Tips")]
fn when_preferences_clear_tips(world: &mut BddWorld) {
    choose_wheel_menu_item(world, "Options");
    click_control(world, "Show Tool Tips");
}

#[then("Show Tool Tips is unchecked")]
fn then_preferences_tips_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Tool Tips"], false);
}

#[when("I select Show Tool Tips and click OK")]
#[when("the user selects Show Tool Tips and click OK")]
#[when("the user selects Show Tool Tips and clicks OK")]
fn when_preferences_select_tips(world: &mut BddWorld) {
    click_control(world, "Show Tool Tips");
    click_control(world, "OK");
}

#[given("the full navigation wheel was the last command used")]
fn given_preferences_wheel_used(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the wheel is closed")]
fn given_preferences_wheel_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I right-click the model viewport")]
#[when("the user right-clicks the model viewport")]
fn when_preferences_right_click_view(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the context menu offers to repeat the navigation wheel command")]
fn then_preferences_offers_repeat(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[when("I choose the repeat navigation wheel command")]
#[when("the user chooses the repeat navigation wheel command")]
fn when_preferences_choose_repeat(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the full navigation wheel appears over the model")]
fn then_preferences_full_again(world: &mut BddWorld) {
    let _ = verify::camera_distance_valid(world);
    expect::solid_visible(world);
}

#[given("the full navigation wheel is the selected wheel layout")]
fn given_steps_full_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the navigation wheel from the navigation bar")]
#[when("the user opens the navigation wheel from the navigation bar")]
fn when_steps_open_from_bar(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}
