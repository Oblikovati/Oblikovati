// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Box scenarios (#3918).
pub(super) mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    BOX_WINDOW, assert_box_preview_ready, click_box_control, click_viewport_center,
    count_color_triangles, expand_origin_and_click_xy_plane, open_blank_metric_part,
    open_box_command, purple_x_span, reopen_form1_for_editing, replace_field_below_label,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const SYMMETRY_PLANE: [f32; 4] = [0.16, 0.78, 0.62, 0.52];

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd`")]
fn given_opens_blank_metric_part(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
}

#[when("the user opens the Box command")]
fn when_opens_box_command(world: &mut ApplicationWorld) {
    open_box_command(world);
}

#[then("Length is 75 mm, Width is 50 mm, and Height is 25 mm")]
fn then_default_dimensions(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BOX_WINDOW));
    assert!(
        text.contains("75mm"),
        "expected 75 mm in Box dialog, saw {text}"
    );
    assert!(
        text.contains("50mm"),
        "expected 50 mm in Box dialog, saw {text}"
    );
    assert!(
        text.contains("25mm"),
        "expected 25 mm in Box dialog, saw {text}"
    );
}

#[then("each Faces count is 2")]
fn then_each_faces_count_is_2(world: &mut ApplicationWorld) {
    let (window, expected) = if super::super::diagnostics::window_geometry("Plane").is_some() {
        ("Plane", 2)
    } else {
        (BOX_WINDOW, 3)
    };
    let text = super::super::world::squeezed(&world.window_text(window));
    let count_2 = text.matches("2-+").count();
    assert!(
        count_2 >= expected,
        "expected {expected} Faces counts set to 2 in {window} dialog, saw {text}"
    );
}

#[then("OK is disabled while no placement plane is selected")]
fn then_ok_disabled_without_plane(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting placement plane"
    );
}

#[when("the user selects XY Plane and clicks a center")]
fn when_selects_xy_and_center(world: &mut ApplicationWorld) {
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
}

#[then("a rounded freeform box preview appears and OK is enabled")]
fn then_rounded_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_box_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) > 100,
        "expected rounded purple freeform box preview triangles"
    );
}

#[given("a Box preview is placed on XY Plane with each Faces count set to 2")]
#[given("a default Box preview is placed on XY Plane")]
fn given_default_box_preview_on_xy(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
    assert_box_preview_ready(world);
}

#[when("the user increases the first Faces count to 3")]
fn when_increases_first_faces_to_3(world: &mut ApplicationWorld) {
    let before = count_color_triangles(world, SUBDIV_LINE);
    assert!(before > 0, "expected initial subdivision line triangles");
    replace_field_below_label(world, "Length Faces", "3");
    let state = world.state();
    let faces = state
        .freeform_box_preview
        .map(|p| p.request.length_faces)
        .or_else(|| state.freeform_plane_preview.map(|p| p.request.length_faces))
        .expect("expected preview after changing Length Faces");
    assert_eq!(faces, 3);
}

#[then("the preview subdivision lines change")]
fn then_preview_subdivision_lines_change(world: &mut ApplicationWorld) {
    let state = world.state();
    let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
    if let Some(preview) = state.freeform_box_preview {
        assert_eq!(preview.request.length_faces, 3);
        assert!(
            subdiv_tris >= 480,
            "expected subdivision line triangles to increase for 3x2x2 faces, saw {subdiv_tris}"
        );
    } else if let Some(preview) = state.freeform_plane_preview {
        assert_eq!(preview.request.length_faces, 3);
        assert!(
            subdiv_tris >= 14,
            "expected planar subdivision line triangles to increase for 3x2 faces, saw {subdiv_tris}"
        );
    } else {
        panic!("expected preview state");
    }
}

#[when("the user enables Length Symmetry")]
fn when_enables_length_symmetry(world: &mut ApplicationWorld) {
    click_box_control(world, "Length Symmetry");
}

#[then("a symmetry plane is displayed in the preview")]
fn then_symmetry_plane_displayed(world: &mut ApplicationWorld) {
    let state = world.state();
    let sym = state
        .freeform_box_preview
        .map(|p| p.request.symmetry_length)
        .or_else(|| {
            state
                .freeform_plane_preview
                .map(|p| p.request.symmetry_length)
        })
        .expect("expected preview state");
    assert!(sym, "expected symmetry_length true");
    let sym_tris = count_color_triangles(world, SYMMETRY_PLANE);
    assert!(
        sym_tris >= 2,
        "expected symmetry plane triangles in preview, saw {sym_tris}"
    );
}

#[then("Form1 appears and Freeform editing opens")]
fn then_form1_and_freeform_editing_open(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context"
    );
    let browser = state.browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 in browser: {:?}",
        browser.features
    );
    world.expect_text("FinishFreeform");
}

#[when("the user clicks Finish Freeform")]
fn when_clicks_finish_freeform(world: &mut ApplicationWorld) {
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the MCAD Software returns to 3D Model")]
fn then_returns_to_3d_model(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part authoring context after Finish Freeform"
    );
    world.expect_no_text("FinishFreeform");
}

#[then("the solid body count increases by one")]
fn then_solid_body_count_increases_by_one(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(
        browser.bodies.len(),
        1,
        "expected 1 solid body after finishing Form1, saw {:?}",
        browser.bodies
    );
}

#[given("a default Box is created and finished as Form1")]
fn given_default_box_created_and_finished(world: &mut ApplicationWorld) {
    given_default_box_preview_on_xy(world);
    click_box_control(world, "OK");
    world.pump(Vec::new());
    when_clicks_finish_freeform(world);
    then_solid_body_count_increases_by_one(world);
}

#[when("the user opens Form1 for Freeform editing")]
fn when_opens_form1_for_freeform_editing(world: &mut ApplicationWorld) {
    reopen_form1_for_editing(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[when("starts Box, chooses XY Plane, and clicks a center")]
fn when_starts_box_xy_and_center(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_xy_plane(world);
    click_viewport_center(world);
}

#[then("a box preview appears and OK is enabled")]
fn then_box_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    then_rounded_preview_and_ok_enabled(world);
}

#[when("the user changes Length from 75 mm to 150 mm")]
fn when_changes_length_to_150mm(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Length", "150 mm");
}

#[then("the preview becomes longer")]
fn then_preview_becomes_longer(world: &mut ApplicationWorld) {
    let state = world.state();
    let length_cm = state
        .freeform_box_preview
        .map(|p| p.request.length_cm)
        .or_else(|| state.freeform_plane_preview.map(|p| p.request.length_cm))
        .expect("expected preview after Length=150mm");
    assert!(
        (length_cm - 15.0).abs() < 1e-3,
        "expected 15.0 cm length, got {length_cm}"
    );
    let span = purple_x_span(world);
    assert!(
        span > 11.0,
        "expected longer purple preview X span > 11 cm for 150 mm, saw {span}"
    );
}

#[when("the user enables Width Symmetry and Height Symmetry")]
fn when_enables_width_and_height_symmetry(world: &mut ApplicationWorld) {
    click_box_control(world, "Width Symmetry");
    click_box_control(world, "Height Symmetry");
}

#[then("both checkboxes are checked")]
fn then_both_checkboxes_are_checked(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_box_preview
        .expect("expected preview state");
    assert!(
        preview.request.symmetry_width,
        "expected Width Symmetry checked"
    );
    assert!(
        preview.request.symmetry_height,
        "expected Height Symmetry checked"
    );
    let sym_tris = count_color_triangles(world, SYMMETRY_PLANE);
    assert!(
        sym_tris >= 4,
        "expected both symmetry planes rendered (>= 4 tris), saw {sym_tris}"
    );
}

#[then("the additional preview disappears")]
fn then_additional_preview_disappears(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(BOX_WINDOW).is_none()
            && super::super::diagnostics::window_geometry("Sphere").is_none()
            && super::super::diagnostics::window_geometry("Cylinder").is_none()
            && super::super::diagnostics::window_geometry("Torus").is_none()
            && super::super::diagnostics::window_geometry("Quadball").is_none()
            && super::super::diagnostics::window_geometry("Plane").is_none(),
        "expected Freeform primitive dialog closed after Cancel"
    );
    let state = world.state();
    assert!(
        state.freeform_box_preview.is_none()
            && state.freeform_sphere_preview.is_none()
            && state.freeform_cylinder_preview.is_none()
            && state.freeform_torus_preview.is_none()
            && state.freeform_quadball_preview.is_none()
            && state.freeform_plane_preview.is_none(),
        "expected freeform preview cleared after Cancel"
    );
    let purple = count_color_triangles(world, PURPLE);
    let form_has_finished_body = state
        .browser
        .as_ref()
        .is_some_and(|browser| !browser.bodies.is_empty());
    if form_has_finished_body {
        assert_eq!(
            purple, 0,
            "expected additional purple preview triangles removed after Cancel"
        );
    } else {
        assert!(
            purple <= 768,
            "expected additional purple preview triangles removed (leaving only base form <= 768), saw {purple}"
        );
    }
}

#[then("the Freeform environment remains open")]
fn then_freeform_environment_remains_open(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain open after Cancel"
    );
    world.expect_text("FinishFreeform");
}
