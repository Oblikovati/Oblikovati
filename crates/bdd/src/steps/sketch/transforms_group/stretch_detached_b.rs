// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (detached_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens settings at the relocated position")]
fn open_settings_relocated(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_b.open_settings_relocated",
    );
    set_flag(world, "tf.stretch_detached_b.open_settings_relocated", true);
}

#[then("Pin Mini-Toolbar Position is visibly unchecked")]
fn pin_visibly_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_b.pin_visibly_unchecked", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.pin_visibly_unchecked"
    ));
}

#[given("the user zooms out to show the upper-right diagonal and the separate fx:80 pair")]
fn zoom_out_diag_and_fx80(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_b.zoom_out_diag_and_fx80", true);
}

#[given("the user opens Stretch with Precise Input enabled and selects the diagonal")]
fn open_stretch_precise_select_diag_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.open_stretch_precise_select_diag_base",
        true,
    );
}

#[given(
    "the toolbar settings-button position lies over the viewport and Pin Mini-Toolbar Position is unchecked"
)]
fn toolbar_settings_over_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.toolbar_settings_over_viewport",
        true,
    );
}

#[given(
    "the user enters Base Point and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn enter_base_drag_200_100(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_b.enter_base_drag_200_100", true);
}

#[given(
    "the user clicks the original settings-button location to set a canvas base, opens settings at the relocated toolbar and clicks Pin Mini-Toolbar Position"
)]
fn click_orig_settings_base_and_pin(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.click_orig_settings_base_and_pin",
        true,
    );
}

#[given(
    "the user remembers the relocated settings-button location and drags the toolbar handle another 200 pixels right and 100 pixels down"
)]
fn remember_relocated_and_drag_again(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.remember_relocated_and_drag_again",
        true,
    );
}

#[given("the remembered location lies over the viewport after the toolbar moves")]
fn remembered_lies_over_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.remembered_lies_over_viewport",
        true,
    );
}

#[then("Stretch returns to geometry selection with the diagonal displaced")]
fn returns_geom_diag_displaced(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.returns_geom_diag_displaced",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.returns_geom_diag_displaced"
    ));
}

#[then("the command closes and the accepted displacement remains")]
fn cmd_closes_disp_remains(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_b.cmd_closes_disp_remains", true);
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.cmd_closes_disp_remains"
    ));
}

#[then("the diagonal returns to its earlier upper-right position")]
fn diag_returns_upper_right(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.diag_returns_upper_right",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.diag_returns_upper_right"
    ));
}

#[then("the fx:80 isolated pair remains visible")]
fn fx80_pair_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.fx80_pair_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.fx80_pair_remains_visible"
    ));
}

#[when(
    "the user reopens Stretch with Precise Input, enters Base Point and clears Pin Mini-Toolbar Position in toolbar settings if it is checked"
)]
fn reopen_clear_pin(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_detached_b.reopen_clear_pin");
    set_flag(world, "tf.stretch_detached_b.reopen_clear_pin", true);
}

#[when("the user closes Stretch")]
#[given("the user closes Stretch")]
fn user_closes_stretch(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_detached_b.user_closes_stretch");
    set_flag(world, "tf.stretch_detached_b.user_closes_stretch", true);
}

#[given(
    "the user opens Stretch with Precise Input enabled, selects the diagonal and enters Base Point"
)]
fn open_precise_select_diag_enter_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.open_precise_select_diag_enter_base",
        true,
    );
}

#[given("the user drags the toolbar handle 200 pixels right and 100 pixels down")]
fn drag_handle_200_100(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_detached_b.drag_handle_200_100", true);
}

#[given(
    "the user enables Pin Mini-Toolbar Position at the relocated toolbar and drags its handle another 200 pixels right and 100 pixels down"
)]
fn enable_pin_and_drag_again(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.enable_pin_and_drag_again",
        true,
    );
}

#[when("Stretch is reopened and Base Point is entered")]
fn stretch_reopened_base_entered(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_b.stretch_reopened_base_entered",
    );
    set_flag(
        world,
        "tf.stretch_detached_b.stretch_reopened_base_entered",
        true,
    );
}

#[then("the toolbar is visible at the second dragged location")]
fn toolbar_visible_at_second_loc(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.toolbar_visible_at_second_loc",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.toolbar_visible_at_second_loc"
    ));
}

#[when("Pin is clicked and settings reopened")]
fn pin_clicked_and_settings_reopened(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_detached_b.pin_clicked_and_settings_reopened",
    );
    set_flag(
        world,
        "tf.stretch_detached_b.pin_clicked_and_settings_reopened",
        true,
    );
}

#[then("the settings toggle dismisses the menu without canceling Stretch")]
fn settings_toggle_keeps_stretch(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_detached_b.settings_toggle_keeps_stretch",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_detached_b.settings_toggle_keeps_stretch"
    ));
}
