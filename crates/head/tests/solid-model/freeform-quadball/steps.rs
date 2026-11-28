// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Quadball scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    QUADBALL_WINDOW, assert_quadball_preview_ready, click_dialog_control, click_model_point,
    count_color_triangles, create_default_box_and_keep_editing, expand_origin_and_click_plane,
    open_quadball_command, place_quadball_preview, purple_z_span, replace_quadball_field,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const BLUE_GUIDE_PLANE: [f32; 4] = [0.20, 0.52, 0.96, 0.45];
const SYMMETRY_EDGE: [f32; 4] = [0.12, 0.72, 1.0, 1.0];

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn given_creates_default_freeform_box(world: &mut ApplicationWorld) {
    create_default_box_and_keep_editing(world);
}

#[given("the freeform is being edited")]
fn given_freeform_is_being_edited(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing environment active"
    );
    world.expect_text("FinishFreeform");
}

#[when("the user opens the Quadball command")]
fn when_opens_quadball_command(world: &mut ApplicationWorld) {
    open_quadball_command(world);
}

#[then("Radius is 50 mm and Faces is 2 Span")]
fn then_default_radius_and_faces(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(QUADBALL_WINDOW));
    assert!(
        text.contains("50mm"),
        "expected 50 mm in Quadball dialog, saw {text}"
    );
    assert!(
        text.contains("2Span"),
        "expected 2 Span in Quadball dialog, saw {text}"
    );
}

#[then("X, Y and Z symmetry are cleared")]
fn then_xyz_symmetry_cleared(world: &mut ApplicationWorld) {
    assert_eq!(
        count_color_triangles(world, BLUE_GUIDE_PLANE),
        0,
        "expected no blue guide planes while X/Y/Z symmetry are cleared"
    );
    assert_eq!(
        count_color_triangles(world, SYMMETRY_EDGE),
        0,
        "expected no highlighted symmetry edges while X/Y/Z symmetry are cleared"
    );
}

#[then("OK is disabled before placement")]
fn then_ok_disabled_before_placement(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before Quadball placement"
    );
}

#[when("the user selects XY Plane and specifies a center")]
fn when_selects_xy_and_center(world: &mut ApplicationWorld) {
    expand_origin_and_click_plane(world, "XYPlane");
    click_model_point(world, [1.0, 0.0, 0.0]);
}

#[then("the preview appears and OK becomes available")]
fn then_preview_appears_and_ok_available(world: &mut ApplicationWorld) {
    assert_quadball_preview_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    // Box (768 tris) + Quadball 2-Span (768 tris) > 1000 purple triangles.
    assert!(
        count_color_triangles(world, PURPLE) > 1000,
        "expected purple Quadball preview triangles"
    );
}

#[given("a Quadball preview is placed on XY Plane with Faces set to 2 Span")]
#[given("a Quadball preview is placed with symmetry cleared")]
#[given("a Quadball preview is placed with radius 50 mm")]
fn given_quadball_preview_on_xy(world: &mut ApplicationWorld) {
    place_quadball_preview(world, "XYPlane");
}

#[when("the user increases Faces to 3")]
fn when_increases_faces_to_3(world: &mut ApplicationWorld) {
    click_dialog_control(world, QUADBALL_WINDOW, "+");
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected preview after increasing Faces");
    assert_eq!(preview.request.faces, 3);
}

#[then("Faces displays 3 Span")]
fn then_faces_displays_3_span(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(QUADBALL_WINDOW));
    assert!(
        text.contains("3Span"),
        "expected 3 Span in Quadball dialog, saw {text}"
    );
}

#[then("the preview grid changes")]
fn then_preview_grid_changes(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected preview state");
    assert_eq!(preview.request.faces, 3);
    // Box (384 subdiv tris) + Quadball 3-Span (108 cage edges * 4 segs * 2 tris = 864) > 1100.
    // (Quadball 2-Span is only 48 * 8 = 384 -> total 768.)
    let subdiv_tris = count_color_triangles(world, SUBDIV_LINE);
    assert!(
        subdiv_tris >= 1100,
        "expected grid subdivision triangles to increase for 3 Span, saw {subdiv_tris}"
    );
}

#[when("the user enables X, Y and Z symmetry in sequence")]
fn when_enables_xyz_symmetry_in_sequence(world: &mut ApplicationWorld) {
    assert_eq!(count_color_triangles(world, BLUE_GUIDE_PLANE), 0);
    assert_eq!(count_color_triangles(world, SYMMETRY_EDGE), 0);

    click_dialog_control(world, QUADBALL_WINDOW, "X");
    assert_eq!(count_color_triangles(world, BLUE_GUIDE_PLANE), 2);
    assert_eq!(count_color_triangles(world, SYMMETRY_EDGE), 64);

    click_dialog_control(world, QUADBALL_WINDOW, "Y");
    assert_eq!(count_color_triangles(world, BLUE_GUIDE_PLANE), 4);
    assert_eq!(count_color_triangles(world, SYMMETRY_EDGE), 128);

    click_dialog_control(world, QUADBALL_WINDOW, "Z");
}

#[then("the corresponding blue guide planes and highlighted symmetry edges appear cumulatively")]
fn then_blue_guides_and_symmetry_edges_cumulative(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected preview state");
    assert!(preview.request.symmetry_x, "expected X symmetry enabled");
    assert!(preview.request.symmetry_y, "expected Y symmetry enabled");
    assert!(preview.request.symmetry_z, "expected Z symmetry enabled");
    assert_eq!(
        count_color_triangles(world, BLUE_GUIDE_PLANE),
        6,
        "expected 3 blue guide planes (6 triangles)"
    );
    assert_eq!(
        count_color_triangles(world, SYMMETRY_EDGE),
        192,
        "expected 3 highlighted symmetry edge loops (192 triangles)"
    );
}

#[when("the user replaces the radius with 30 mm")]
fn when_replaces_radius_with_30_mm(world: &mut ApplicationWorld) {
    let before = purple_z_span(world);
    assert!(
        before > 9.0,
        "expected initial 50 mm radius Quadball Z span > 9 cm, saw {before}"
    );
    replace_quadball_field(world, "Radius", "30 mm");
}

#[then("the preview becomes smaller")]
fn then_preview_becomes_smaller(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected preview after Radius=30mm");
    assert!(
        (preview.request.radius_cm - 3.0).abs() < 1e-3,
        "expected 3.0 cm radius, got {}",
        preview.request.radius_cm
    );
    let after = purple_z_span(world);
    assert!(
        after < 7.0 && after > 5.0,
        "expected smaller 30 mm radius Quadball Z span in (5, 7) cm, saw {after}"
    );
}

#[when("the user accepts the preview and finishes Freeform")]
fn when_accepts_preview_and_finishes_freeform(world: &mut ApplicationWorld) {
    click_dialog_control(world, QUADBALL_WINDOW, "OK");
    world.pump(Vec::new());
    let finish = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the generated form is available as a solid body")]
fn then_generated_form_available_as_solid_body(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.authoring,
        GuiAuthoringContext::Part,
        "expected Part context after Finish Freeform"
    );
    let browser = state.browser.expect("expected browser");
    assert_eq!(
        browser.bodies.len(),
        1,
        "expected 1 solid body after finishing Form1 with Box + Quadball, saw {:?}",
        browser.bodies
    );
}

#[given(
    "the freeform is open and an additional Quadball preview is placed on XZ Plane with Faces set to 2 Span"
)]
fn given_additional_quadball_preview_on_xz(world: &mut ApplicationWorld) {
    assert_eq!(world.state().authoring, GuiAuthoringContext::Freeform);
    place_quadball_preview(world, "XZPlane");
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected Quadball preview on XZ Plane");
    assert_eq!(preview.request.faces, 2);
}

#[when("the user clicks the Faces down arrow")]
#[when("the user clicks the down arrow again")]
fn when_clicks_faces_down_arrow(world: &mut ApplicationWorld) {
    click_dialog_control(world, QUADBALL_WINDOW, "-");
}

#[then("Faces displays 1 Span")]
#[then("the displayed value remains 1 Span")]
fn then_faces_displays_1_span(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(QUADBALL_WINDOW));
    assert!(
        text.contains("1Span"),
        "expected 1 Span in Quadball dialog, saw {text}"
    );
    let preview = world
        .state()
        .freeform_quadball_preview
        .expect("expected Quadball preview");
    assert_eq!(preview.request.faces, 1);
}

#[then("Freeform remains open")]
fn then_freeform_remains_open(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform environment to remain open after Cancel"
    );
    world.expect_text("FinishFreeform");
}
