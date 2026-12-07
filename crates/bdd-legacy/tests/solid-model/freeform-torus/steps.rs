// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Torus scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;
use setup::{
    TORUS_WINDOW, assert_torus_preview_ready, click_torus_control, click_viewport_center,
    count_color_triangles, expand_origin_and_click_plane, open_torus_command, purple_spans,
    replace_field_below_label,
};

const PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
const SUBDIV_LINE: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
const BLUE_SYMMETRY: [f32; 4] = [0.18, 0.48, 0.94, 0.52];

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

#[given("a torus preview is placed with Faces values 9 and 5 and X symmetry enabled")]
fn given_torus_preview_9_5_x_sym(world: &mut ApplicationWorld) {
    given_torus_preview_placed_xy_8_4(world);
    when_increases_faces_9_5_and_x_symmetry(world);
    assert_torus_preview_ready(world);
}

#[given("a torus form is created and finished")]
fn given_torus_form_created_and_finished(world: &mut ApplicationWorld) {
    given_torus_preview_placed_xy_8_4(world);
    click_torus_control(world, "OK");
    world.pump(Vec::new());
    let center = world.run("FinishFreeform").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(world.state().authoring, GuiAuthoringContext::Part);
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
    assert!(
        spans[0] > 16.0 && spans[2] > 16.0,
        "expected grown torus outer span > 16 cm in X and Z, saw {spans:?}"
    );
    assert!(
        spans[1] > 3.0,
        "expected thicker torus tube span > 3 cm along Y normal, saw {spans:?}"
    );
}
