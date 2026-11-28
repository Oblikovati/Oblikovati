// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Cylinder scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use oblikovati_model::feature::freeform::FreeformCylinderDirection;
use setup::{
    CYLINDER_WINDOW, assert_cylinder_preview_ready, click_cylinder_control, click_viewport_center,
    count_color_triangles, expand_origin_and_click_plane, open_blank_metric_part,
    open_cylinder_command, purple_radial_span, reopen_form1_for_editing, replace_cylinder_field,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const BLUE_SYMMETRY: [f32; 4] = [0.20, 0.56, 0.96, 0.52];

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in 3D Model")]
fn given_opens_blank_metric_part_in_3d_model(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
}

#[when("the user opens the Cylinder command")]
fn when_opens_cylinder_command(world: &mut ApplicationWorld) {
    open_cylinder_command(world);
}

#[then("Radius is 50 mm and Height is 50 mm")]
fn then_radius_and_height_are_50mm(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CYLINDER_WINDOW));
    let count_50 = text.matches("50mm").count();
    assert!(
        count_50 >= 2,
        "expected Radius 50 mm and Height 50 mm in Cylinder dialog, saw {text}"
    );
}

#[then("the Faces values are 4 and 2")]
fn then_faces_values_are_4_and_2(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CYLINDER_WINDOW));
    assert!(
        text.contains("4-+") && text.contains("2-+"),
        "expected Faces 4 and 2 in Cylinder dialog, saw {text}"
    );
}

#[then("Direction is 2, Capped is selected, and symmetry is cleared")]
fn then_direction_2_capped_and_symmetry_cleared(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CYLINDER_WINDOW));
    assert!(
        text.contains("Direction2")
            && text.contains("Capped")
            && text.contains("XSymmetry")
            && text.contains("YSymmetry")
            && text.contains("ZSymmetry"),
        "expected Direction 2, Capped, and X/Y/Z Symmetry controls in Cylinder dialog, saw {text}"
    );
}

#[then("OK is disabled before placement")]
fn then_ok_disabled_before_placement(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting placement plane and center"
    );
}

#[when("the user selects XY Plane and specifies a center")]
fn when_selects_xy_and_center(world: &mut ApplicationWorld) {
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
}

#[then("a cylinder preview appears and OK becomes available")]
fn then_cylinder_preview_and_ok_available(world: &mut ApplicationWorld) {
    assert_cylinder_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert_eq!(
        preview.request.direction,
        FreeformCylinderDirection::Symmetric
    );
    assert!(preview.request.capped);
    assert!(!preview.request.symmetry_x);
    assert!(!preview.request.symmetry_y);
    assert!(!preview.request.symmetry_z);
    assert!(
        count_color_triangles(world, PURPLE) > 100,
        "expected purple freeform cylinder preview triangles"
    );
}

#[given("a cylinder preview is placed on XY Plane with Capped selected")]
fn given_cylinder_preview_on_xy_capped(world: &mut ApplicationWorld) {
    open_cylinder_command(world);
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
    assert_cylinder_preview_ready(world);
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert!(preview.request.capped, "expected Capped selected initially");
}

#[when(
    "the user clears Capped, increases the first Faces value from 4 to 5, and enables X symmetry"
)]
fn when_clears_capped_faces_5_x_symmetry(world: &mut ApplicationWorld) {
    click_cylinder_control(world, "Capped");
    replace_cylinder_field(world, "Diameter Faces", "5");
    click_cylinder_control(world, "X Symmetry");
}

#[then("the preview shows an open cylinder")]
fn then_preview_shows_open_cylinder(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert!(
        !preview.request.capped,
        "expected Capped cleared for open cylinder preview"
    );
    assert_eq!(preview.request.diameter_faces, 5);
    assert!(
        count_color_triangles(world, PURPLE) > 100,
        "expected open cylinder preview triangles"
    );
    assert!(
        count_color_triangles(world, SUBDIV_LINE) > 100,
        "expected updated subdivision lines for 5 diameter faces"
    );
}

#[then("a symmetry plane appears")]
fn then_symmetry_plane_appears(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert!(preview.request.symmetry_x, "expected X symmetry enabled");
    let sym_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        sym_tris >= 2,
        "expected blue symmetry plane triangles in preview, saw {sym_tris}"
    );
}

#[given(
    "an open cylinder preview is placed with the first Faces value set to 5 and X symmetry enabled"
)]
fn given_open_cylinder_preview_faces_5_x_symmetry(world: &mut ApplicationWorld) {
    given_cylinder_preview_on_xy_capped(world);
    when_clears_capped_faces_5_x_symmetry(world);
    then_preview_shows_open_cylinder(world);
    then_symmetry_plane_appears(world);
}

#[when("the user accepts the cylinder and finishes Freeform")]
fn when_accepts_cylinder_and_finishes_freeform(world: &mut ApplicationWorld) {
    click_cylinder_control(world, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment after accepting Cylinder"
    );
    let finish = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the generated form appears in the model browser")]
fn then_generated_form_in_model_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 in model browser: {:?}",
        browser.features
    );
}

#[then("the MCAD Software returns to 3D Model with a surface body")]
fn then_returns_to_3d_model_with_surface_body(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part authoring context after Finish Freeform"
    );
    world.expect_no_text("FinishFreeform");
    let browser = state.browser.expect("expected model browser");
    assert!(
        !browser.surface_bodies.is_empty(),
        "expected at least one surface body after finishing open Freeform Cylinder, saw solids={:?} surfaces={:?}",
        browser.bodies,
        browser.surface_bodies
    );
}

#[given("a cylinder form is created and finished")]
fn given_cylinder_form_created_and_finished(world: &mut ApplicationWorld) {
    given_open_cylinder_preview_faces_5_x_symmetry(world);
    when_accepts_cylinder_and_finishes_freeform(world);
    then_generated_form_in_model_browser(world);
    then_returns_to_3d_model_with_surface_body(world);
}

#[when("the user opens the form for Freeform editing")]
fn when_opens_form_for_freeform_editing(world: &mut ApplicationWorld) {
    reopen_form1_for_editing(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[when("starts Cylinder, chooses XZ Plane, and specifies a center")]
fn when_starts_cylinder_xz_and_center(world: &mut ApplicationWorld) {
    open_cylinder_command(world);
    expand_origin_and_click_plane(world, "XZPlane");
    click_viewport_center(world);
}

#[then("a capped preview appears and OK is enabled")]
fn then_capped_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_cylinder_preview_ready(world);
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert!(preview.request.capped, "expected capped preview");
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) > 100,
        "expected capped purple preview triangles"
    );
}

#[when("the user changes Radius from 50 mm to 80 mm")]
fn when_changes_radius_to_80mm(world: &mut ApplicationWorld) {
    replace_cylinder_field(world, "Radius", "80 mm");
}

#[then("the preview becomes wider")]
fn then_preview_becomes_wider(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview after Radius=80mm");
    assert!(
        (preview.request.radius_cm - 8.0).abs() < 1e-3,
        "expected 8.0 cm radius, got {}",
        preview.request.radius_cm
    );
    let span = purple_radial_span(world);
    assert!(
        span > 14.0,
        "expected wider purple cylinder preview span > 14 cm for 80 mm radius, saw {span}"
    );
}

#[when("the user selects the second Direction and enables Y and Z Symmetry")]
fn when_selects_second_direction_and_y_z_symmetry(world: &mut ApplicationWorld) {
    click_cylinder_control(world, "Direction 2");
    click_cylinder_control(world, "Y Symmetry");
    click_cylinder_control(world, "Z Symmetry");
}

#[then("those controls are selected and symmetry indicators appear in the preview")]
fn then_controls_selected_and_symmetry_indicators_appear(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_cylinder_preview
        .expect("expected cylinder preview");
    assert_eq!(
        preview.request.direction,
        FreeformCylinderDirection::Symmetric
    );
    assert!(preview.request.symmetry_y, "expected Y Symmetry enabled");
    assert!(preview.request.symmetry_z, "expected Z Symmetry enabled");
    let sym_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        sym_tris >= 4,
        "expected Y and Z blue symmetry indicators (>= 4 tris), saw {sym_tris}"
    );
}
