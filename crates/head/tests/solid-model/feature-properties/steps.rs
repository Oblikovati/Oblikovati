// SPDX-License-Identifier: GPL-2.0-only
//! Desktop BDD bindings for the canonical `solid-model/feature-properties` contract.
mod command_matrix;
mod docking_and_hud;
mod lifecycle_steps;
mod preset_revolve;
pub(super) mod setup;
mod shell_steps;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportCamera;

#[given(
    regex = r"^a fresh copy of `fixtures/cad/(revolve/revolve-profile|docking-visible-solid-current|sweep/circle-straight-path|body-properties-start|fillet-circular-edge-candidate|combine/two-bodies|emboss/open-profile|chamfer-first-candidate|decal/sloped-profile-candidate|bend-part/block-crossing-line|sketch-driven-pattern/chamfer-two-points-unique-candidate|blank-metric-part)\.opd` is open$"
)]
fn fresh_copy_of_feature_properties_fixture(world: &mut ApplicationWorld, stem: String) {
    setup::open_fixture_copy(world, &format!("fixtures/cad/{stem}.opd"));
}

#[given("the finished visible sketch contains two separate closed rectangular regions")]
fn finished_sketch_contains_two_rectangles(world: &mut ApplicationWorld) {
    let camera = ViewportCamera {
        eye: [1.5, 0.4, 20.],
        target: [1.5, 0.4, 0.],
        scale: 7.,
        ..Default::default()
    };
    world.app().window.set_view_camera(camera).unwrap();
    world.pump(Vec::new());
    let state = world.state();
    assert!(state.active_sketch.is_none());
    let browser = state.browser.unwrap();
    assert_eq!(browser.sketches.len(), 1);
    assert!(browser.sketches[0].visible);
    assert!(browser.bodies.is_empty());
}

#[when("the user starts Extrude with no profiles selected")]
fn start_extrude_with_no_profiles(world: &mut ApplicationWorld) {
    world.click_text("Extrude");
    world.pump(Vec::new());
    if world.state().extrude_draft_preview.is_some() {
        let clear = world.run_in_window("Extrude", "Clear").center();
        world.click(diagnostics::pointer_pixels(clear));
        world.pump(Vec::new());
    }
}

#[then("the Profiles selector requests profiles")]
fn profiles_selector_requests_profiles(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("Extrude"));
    assert!(
        text.contains("SelectProfile"),
        "expected empty Profiles selector, saw {text}"
    );
    assert!(!world.run_is_enabled("OK"));
}

#[when("the user clicks inside the first region")]
fn click_inside_first_region(world: &mut ApplicationWorld) {
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel([2.2, -1.3, 0.])
        .unwrap();
    world.hover(pixel);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Profiles shows 1 Profile and a preview appears for that region")]
fn profiles_shows_one_profile(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "1Profile");
    assert!(world.state().extrude_preview_active);
    assert!(world.run_is_enabled("OK"));
}

#[when("the user clicks inside the second region without dragging a selection box")]
fn click_inside_second_region(world: &mut ApplicationWorld) {
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel([2.2, 2.2, 0.])
        .unwrap();
    world.hover(pixel);
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Profiles shows 2 Profiles and the preview includes both regions")]
fn profiles_shows_two_profiles(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "2Profiles");
    assert!(world.state().extrude_preview_active);
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("expected active two-profile extrude draft");
    assert_eq!(draft.additional_profiles.len(), 1);
}

#[then("the first region remains selected")]
fn first_region_remains_selected(world: &mut ApplicationWorld) {
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("expected active extrude draft");
    assert_eq!(draft.additional_profiles.len(), 1);
    assert!(world.run_is_enabled("OK"));
}
