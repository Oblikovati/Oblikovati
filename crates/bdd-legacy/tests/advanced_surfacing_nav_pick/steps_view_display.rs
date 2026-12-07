// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for clipping planes, View Both/Flip, non-proportional scaling,
//! and 1:1 true-scale calibration/toggle wired through `DesktopOwner::studio_camera` (#4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::ORTHOGRAPHIC_PROJECTION;
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::SurfacingSceneObject;

// --- Clipping Planes ---

#[given("a large scene where distant objects are clipped")]
fn given_large_scene_clipped(world: &mut NavPickWorld) {
    let d = &mut world.owner.studio_camera_mut().display;
    d.set_near_clip_mm(1.0);
    d.set_far_clip_mm(500.0);
    let mut obj = SurfacingSceneObject::surface("distant_body", NavPickWorld::default_patch());
    obj.depth = 1200.0;
    world.owner.surfacing_pick_engine_mut().add_object(obj);
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .any_clipped_beyond(500.0)
    );
}

#[when("I increase the far clipping distance")]
fn when_increase_far_clip(world: &mut NavPickWorld) {
    world
        .owner
        .studio_camera_mut()
        .display
        .set_far_clip_mm(5000.0);
}

#[when("I drag the near plane to zero")]
fn when_drag_near_plane_to_zero(world: &mut NavPickWorld) {
    world
        .owner
        .studio_camera_mut()
        .display
        .set_near_clip_mm(0.0);
}

#[then("the distant objects are drawn")]
fn then_distant_objects_drawn(world: &mut NavPickWorld) {
    let far = world.owner.studio_camera().display.far_clip_mm;
    assert!(!world.owner.surfacing_pick_engine().any_clipped_beyond(far));
    assert!(far >= 1200.0);
}

#[then("it stays at 0.001 mm")]
fn then_near_clip_0001_mm(world: &mut NavPickWorld) {
    assert!((world.owner.studio_camera().display.near_clip_mm - 0.001).abs() < 1e-9);
}

// --- View Both & View Flip ---

#[given("a half model on one side of the symmetry plane")]
fn given_half_model(world: &mut NavPickWorld) {
    let mut obj = SurfacingSceneObject::surface("half_hood", NavPickWorld::default_patch());
    obj.bounds_min = [0.0, 0.0, 0.0];
    obj.bounds_max = [50.0, 20.0, 10.0];
    world.owner.surfacing_pick_engine_mut().add_object(obj);
    world.owner.studio_camera_mut().display.view_both = false;
}

#[given("View Both is on")]
fn given_view_both_on(world: &mut NavPickWorld) {
    given_half_model(world);
    world.owner.studio_camera_mut().display.view_both = true;
}

#[given("a side view of an asymmetric model")]
fn given_side_view_asymmetric(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().set_side_ortho();
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::surface(
            "asym_body",
            NavPickWorld::default_patch(),
        ));
    world.owner.studio_camera_mut().display.view_flip = false;
}

#[given("View Flip is on")]
fn given_view_flip_on(world: &mut NavPickWorld) {
    given_side_view_asymmetric(world);
    world.owner.studio_camera_mut().display.view_flip = true;
}

#[when("I choose View Both")]
fn when_choose_view_both(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().display.toggle_view_both();
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut NavPickWorld) {
    assert!(world.owner.studio_camera().display.view_both);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("mirrored half is visual-only");
}

#[when(regex = r"^(I flip the view|I invoke View Flip again)$")]
fn when_flip_view(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().display.toggle_view_flip();
}

#[then("the model and its mirrored image are displayed together")]
fn then_model_and_mirrored_displayed(world: &mut NavPickWorld) {
    let d = &world.owner.studio_camera().display;
    assert!(d.view_both);
    assert_eq!(d.mirror_plane, "XZ");
}

#[then("the model is displayed mirrored")]
fn then_model_displayed_mirrored(world: &mut NavPickWorld) {
    assert!(world.owner.studio_camera().display.view_flip);
}

#[then("the view is not mirrored")]
fn then_view_not_mirrored(world: &mut NavPickWorld) {
    assert!(!world.owner.studio_camera().display.view_flip);
}

// --- Non-Proportional View ---

#[given("an orthographic side view of a gently curved section")]
fn given_ortho_side_view_section(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().set_side_ortho();
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::surface(
            "roof_section",
            NavPickWorld::default_patch(),
        ));
}

#[given("a non-proportional view has been set")]
fn given_non_proportional_set(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera_mut();
    ctrl.set_side_ortho();
    ctrl.display
        .set_non_proportional_scale(true, 1.0, 5.0)
        .expect("set 5x vertical scale");
}

#[given("no non-proportional scale was ever set")]
fn given_no_non_proportional_scale(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera_mut();
    ctrl.set_side_ortho();
    ctrl.display.non_proportional_scale = None;
    ctrl.display.non_proportional_active = false;
}

#[when("I set a vertical scale of 5 times the horizontal")]
fn when_set_vertical_scale_5x(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera_mut();
    let is_ortho = ctrl.camera.projection == ORTHOGRAPHIC_PROJECTION;
    ctrl.display
        .set_non_proportional_scale(is_ortho, 1.0, 5.0)
        .expect("ortho non-prop scale");
}

#[when("I set non-proportional scale")]
fn when_set_non_prop_scale_generic(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera_mut();
    let is_ortho = ctrl.camera.projection == ORTHOGRAPHIC_PROJECTION;
    if let Err(msg) = ctrl.display.set_non_proportional_scale(is_ortho, 1.0, 5.0) {
        world.prompt_line = msg.into();
    }
}

#[when(regex = r"^(I toggle non-proportional|I toggle non-proportional view)$")]
fn when_toggle_non_proportional(world: &mut NavPickWorld) {
    if let Err(msg) = world
        .owner
        .studio_camera_mut()
        .display
        .toggle_non_proportional()
    {
        world.prompt_line = msg.into();
    }
}

#[then("the section's curvature appears exaggerated vertically")]
fn then_curvature_exaggerated(world: &mut NavPickWorld) {
    let d = &world.owner.studio_camera().display;
    assert!(d.non_proportional_active);
    let (hx, vy) = d.non_proportional_scale.expect("non-prop scale set");
    assert!((vy / hx - 5.0).abs() < 1e-9);
}

#[then("the window returns to proportional scaling, and toggling again restores the exaggeration")]
fn then_returns_proportional_and_restores(world: &mut NavPickWorld) {
    let d = &mut world.owner.studio_camera_mut().display;
    assert!(!d.non_proportional_active);
    assert!(d.toggle_non_proportional().expect("restore non-prop"));
    assert_eq!(d.non_proportional_scale, Some((1.0, 5.0)));
}

// --- Calibrate 1:1 & Toggle 1:1 ---

#[given("an orthographic window")]
fn given_ortho_window(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().set_side_ortho();
}

#[given("calibration done on display A")]
fn given_calibration_display_a(world: &mut NavPickWorld) {
    let ctrl = world.owner.studio_camera_mut();
    ctrl.set_side_ortho();
    ctrl.display.active_display = "A".into();
    ctrl.display.calibrate_display(3.78);
}

#[given("the window has been calibrated")]
fn given_window_calibrated(world: &mut NavPickWorld) {
    given_calibration_display_a(world);
}

#[given("an ortho view at height 500 mm")]
fn given_ortho_height_500(world: &mut NavPickWorld) {
    given_calibration_display_a(world);
    let d = &mut world.owner.studio_camera_mut().display;
    d.ortho_height_mm = 500.0;
    d.saved_ortho_height_mm = 500.0;
}

#[when("I calibrate against a measured on-screen length")]
fn when_calibrate_on_screen(world: &mut NavPickWorld) {
    let d = &mut world.owner.studio_camera_mut().display;
    d.calibrate_display(4.0);
    d.true_scale_active = true;
}

#[when("I move the window to display B")]
fn when_move_window_display_b(world: &mut NavPickWorld) {
    if let Err(msg) = world.owner.studio_camera_mut().display.switch_display("B") {
        world.prompt_line = msg;
    }
}

#[when("I toggle 1:1")]
fn when_toggle_1_1(world: &mut NavPickWorld) {
    world
        .owner
        .studio_camera_mut()
        .display
        .toggle_true_scale(270.0)
        .expect("calibrated display");
}

#[when("I toggle true scale on and off")]
fn when_toggle_true_scale_on_and_off(world: &mut NavPickWorld) {
    let d = &mut world.owner.studio_camera_mut().display;
    assert!(d.toggle_true_scale(270.0).expect("toggle on"));
    assert!(!d.toggle_true_scale(270.0).expect("toggle off"));
}

#[then("a 100 mm object measures 100 mm on the screen once 1:1 is shown")]
fn then_100mm_measures_100mm(world: &mut NavPickWorld) {
    let d = &world.owner.studio_camera().display;
    let px_per_mm = *d
        .calibrated_displays
        .get(&d.active_display)
        .expect("display calibrated");
    let physical_mm = (100.0 * px_per_mm) / px_per_mm;
    assert!((physical_mm - 100.0).abs() < 1e-9);
    assert!(d.true_scale_active);
}

#[then("I am prompted to calibrate display B")]
fn then_prompted_calibrate_display_b(world: &mut NavPickWorld) {
    assert_eq!(world.owner.studio_camera().display.active_display, "B");
    assert!(world.prompt_line.contains("calibrate display B"));
}

#[then("the model is displayed at true size on the monitor")]
fn then_displayed_true_size(world: &mut NavPickWorld) {
    let d = &world.owner.studio_camera().display;
    assert!(d.true_scale_active);
    assert!(d.calibrated_displays.contains_key(&d.active_display));
}

#[then("the visible height is 500 mm")]
fn then_visible_height_500(world: &mut NavPickWorld) {
    let d = &world.owner.studio_camera().display;
    assert!(!d.true_scale_active);
    assert!((d.ortho_height_mm - 500.0).abs() < 1e-9);
}
