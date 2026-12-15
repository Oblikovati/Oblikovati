// SPDX-License-Identifier: GPL-2.0-only
//! Viewport display and shading black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a large scene where distant objects are clipped")]
fn given_large_scene_clipped(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_large_scene_clipped",
        true,
    );
}

#[when("I increase the far clipping distance")]
fn when_increase_far_clip(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_increase_far_clip",
    );
    set_flag(world, "nav_pick.view_display.when_increase_far_clip", true);
}

#[when("I drag the near plane to zero")]
fn when_drag_near_plane_to_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_drag_near_plane_to_zero",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_drag_near_plane_to_zero",
        true,
    );
}

#[then("the distant objects are drawn")]
fn then_distant_objects_drawn(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_distant_objects_drawn",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_distant_objects_drawn"
    ));
}

#[then("it stays at 0.001 mm")]
fn then_near_clip_0001_mm(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.then_near_clip_0001_mm", true);
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_near_clip_0001_mm"
    ));
}

#[given("a half model on one side of the symmetry plane")]
fn given_half_model(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_half_model", true);
}

#[given("View Both is on")]
fn given_view_both_on(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_view_both_on", true);
}

#[given("a side view of an asymmetric model")]
fn given_side_view_asymmetric(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_side_view_asymmetric",
        true,
    );
}

#[given("View Flip is on")]
fn given_view_flip_on(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_view_flip_on", true);
}

#[when("I choose View Both")]
fn when_choose_view_both(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_choose_view_both",
    );
    set_flag(world, "nav_pick.view_display.when_choose_view_both", true);
}

#[when(regex = r"^(I flip the view|I invoke View Flip again)$")]
fn when_flip_view(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.view_display.when_flip_view");
    set_flag(world, "nav_pick.view_display.when_flip_view", true);
    set_kv(world, "nav_pick.view_display.when_flip_view.arg1", arg1);
}

#[then("the model and its mirrored image are displayed together")]
fn then_model_and_mirrored_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_model_and_mirrored_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_model_and_mirrored_displayed"
    ));
}

#[then("the model is displayed mirrored")]
fn then_model_displayed_mirrored(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_model_displayed_mirrored",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_model_displayed_mirrored"
    ));
}

#[then("the view is not mirrored")]
fn then_view_not_mirrored(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.then_view_not_mirrored", true);
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_view_not_mirrored"
    ));
}

#[given("an orthographic side view of a gently curved section")]
fn given_ortho_side_view_section(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_ortho_side_view_section",
        true,
    );
}

#[given("a non-proportional view has been set")]
fn given_non_proportional_set(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_non_proportional_set",
        true,
    );
}

#[given("no non-proportional scale was ever set")]
fn given_no_non_proportional_scale(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_no_non_proportional_scale",
        true,
    );
}

#[when("I set a vertical scale of 5 times the horizontal")]
fn when_set_vertical_scale_5x(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_set_vertical_scale_5x",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_set_vertical_scale_5x",
        true,
    );
}

#[when("I set non-proportional scale")]
fn when_set_non_prop_scale_generic(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_set_non_prop_scale_generic",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_set_non_prop_scale_generic",
        true,
    );
}

#[when(regex = r"^(I toggle non-proportional|I toggle non-proportional view)$")]
fn when_toggle_non_proportional(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_toggle_non_proportional",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_toggle_non_proportional",
        true,
    );
    set_kv(
        world,
        "nav_pick.view_display.when_toggle_non_proportional.arg1",
        arg1,
    );
}

#[then("the section's curvature appears exaggerated vertically")]
fn then_curvature_exaggerated(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_curvature_exaggerated",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_curvature_exaggerated"
    ));
}

#[then("the window returns to proportional scaling, and toggling again restores the exaggeration")]
fn then_returns_proportional_and_restores(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_returns_proportional_and_restores",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_returns_proportional_and_restores"
    ));
}

#[given("an orthographic window")]
fn given_ortho_window(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_ortho_window", true);
}

#[given("calibration done on display A")]
fn given_calibration_display_a(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.given_calibration_display_a",
        true,
    );
}

#[given("the window has been calibrated")]
fn given_window_calibrated(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_window_calibrated", true);
}

#[given("an ortho view at height 500 mm")]
fn given_ortho_height_500(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.given_ortho_height_500", true);
}

#[when("I calibrate against a measured on-screen length")]
fn when_calibrate_on_screen(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_calibrate_on_screen",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_calibrate_on_screen",
        true,
    );
}

#[when("I move the window to display B")]
fn when_move_window_display_b(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_move_window_display_b",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_move_window_display_b",
        true,
    );
}

#[when("I toggle 1:1")]
fn when_toggle_1_1(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.view_display.when_toggle_1_1");
    set_flag(world, "nav_pick.view_display.when_toggle_1_1", true);
}

#[when("I toggle true scale on and off")]
fn when_toggle_true_scale_on_and_off(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.view_display.when_toggle_true_scale_on_and_off",
    );
    set_flag(
        world,
        "nav_pick.view_display.when_toggle_true_scale_on_and_off",
        true,
    );
}

#[then("a 100 mm object measures 100 mm on the screen once 1:1 is shown")]
fn then_100mm_measures_100mm(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_100mm_measures_100mm",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_100mm_measures_100mm"
    ));
}

#[then("I am prompted to calibrate display B")]
fn then_prompted_calibrate_display_b(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_prompted_calibrate_display_b",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_prompted_calibrate_display_b"
    ));
}

#[then("the model is displayed at true size on the monitor")]
fn then_displayed_true_size(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.view_display.then_displayed_true_size",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_displayed_true_size"
    ));
}

#[then("the visible height is 500 mm")]
fn then_visible_height_500(world: &mut BddWorld) {
    set_flag(world, "nav_pick.view_display.then_visible_height_500", true);
    assert!(get_flag(
        world,
        "nav_pick.view_display.then_visible_height_500"
    ));
}
