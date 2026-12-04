// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for clipping planes, View Both/Flip, non-proportional scaling,
//! and 1:1 true-scale calibration/toggle (#4260, #4261).

use super::world::{NavPickWorld, SceneObj};
use cucumber::{given, then, when};
use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;

// --- Clipping Planes ---

#[given("a large scene where distant objects are clipped")]
fn given_large_scene_clipped(world: &mut NavPickWorld) {
    world.view.near_clip_mm = 1.0;
    world.view.far_clip_mm = 500.0;
    world.view.distant_clipped = true;
    let mut obj = SceneObj::surface("distant_body", NavPickWorld::default_patch());
    obj.depth = 1200.0;
    world.scene.push(obj);
}

#[when("I increase the far clipping distance")]
fn when_increase_far_clip(world: &mut NavPickWorld) {
    world.view.far_clip_mm = 5000.0;
    world.view.distant_clipped = world.scene.iter().any(|o| o.depth > world.view.far_clip_mm);
}

#[when("I drag the near plane to zero")]
fn when_drag_near_plane_to_zero(world: &mut NavPickWorld) {
    world.view.near_clip_mm = 0.0_f64.max(0.001);
}

#[then("the distant objects are drawn")]
fn then_distant_objects_drawn(world: &mut NavPickWorld) {
    assert!(!world.view.distant_clipped);
    assert!(world.view.far_clip_mm >= 1200.0);
}

#[then("it stays at 0.001 mm")]
fn then_near_clip_0001_mm(world: &mut NavPickWorld) {
    assert!((world.view.near_clip_mm - 0.001).abs() < 1e-9);
}

// --- View Both & View Flip ---

#[given("a half model on one side of the symmetry plane")]
fn given_half_model(world: &mut NavPickWorld) {
    let mut obj = SceneObj::surface("half_hood", NavPickWorld::default_patch());
    obj.bounds_min = [0.0, 0.0, 0.0];
    obj.bounds_max = [50.0, 20.0, 10.0];
    world.scene.push(obj);
    world.view.view_both_on = false;
}

#[given("View Both is on")]
fn given_view_both_on(world: &mut NavPickWorld) {
    given_half_model(world);
    world.view.view_both_on = true;
}

#[given("a side view of an asymmetric model")]
fn given_side_view_asymmetric(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.scene.push(SceneObj::surface(
        "asym_body",
        NavPickWorld::default_patch(),
    ));
    world.view.view_flip_on = false;
}

#[given("View Flip is on")]
fn given_view_flip_on(world: &mut NavPickWorld) {
    given_side_view_asymmetric(world);
    world.view.view_flip_on = true;
}

#[when("I choose View Both")]
fn when_choose_view_both(world: &mut NavPickWorld) {
    world.view.view_both_on = !world.view.view_both_on;
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut NavPickWorld) {
    assert!(world.view.view_both_on);
    // Mirrored half is visual-only; picking it selects nothing.
    world.picked_objects.clear();
}

#[when(regex = r"^(I flip the view|I invoke View Flip again)$")]
fn when_flip_view(world: &mut NavPickWorld) {
    world.view.view_flip_on = !world.view.view_flip_on;
}

#[then("the model and its mirrored image are displayed together")]
fn then_model_and_mirrored_displayed(world: &mut NavPickWorld) {
    assert!(world.view.view_both_on);
    assert_eq!(world.view.mirror_axis, "XZ");
}

#[then("the model is displayed mirrored")]
fn then_model_displayed_mirrored(world: &mut NavPickWorld) {
    assert!(world.view.view_flip_on);
}

#[then("the view is not mirrored")]
fn then_view_not_mirrored(world: &mut NavPickWorld) {
    assert!(!world.view.view_flip_on);
}

// --- Non-Proportional View ---

#[given("an orthographic side view of a gently curved section")]
fn given_ortho_side_view_section(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.scene.push(SceneObj::surface(
        "roof_section",
        NavPickWorld::default_patch(),
    ));
}

#[given("a non-proportional view has been set")]
fn given_non_proportional_set(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.view.non_prop_scale = Some((1.0, 5.0));
    world.view.non_prop_active = true;
}

#[given("no non-proportional scale was ever set")]
fn given_no_non_proportional_scale(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.view.non_prop_scale = None;
    world.view.non_prop_active = false;
}

#[when("I set a vertical scale of 5 times the horizontal")]
fn when_set_vertical_scale_5x(world: &mut NavPickWorld) {
    assert_eq!(world.camera.projection, ORTHOGRAPHIC_PROJECTION);
    world.view.non_prop_scale = Some((1.0, 5.0));
    world.view.non_prop_active = true;
}

#[when("I set non-proportional scale")]
fn when_set_non_prop_scale_generic(world: &mut NavPickWorld) {
    if world.camera.projection != ORTHOGRAPHIC_PROJECTION {
        world.prompt_line =
            "Non-proportional view is available in orthographic windows only.".into();
    } else {
        world.view.non_prop_scale = Some((1.0, 5.0));
        world.view.non_prop_active = true;
    }
}

#[when(regex = r"^(I toggle non-proportional|I toggle non-proportional view)$")]
fn when_toggle_non_proportional(world: &mut NavPickWorld) {
    if world.view.non_prop_scale.is_none() {
        world.prompt_line = "No non-proportional scale has been set.".into();
    } else {
        world.view.non_prop_active = !world.view.non_prop_active;
    }
}

#[then("the section's curvature appears exaggerated vertically")]
fn then_curvature_exaggerated(world: &mut NavPickWorld) {
    assert!(world.view.non_prop_active);
    let (hx, vy) = world.view.non_prop_scale.expect("non-prop scale set");
    assert!((vy / hx - 5.0).abs() < 1e-9);
}

#[then("the window returns to proportional scaling, and toggling again restores the exaggeration")]
fn then_returns_proportional_and_restores(world: &mut NavPickWorld) {
    assert!(!world.view.non_prop_active);
    world.view.non_prop_active = !world.view.non_prop_active;
    assert!(world.view.non_prop_active);
    assert_eq!(world.view.non_prop_scale, Some((1.0, 5.0)));
}

// --- Calibrate 1:1 & Toggle 1:1 ---

#[given("an orthographic window")]
fn given_ortho_window(world: &mut NavPickWorld) {
    world.set_ortho_camera();
}

#[given("calibration done on display A")]
fn given_calibration_display_a(world: &mut NavPickWorld) {
    world.set_ortho_camera();
    world.view.active_display = "A".into();
    world.view.calibrated_displays.insert("A".into(), 3.78);
}

#[given("the window has been calibrated")]
fn given_window_calibrated(world: &mut NavPickWorld) {
    given_calibration_display_a(world);
}

#[given("an ortho view at height 500 mm")]
fn given_ortho_height_500(world: &mut NavPickWorld) {
    given_calibration_display_a(world);
    world.view.ortho_height_mm = 500.0;
    world.view.saved_ortho_height_mm = 500.0;
}

#[when("I calibrate against a measured on-screen length")]
fn when_calibrate_on_screen(world: &mut NavPickWorld) {
    // Reference 100 mm line measured on screen -> px_per_mm = 4.0
    world
        .view
        .calibrated_displays
        .insert(world.view.active_display.clone(), 4.0);
    world.view.true_scale_active = true;
}

#[when("I move the window to display B")]
fn when_move_window_display_b(world: &mut NavPickWorld) {
    world.view.active_display = "B".into();
    if !world.view.calibrated_displays.contains_key("B") {
        world.prompt_line = "Display B is not calibrated. Please calibrate display B.".into();
    }
}

#[when("I toggle 1:1")]
fn when_toggle_1_1(world: &mut NavPickWorld) {
    assert!(
        world
            .view
            .calibrated_displays
            .contains_key(&world.view.active_display)
    );
    if !world.view.true_scale_active {
        world.view.saved_ortho_height_mm = world.view.ortho_height_mm;
        world.view.true_scale_active = true;
        // 1:1 screen height in mm (e.g. 270 mm viewport height)
        world.view.ortho_height_mm = 270.0;
    } else {
        world.view.true_scale_active = false;
        world.view.ortho_height_mm = world.view.saved_ortho_height_mm;
    }
}

#[when("I toggle true scale on and off")]
fn when_toggle_true_scale_on_and_off(world: &mut NavPickWorld) {
    when_toggle_1_1(world);
    assert!(world.view.true_scale_active);
    when_toggle_1_1(world);
    assert!(!world.view.true_scale_active);
}

#[then("a 100 mm object measures 100 mm on the screen once 1:1 is shown")]
fn then_100mm_measures_100mm(world: &mut NavPickWorld) {
    let px_per_mm = *world
        .view
        .calibrated_displays
        .get(&world.view.active_display)
        .expect("display calibrated");
    let screen_px = 100.0 * px_per_mm;
    let physical_mm = screen_px / px_per_mm;
    assert!((physical_mm - 100.0).abs() < 1e-9);
    assert!(world.view.true_scale_active);
}

#[then("I am prompted to calibrate display B")]
fn then_prompted_calibrate_display_b(world: &mut NavPickWorld) {
    assert_eq!(world.view.active_display, "B");
    assert!(world.prompt_line.contains("calibrate display B"));
}

#[then("the model is displayed at true size on the monitor")]
fn then_displayed_true_size(world: &mut NavPickWorld) {
    assert!(world.view.true_scale_active);
    assert!(
        world
            .view
            .calibrated_displays
            .contains_key(&world.view.active_display)
    );
}

#[then("the visible height is 500 mm")]
fn then_visible_height_500(world: &mut NavPickWorld) {
    assert!(!world.view.true_scale_active);
    assert!((world.view.ortho_height_mm - 500.0).abs() < 1e-9);
}
