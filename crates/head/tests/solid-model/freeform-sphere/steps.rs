// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Sphere scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    BOX_WINDOW, SPHERE_WINDOW, assert_box_preview_ready, assert_sphere_preview_ready,
    click_dialog_control, click_finish_freeform, click_viewport_center, count_color_triangles,
    expand_origin_and_click_plane, open_box_command, open_sphere_command, purple_x_span,
    reopen_form1_for_editing, replace_sphere_field,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const BLUE_SYMMETRY: [f32; 4] = [0.20, 0.52, 0.94, 0.52];

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn given_creates_default_freeform_box(world: &mut ApplicationWorld) {
    open_box_command(world);
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
    assert_box_preview_ready(world);
    click_dialog_control(world, BOX_WINDOW, "OK");
    world.pump(Vec::new());
}

#[given("the freeform is being edited")]
fn given_freeform_is_being_edited(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context"
    );
    world.expect_text("FinishFreeform");
}

#[when("the user opens the Sphere command")]
fn when_opens_sphere_command(world: &mut ApplicationWorld) {
    open_sphere_command(world);
}

#[then("Radius is 50 mm")]
fn then_radius_is_50_mm(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SPHERE_WINDOW));
    assert!(
        text.contains("50mm"),
        "expected 50 mm Radius in Sphere dialog, saw {text}"
    );
}

#[then("Longitude and Latitude are both 4")]
fn then_longitude_and_latitude_are_4(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SPHERE_WINDOW));
    let count_4 = text.matches("4-+").count();
    assert!(
        count_4 >= 2,
        "expected Longitude and Latitude set to 4 in Sphere dialog, saw {text}"
    );
}

#[then("X, Y and Z symmetry are cleared")]
fn then_xyz_symmetry_are_cleared(world: &mut ApplicationWorld) {
    let window = active_freeform_primitive_window();
    let text = super::super::world::squeezed(&world.window_text(window));
    assert!(
        (text.contains("XSymmetry") && text.contains("YSymmetry") && text.contains("ZSymmetry"))
            || text.contains("SymmetryXYZ"),
        "expected X/Y/Z Symmetry controls in {window} dialog, saw {text}"
    );
    assert_eq!(
        count_color_triangles(world, BLUE_SYMMETRY),
        0,
        "expected no blue symmetry plane triangles when symmetry is cleared"
    );
}

#[then("OK is disabled before placement")]
fn then_ok_disabled_before_placement(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before placement"
    );
}

#[when("the user selects XY Plane and specifies a center")]
fn when_selects_xy_plane_and_center(world: &mut ApplicationWorld) {
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
}

#[then("a sphere preview appears and OK becomes available")]
#[then("a sphere preview appears and OK is enabled")]
fn then_sphere_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_sphere_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) > 200,
        "expected purple sphere preview triangles"
    );
}

#[given("a sphere preview is placed on XY Plane with Longitude and Latitude set to 4")]
fn given_sphere_preview_placed_lon4_lat4(world: &mut ApplicationWorld) {
    open_sphere_command(world);
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
    assert_sphere_preview_ready(world);
    let preview = world.state().freeform_sphere_preview.unwrap();
    assert_eq!(preview.request.longitude, 4);
    assert_eq!(preview.request.latitude, 4);
}

#[when("the user increases each count to 5 and enables X symmetry")]
fn when_increases_counts_to_5_and_x_symmetry(world: &mut ApplicationWorld) {
    replace_sphere_field(world, "Longitude", "5");
    replace_sphere_field(world, "Latitude", "5");
    click_dialog_control(world, SPHERE_WINDOW, "X Symmetry");
}

fn active_freeform_primitive_window() -> &'static str {
    [SPHERE_WINDOW, "Cylinder", "Torus", "Quadball", "Plane"]
        .into_iter()
        .find(|title| super::super::diagnostics::window_geometry(title).is_some())
        .unwrap_or(SPHERE_WINDOW)
}

#[then("the preview subdivisions change")]
fn then_preview_subdivisions_change(world: &mut ApplicationWorld) {
    let state = world.state();
    if let Some(preview) = state.freeform_sphere_preview {
        assert_eq!(preview.request.longitude, 5);
        assert_eq!(preview.request.latitude, 5);
        let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
        assert!(
            subdiv_tris >= 800,
            "expected subdivision triangles >= 800 for box + 5x5 sphere, saw {subdiv_tris}"
        );
    } else if let Some(preview) = state.freeform_torus_preview {
        assert_eq!(preview.request.radius_faces, 9);
        assert_eq!(preview.request.ring_faces, 5);
        let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
        assert!(
            subdiv_tris >= 680,
            "expected torus subdivision triangles >= 680 for 9x5 faces, saw {subdiv_tris}"
        );
    } else {
        panic!("expected sphere or torus preview state");
    }
}

#[then("a blue symmetry plane appears")]
fn then_blue_symmetry_plane_appears(world: &mut ApplicationWorld) {
    let state = world.state();
    let sym_x = state
        .freeform_sphere_preview
        .map(|p| p.request.symmetry_x)
        .or_else(|| state.freeform_torus_preview.map(|p| p.request.symmetry_x))
        .expect("expected freeform preview state");
    assert!(sym_x, "expected X symmetry checked");
    let blue_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        blue_tris >= 2,
        "expected blue symmetry plane triangles >= 2, saw {blue_tris}"
    );
}

#[given("a configured sphere preview is placed on XY Plane")]
fn given_configured_sphere_preview_on_xy(world: &mut ApplicationWorld) {
    given_sphere_preview_placed_lon4_lat4(world);
    when_increases_counts_to_5_and_x_symmetry(world);
    assert_sphere_preview_ready(world);
}

#[when("the user accepts it and finishes Freeform")]
fn when_accepts_and_finishes_freeform(world: &mut ApplicationWorld) {
    let window = active_freeform_primitive_window();
    click_dialog_control(world, window, "OK");
    world.pump(Vec::new());
    click_finish_freeform(world);
}

#[then("the generated form appears in the browser")]
fn then_generated_form_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 in browser: {:?}",
        browser.features
    );
}

#[then("the MCAD Software returns to 3D Model with a solid body")]
fn then_returns_to_3d_model_with_solid_body(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part authoring context after Finish Freeform"
    );
    world.expect_no_text("FinishFreeform");
    let browser = state.browser.expect("expected browser");
    assert!(
        !browser.bodies.is_empty(),
        "expected at least one solid body after finishing Form1, saw {:?}",
        browser.bodies
    );
}

#[given("the generated form is open for editing in Freeform")]
fn given_generated_form_open_for_editing(world: &mut ApplicationWorld) {
    given_configured_sphere_preview_on_xy(world);
    when_accepts_and_finishes_freeform(world);
    then_returns_to_3d_model_with_solid_body(world);
    reopen_form1_for_editing(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[when("the user starts Sphere, selects XZ Plane and specifies a center")]
fn when_starts_sphere_xz_and_center(world: &mut ApplicationWorld) {
    open_sphere_command(world);
    expand_origin_and_click_plane(world, "XZPlane");
    click_viewport_center(world);
}

#[when("the user changes Radius from 50 mm to 80 mm")]
fn when_changes_radius_to_80_mm(world: &mut ApplicationWorld) {
    replace_sphere_field(world, "Radius", "80 mm");
}

#[then("the preview becomes larger")]
fn then_preview_becomes_larger(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_sphere_preview
        .expect("expected sphere preview after Radius=80mm");
    assert!(
        (preview.request.radius_cm - 8.0).abs() < 1e-3,
        "expected 8.0 cm radius, got {}",
        preview.request.radius_cm
    );
    let span = purple_x_span(world);
    assert!(
        span > 14.0,
        "expected larger purple sphere preview X span > 14 cm for 80 mm radius, saw {span}"
    );
}

#[when("the user enables Y and Z Symmetry")]
fn when_enables_y_and_z_symmetry(world: &mut ApplicationWorld) {
    let window = active_freeform_primitive_window();
    click_dialog_control(world, window, "Y Symmetry");
    click_dialog_control(world, window, "Z Symmetry");
}

#[then("both controls are checked and symmetry indicators appear")]
fn then_both_controls_checked_and_indicators_appear(world: &mut ApplicationWorld) {
    let state = world.state();
    let (sym_y, sym_z) = state
        .freeform_sphere_preview
        .map(|p| (p.request.symmetry_y, p.request.symmetry_z))
        .or_else(|| {
            state
                .freeform_torus_preview
                .map(|p| (p.request.symmetry_y, p.request.symmetry_z))
        })
        .expect("expected freeform preview state");
    assert!(sym_y, "expected Y Symmetry checked");
    assert!(sym_z, "expected Z Symmetry checked");
    let blue_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        blue_tris >= 4,
        "expected blue symmetry indicator triangles >= 4, saw {blue_tris}"
    );
}
