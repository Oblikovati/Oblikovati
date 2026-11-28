// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Torus scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    TORUS_WINDOW, assert_torus_preview_ready, click_torus_control, click_viewport_center,
    count_color_triangles, expand_origin_and_click_plane, open_blank_metric_part,
    open_torus_command, purple_spans, reopen_form1_for_editing, replace_field_below_label,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const BLUE_SYMMETRY: [f32; 4] = [0.18, 0.48, 0.94, 0.52];

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in 3D Model")]
fn given_opens_blank_metric_part_in_3d_model(world: &mut ApplicationWorld) {
    open_blank_metric_part(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
}

#[when("the user opens the Torus command")]
fn when_opens_torus_command(world: &mut ApplicationWorld) {
    open_torus_command(world);
}

#[then("Radius is 50 mm and Ring is 12 mm")]
fn then_default_torus_dimensions(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(TORUS_WINDOW));
    assert!(
        text.contains("50mm"),
        "expected 50 mm in Torus dialog, saw {text}"
    );
    assert!(
        text.contains("12mm"),
        "expected 12 mm in Torus dialog, saw {text}"
    );
}

#[then("Faces values are 8 and 4")]
fn then_default_torus_faces(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(TORUS_WINDOW));
    assert!(
        text.contains("8-+"),
        "expected Radius Faces count 8 in Torus dialog, saw {text}"
    );
    assert!(
        text.contains("4-+"),
        "expected Ring Faces count 4 in Torus dialog, saw {text}"
    );
}

#[then("X, Y, and Z symmetry are cleared")]
fn then_xyz_symmetry_cleared(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(TORUS_WINDOW));
    assert!(
        text.contains("XSymmetry") && text.contains("YSymmetry") && text.contains("ZSymmetry"),
        "expected X, Y, Z Symmetry controls in Torus dialog, saw {text}"
    );
    assert_eq!(
        count_color_triangles(world, BLUE_SYMMETRY),
        0,
        "expected no symmetry planes displayed before enabling symmetry"
    );
}

#[then("OK is disabled before placement")]
fn then_ok_disabled_before_placement(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting torus placement"
    );
}

#[when("the user selects XY Plane and specifies a center")]
fn when_selects_xy_and_specifies_center(world: &mut ApplicationWorld) {
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
}

#[then("a torus preview appears and OK becomes available")]
#[then("a torus preview appears and OK is enabled")]
fn then_torus_preview_appears_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_torus_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_color_triangles(world, PURPLE) > 100,
        "expected purple freeform torus preview triangles"
    );
}

#[given("a torus preview is placed on XY Plane with Faces values 8 and 4")]
fn given_torus_preview_placed_xy_8_4(world: &mut ApplicationWorld) {
    open_torus_command(world);
    expand_origin_and_click_plane(world, "XYPlane");
    click_viewport_center(world);
    assert_torus_preview_ready(world);
}

#[when("the user increases the first count to 9, the second to 5, and enables X symmetry")]
fn when_increases_faces_9_5_and_x_symmetry(world: &mut ApplicationWorld) {
    let before = count_color_triangles(world, SUBDIV_LINE);
    assert!(before > 0, "expected initial torus subdivision lines");
    replace_field_below_label(world, "Radius Faces", "9");
    replace_field_below_label(world, "Ring Faces", "5");
    click_torus_control(world, "X Symmetry");
}

#[then("the preview subdivisions change")]
fn then_preview_subdivisions_change(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_torus_preview
        .expect("expected torus preview state");
    assert_eq!(preview.request.radius_faces, 9);
    assert_eq!(preview.request.ring_faces, 5);
    // 8x4 cage -> 32 quads -> 128 level-1 quads -> 256 edges (512 tris).
    // 9x5 cage -> 45 quads -> 180 level-1 quads -> 360 edges (720 tris).
    let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
    assert!(
        subdiv_tris >= 680,
        "expected torus subdivision triangles to increase for 9x5 faces, saw {subdiv_tris}"
    );
}

#[then("a blue symmetry plane appears")]
fn then_blue_symmetry_plane_appears(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_torus_preview
        .expect("expected torus preview state");
    assert!(preview.request.symmetry_x, "expected symmetry_x true");
    let blue_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        blue_tris >= 2,
        "expected blue symmetry plane triangles in preview, saw {blue_tris}"
    );
}

#[given("a torus preview is placed with Faces values 9 and 5 and X symmetry enabled")]
fn given_torus_preview_9_5_x_sym(world: &mut ApplicationWorld) {
    given_torus_preview_placed_xy_8_4(world);
    when_increases_faces_9_5_and_x_symmetry(world);
    assert_torus_preview_ready(world);
}

#[when("the user accepts it and finishes Freeform")]
fn when_accepts_and_finishes_freeform(world: &mut ApplicationWorld) {
    click_torus_control(world, "OK");
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform authoring context after accepting torus"
    );
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the generated form appears in the browser")]
fn then_generated_form_appears_in_browser(world: &mut ApplicationWorld) {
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
        "expected at least one solid body after finishing torus form"
    );
}

#[given("a torus form is created and finished")]
fn given_torus_form_created_and_finished(world: &mut ApplicationWorld) {
    given_torus_preview_placed_xy_8_4(world);
    when_accepts_and_finishes_freeform(world);
    then_returns_to_3d_model_with_solid_body(world);
}

#[when("the user opens the form for Freeform editing")]
fn when_opens_form_for_freeform_editing(world: &mut ApplicationWorld) {
    reopen_form1_for_editing(world);
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
}

#[when("starts Torus, selects XZ Plane, and specifies a center")]
fn when_starts_torus_xz_and_center(world: &mut ApplicationWorld) {
    open_torus_command(world);
    expand_origin_and_click_plane(world, "XZPlane");
    click_viewport_center(world);
}

#[when("the user changes Radius from 50 mm to 80 mm and Ring from 12 mm to 25 mm")]
fn when_changes_radius_80_and_ring_25(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Radius", "80 mm");
    replace_field_below_label(world, "Ring", "25 mm");
}

#[then("the preview grows and its tube becomes thicker")]
fn then_preview_grows_and_tube_thicker(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_torus_preview
        .expect("expected torus preview after Radius=80mm, Ring=25mm");
    assert!(
        (preview.request.radius_cm - 8.0).abs() < 1e-3,
        "expected 8.0 cm radius, got {}",
        preview.request.radius_cm
    );
    assert!(
        (preview.request.ring_cm - 2.5).abs() < 1e-3,
        "expected 2.5 cm ring, got {}",
        preview.request.ring_cm
    );
    let spans = purple_spans(world);
    // On XZ Plane with 2-level Catmull-Clark on an 8x4 cage:
    // outer span in X/Z grows from ~10.5 cm to ~17.66 cm;
    // tube thickness along Y normal grows from ~1.65 cm (Ring=12mm) to ~3.44 cm (Ring=25mm).
    assert!(
        spans[0] > 16.0 && spans[2] > 16.0,
        "expected grown torus outer span > 16 cm in X and Z, saw {spans:?}"
    );
    assert!(
        spans[1] > 3.0,
        "expected thicker torus tube span > 3 cm along Y normal, saw {spans:?}"
    );
}

#[when("the user enables Y and Z Symmetry")]
fn when_enables_y_and_z_symmetry(world: &mut ApplicationWorld) {
    click_torus_control(world, "Y Symmetry");
    click_torus_control(world, "Z Symmetry");
}

#[then("both controls are checked and symmetry indicators appear")]
fn then_both_controls_checked_and_indicators_appear(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_torus_preview
        .expect("expected torus preview state");
    assert!(preview.request.symmetry_y, "expected Y Symmetry checked");
    assert!(preview.request.symmetry_z, "expected Z Symmetry checked");
    let blue_tris = count_color_triangles(world, BLUE_SYMMETRY);
    assert!(
        blue_tris >= 4,
        "expected both Y and Z blue symmetry planes (>= 4 tris), saw {blue_tris}"
    );
}
