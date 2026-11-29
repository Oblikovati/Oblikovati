// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Convert scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformConvertSpacing};
use setup::{
    CONVERT_WINDOW, assert_convert_preview_ready, choose_direction_spacing,
    click_length_increment_arrow, count_color_triangles, open_body_properties_fixture,
    open_convert_command, select_top_planar_face,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];

#[given("`fixtures/cad/body-properties-start.opd` is open in the MCAD Software in 3D Model")]
#[given("`fixtures/cad/body-properties-start.opd` is open in 3D Model")]
fn given_body_properties_start_open_in_3d_model(world: &mut ApplicationWorld) {
    open_body_properties_fixture(world);
}

#[when("the user chooses Convert in Create Freeform")]
fn when_chooses_convert_in_create_freeform(world: &mut ApplicationWorld) {
    open_convert_command(world);
}

#[then("the dialog requests faces and shows Uniform spacing for Length and Width")]
fn then_dialog_requests_faces_and_uniform_spacing(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CONVERT_WINDOW));
    assert!(
        text.contains("SelectFaces"),
        "expected dialog to request faces, saw {text}"
    );
    assert!(
        text.contains("Length") && text.contains("Width"),
        "expected Length and Width sections, saw {text}"
    );
    let uniform_count = text.matches("Uniform").count();
    assert_eq!(
        uniform_count, 2,
        "expected Uniform spacing for both Length and Width, saw {text}"
    );
}

#[then("each direction shows 4 faces")]
fn then_each_direction_shows_4_faces(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CONVERT_WINDOW));
    assert!(
        text.matches("Faces").count() >= 3,
        "expected Faces label for both directions, saw {text}"
    );
    assert!(
        text.matches('4').count() >= 2,
        "expected face count 4 for both Length and Width, saw {text}"
    );
}

#[given("Convert to Freeform is open without a selected face")]
#[given("Convert to Freeform is reopened with no face selected")]
fn given_convert_open_without_face(world: &mut ApplicationWorld) {
    open_convert_command(world);
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled when no face is selected"
    );
}

#[when("the user selects the visible planar top surface")]
fn when_selects_visible_planar_top_surface(world: &mut ApplicationWorld) {
    select_top_planar_face(world);
}

#[then("a subdivided preview appears and OK is enabled")]
fn then_subdivided_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_convert_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) >= 32,
        "expected purple 4x4 subdivided preview triangles"
    );
    // 4x4 grid has (5 + 5) = 10 subdivision lines -> 20 triangles.
    assert!(
        count_color_triangles(world, SUBDIV_LINE) >= 20,
        "expected subdivision line triangles in preview"
    );
}

#[given("a planar top face is selected for conversion")]
#[given("the top face is selected for conversion with Uniform Length spacing at 4 Faces")]
#[given("the planar top face is selected with valid conversion settings")]
fn given_planar_top_face_selected_for_conversion(world: &mut ApplicationWorld) {
    open_convert_command(world);
    select_top_planar_face(world);
    assert_convert_preview_ready(world);
}

#[when("the user chooses Curvature for Length and Width")]
fn when_chooses_curvature_for_length_and_width(world: &mut ApplicationWorld) {
    choose_direction_spacing(world, "Length", "Curvature");
    choose_direction_spacing(world, "Width", "Curvature");
}

#[then("each direction displays a Deviation value of 1,000 mm")]
fn then_each_direction_displays_deviation_1_000_mm(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CONVERT_WINDOW));
    assert_eq!(
        text.matches("Deviation").count(),
        2,
        "expected Deviation label for both Length and Width, saw {text}"
    );
    assert_eq!(
        text.matches("1,000mm").count(),
        2,
        "expected 1,000 mm Deviation value for both directions, saw {text}"
    );
    let preview = world
        .state()
        .freeform_convert_preview
        .expect("expected preview after switching to Curvature");
    assert_eq!(
        preview.request.length_spacing,
        GuiFreeformConvertSpacing::Curvature
    );
    assert_eq!(
        preview.request.width_spacing,
        GuiFreeformConvertSpacing::Curvature
    );
}

#[when("the user restores Uniform for Length")]
fn when_restores_uniform_for_length(world: &mut ApplicationWorld) {
    choose_direction_spacing(world, "Length", "Uniform");
}

#[then("Length displays a Faces count while Width retains Deviation")]
fn then_length_displays_faces_while_width_retains_deviation(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CONVERT_WINDOW));
    assert!(
        text.contains("Uniform") && text.contains("Curvature"),
        "expected mixed Uniform + Curvature spacing, saw {text}"
    );
    assert_eq!(
        text.matches("Deviation").count(),
        1,
        "expected only Width to retain Deviation, saw {text}"
    );
    assert_eq!(
        text.matches("Faces").count(),
        2, // Selector row "Faces" + Length "Faces"
        "expected Length to display Faces count while selector keeps Faces label, saw {text}"
    );
    let preview = world
        .state()
        .freeform_convert_preview
        .expect("expected preview after restoring Uniform for Length");
    assert_eq!(
        preview.request.length_spacing,
        GuiFreeformConvertSpacing::Uniform
    );
    assert_eq!(
        preview.request.width_spacing,
        GuiFreeformConvertSpacing::Curvature
    );
}

#[when("the user clicks the Length increment arrow")]
fn when_clicks_length_increment_arrow(world: &mut ApplicationWorld) {
    click_length_increment_arrow(world);
}

#[then("the Length count becomes 5")]
fn then_length_count_becomes_5(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_convert_preview
        .expect("expected preview after incrementing Length count");
    assert_eq!(
        preview.request.length_faces, 5,
        "expected Length faces count to become 5"
    );
    let text = super::super::world::squeezed(&world.window_text(CONVERT_WINDOW));
    assert!(
        text.contains('5'),
        "expected Length count 5 in Convert dialog, saw {text}"
    );
}

#[then("the MCAD Software enters Freeform with the subdivided surface visible")]
fn then_enters_freeform_with_subdivided_surface_visible(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after accepting Convert"
    );
    world.expect_text("FinishFreeform");
    let purple = count_color_triangles(world, PURPLE);
    let subdiv = count_color_triangles(world, SUBDIV_LINE);
    assert!(
        purple >= 32,
        "expected purple subdivided surface visible in Freeform (>= 32), saw purple={purple}, subdiv={subdiv}, total={}, preview_active={}, active_form={:?}",
        world.app().window.scene_triangles.len(),
        state.extrude_preview_active,
        state.active_freeform_feature,
    );
    assert!(
        subdiv >= 20,
        "expected subdivision lines visible in Freeform (>= 20), saw subdiv={subdiv}"
    );
}

#[then("a surface body is present in the browser")]
fn then_surface_body_present_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        !browser.surface_bodies.is_empty(),
        "expected a surface body in browser after Finish Freeform, saw {:?}",
        browser.surface_bodies
    );
}

#[then("the dialog closes and the MCAD Software returns to Ready")]
fn then_dialog_closes_and_returns_to_ready(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(CONVERT_WINDOW).is_none(),
        "expected Convert to Freeform dialog to close after Cancel"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Part,
        "expected Part 3D Model Ready state after Cancel"
    );
    assert!(
        world.state().freeform_convert_preview.is_none(),
        "expected no active Convert preview after Cancel"
    );
}
