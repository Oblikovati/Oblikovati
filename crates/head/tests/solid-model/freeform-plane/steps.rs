// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Plane scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    PLANE_WINDOW, assert_plane_preview_ready, click_plane_control, click_viewport_center,
    count_color_triangles, expand_origin_and_click_plane, open_blank_metric_part,
    open_plane_command, reopen_form_for_editing, replace_plane_field,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const SYMMETRY_PLANE: [f32; 4] = [0.16, 0.78, 0.62, 0.52];
const CENTER_INDICATOR: [f32; 4] = [0.95, 0.76, 0.18, 1.0];

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in 3D Model")]
fn given_opens_blank_metric_part_in_3d_model(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
}

#[when("the user opens the Plane command")]
fn when_opens_plane_command(world: &mut ApplicationWorld) {
    open_plane_command(world);
}

#[then("Length is 75 mm and Width is 50 mm")]
fn then_default_plane_dimensions(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(PLANE_WINDOW));
    assert!(
        text.contains("75mm"),
        "expected 75 mm in Plane dialog, saw {text}"
    );
    assert!(
        text.contains("50mm"),
        "expected 50 mm in Plane dialog, saw {text}"
    );
}

#[then("Length and Width Symmetry are cleared")]
fn then_length_and_width_symmetry_cleared(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(PLANE_WINDOW));
    assert!(
        text.contains("LengthSymmetry") && text.contains("WidthSymmetry"),
        "expected Length and Width Symmetry controls in Plane dialog, saw {text}"
    );
    assert_eq!(
        count_color_triangles(world, SYMMETRY_PLANE),
        0,
        "expected no symmetry plane triangles when Symmetry checkboxes are cleared"
    );
    assert_eq!(
        count_color_triangles(world, CENTER_INDICATOR),
        0,
        "expected no center indicator when Width Symmetry is cleared"
    );
}

#[then("OK is disabled until a support is selected")]
fn then_ok_disabled_until_support_selected(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting a support plane"
    );
}

#[then("a planar freeform preview appears and OK is enabled")]
#[then("a planar preview appears and OK is enabled")]
fn then_planar_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_plane_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) >= 8,
        "expected purple planar freeform preview triangles"
    );
}

#[given("a Plane preview is placed on XY Plane with its first Faces count set to 2")]
#[given("a default Plane preview is placed on XY Plane")]
fn given_default_plane_preview_on_xy(world: &mut ApplicationWorld) {
    open_plane_command(world);
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
    assert_plane_preview_ready(world);
}

#[then("the preview displays additional subdivision lines")]
fn then_preview_displays_additional_subdivision_lines(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_plane_preview
        .expect("expected plane preview state");
    assert_eq!(preview.request.length_faces, 3);
    // 2x2 grid has (3 + 3) = 6 lines (12 tris); 3x2 grid has (4 + 3) = 7 lines (14 tris).
    let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
    assert!(
        subdiv_tris >= 14,
        "expected additional subdivision line triangles (>= 14) for 3x2 faces, saw {subdiv_tris}"
    );
}

#[then("a symmetry plane is displayed")]
fn then_symmetry_plane_is_displayed(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_plane_preview
        .expect("expected plane preview state");
    assert!(
        preview.request.symmetry_length,
        "expected symmetry_length true"
    );
    let sym_tris = count_color_triangles(world, SYMMETRY_PLANE);
    assert!(
        sym_tris >= 2,
        "expected symmetry plane triangles in preview, saw {sym_tris}"
    );
}

#[then("Form2 appears and the MCAD Software enters Freeform editing")]
fn then_form2_appears_and_enters_freeform_editing(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context"
    );
    let browser = state.browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name.starts_with("Form")),
        "expected Form feature in browser: {:?}",
        browser.features
    );
    world.expect_text("FinishFreeform");
}

#[then("a surface body appears in the browser")]
fn then_surface_body_appears_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        !browser.surface_bodies.is_empty(),
        "expected a surface body (Srf1) after finishing Freeform Plane, saw {:?}",
        browser.surface_bodies
    );
    assert!(
        browser.bodies.is_empty(),
        "expected planar freeform to produce a surface body, not a solid body: {:?}",
        browser.bodies
    );
}

#[given("a default Plane is created and finished as Form2")]
fn given_default_plane_created_and_finished(world: &mut ApplicationWorld) {
    given_default_plane_preview_on_xy(world);
    click_plane_control(world, "OK");
    world.pump(Vec::new());
    let finish = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
    then_surface_body_appears_in_browser(world);
}

#[when("the user opens Form2 for Freeform editing")]
fn when_opens_form2_for_freeform_editing(world: &mut ApplicationWorld) {
    reopen_form_for_editing(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[when("starts Plane, selects XZ Plane, and clicks a center")]
fn when_starts_plane_xz_and_center(world: &mut ApplicationWorld) {
    open_plane_command(world);
    expand_origin_and_click_plane(world, "XZPlane");
    click_viewport_center(world);
}

#[when("the user enters 150 mm for Length instead of 75 mm")]
fn when_enters_150mm_length(world: &mut ApplicationWorld) {
    replace_plane_field(world, "Length", "150 mm");
}

#[when("the user enables Width Symmetry")]
fn when_enables_width_symmetry(world: &mut ApplicationWorld) {
    click_plane_control(world, "Width Symmetry");
}

#[then("its checkbox is checked and the preview displays a center indicator")]
fn then_width_symmetry_checked_and_center_indicator(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_plane_preview
        .expect("expected plane preview state");
    assert!(
        preview.request.symmetry_width,
        "expected Width Symmetry checkbox checked"
    );
    let indicator_tris = count_color_triangles(world, CENTER_INDICATOR);
    assert!(
        indicator_tris >= 2,
        "expected colored center indicator triangles (>= 2), saw {indicator_tris}"
    );
}
