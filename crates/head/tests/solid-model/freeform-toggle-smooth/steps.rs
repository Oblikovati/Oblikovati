// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Toggle Smooth scenarios (#3918).
use super::super::*;
use super::solid_freeform_box::setup::{
    assert_box_preview_ready, click_box_control, click_viewport_center, count_color_triangles,
    expand_origin_and_click_xy_plane, open_box_command, reopen_form1_for_editing,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];

fn click_toggle_smooth(world: &mut ApplicationWorld) {
    let center = world.run("ToggleSmooth").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn purple_max_corner_radius(world: &mut ApplicationWorld) -> f32 {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - PURPLE[0]).abs() < 0.03
                && (tri.color[1] - PURPLE[1]).abs() < 0.03
                && (tri.color[2] - PURPLE[2]).abs() < 0.03
        })
        .flat_map(|tri| {
            tri.positions.iter().map(|p| {
                let dz = p[2] - 1.25;
                (p[0] * p[0] + p[1] * p[1] + dz * dz).sqrt()
            })
        })
        .fold(0.0_f32, f32::max)
}

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn given_creates_default_freeform_box(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
    assert_box_preview_ready(world);
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected default freeform box preview");
    assert!((preview.request.length_cm - 7.5).abs() < 1e-3);
    assert!((preview.request.width_cm - 5.0).abs() < 1e-3);
    assert!((preview.request.height_cm - 2.5).abs() < 1e-3);
    assert_eq!(preview.request.length_faces, 2);
    assert_eq!(preview.request.width_faces, 2);
    assert_eq!(preview.request.height_faces, 2);
    assert!(
        !preview.request.symmetry_length
            && !preview.request.symmetry_width
            && !preview.request.symmetry_height
    );
    click_box_control(world, "OK");
    world.pump(Vec::new());
}

#[given("the freeform is being edited in the smooth view")]
fn given_freeform_edited_in_smooth_view(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.authoring, GuiAuthoringContext::Freeform);
    assert!(
        state.freeform_smooth_display(),
        "expected smooth display active on entering Freeform editing"
    );
    let purple_tris = count_color_triangles(world, PURPLE);
    assert!(
        purple_tris >= 700,
        "expected subdivided smooth purple triangles (>= 700), saw {purple_tris}"
    );
    assert!(
        world.run_is_enabled("AddDistance"),
        "expected Add Distance enabled in smooth view"
    );
}

#[when("Toggle Smooth is clicked")]
#[when("Toggle Smooth is clicked again")]
fn when_toggle_smooth_clicked(world: &mut ApplicationWorld) {
    click_toggle_smooth(world);
}

#[given("Toggle Smooth has been clicked once and the faceted view is active")]
fn given_toggle_smooth_clicked_once_faceted_active(world: &mut ApplicationWorld) {
    click_toggle_smooth(world);
    then_form_appears_faceted(world);
}

#[then("the form appears faceted")]
fn then_form_appears_faceted(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        !state.freeform_smooth_display(),
        "expected faceted display active after Toggle Smooth"
    );
    let purple_tris = count_color_triangles(world, PURPLE);
    assert_eq!(
        purple_tris, 48,
        "expected 2x2x2 faceted control cage (48 purple triangles), saw {purple_tris}"
    );
    let box_corner_r = (3.75_f32.powi(2) + 2.5_f32.powi(2) + 1.25_f32.powi(2)).sqrt();
    let max_r = purple_max_corner_radius(world);
    assert!(
        (max_r - box_corner_r).abs() < 1e-2,
        "expected faceted control cage corners at {box_corner_r:.3} cm, saw {max_r:.3}"
    );
}

#[then("Add Distance is disabled")]
fn then_add_distance_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("AddDistance"),
        "expected Add Distance disabled in faceted view"
    );
}

#[then("the smooth appearance returns")]
fn then_smooth_appearance_returns(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.freeform_smooth_display(),
        "expected smooth display restored after second Toggle Smooth click"
    );
    let purple_tris = count_color_triangles(world, PURPLE);
    assert_eq!(
        purple_tris, 768,
        "expected 2-level Catmull-Clark smooth mesh (768 purple triangles), saw {purple_tris}"
    );
    let box_corner_r = (3.75_f32.powi(2) + 2.5_f32.powi(2) + 1.25_f32.powi(2)).sqrt();
    let max_r = purple_max_corner_radius(world);
    assert!(
        max_r < box_corner_r - 0.25,
        "expected smooth Catmull-Clark corners rounded inward (< {:.3} cm), saw {max_r:.3}",
        box_corner_r - 0.25
    );
}

#[then("Add Distance is available")]
fn then_add_distance_available(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("AddDistance"),
        "expected Add Distance enabled in smooth view"
    );
}

#[when("Freeform is finished")]
fn when_freeform_finished(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the resulting solid appears smooth")]
fn then_resulting_solid_appears_smooth(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part context after Finish Freeform"
    );
    assert!(
        state.freeform_smooth_display(),
        "expected faceted display reset after Finish Freeform"
    );
    let browser = state.browser.expect("expected browser");
    assert_eq!(browser.bodies.len(), 1, "expected 1 finished solid body");
    assert_eq!(
        count_color_triangles(world, PURPLE),
        0,
        "expected no faceted control-cage overlay after Finish Freeform"
    );
    assert!(
        world.app().window.scene_triangles.len() > 100,
        "expected smooth tessellated B-rep solid triangles in part scene, saw {}",
        world.app().window.scene_triangles.len()
    );
}

#[when("the form is reopened for editing in the same document session")]
fn when_form_reopened_for_editing(world: &mut ApplicationWorld) {
    reopen_form1_for_editing(world);
}

#[then("the smooth editing view is displayed")]
fn then_smooth_editing_view_displayed(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing context after reopening Form1"
    );
    assert!(
        state.freeform_smooth_display(),
        "expected smooth editing display on reopening Form1"
    );
    assert!(
        world.run_is_enabled("AddDistance"),
        "expected Add Distance enabled in smooth editing view"
    );
    assert_eq!(
        count_color_triangles(world, PURPLE),
        0,
        "expected no faceted control-cage overlay when reopened in smooth view"
    );
}
