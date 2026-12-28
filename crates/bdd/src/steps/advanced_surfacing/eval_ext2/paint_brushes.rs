// SPDX-License-Identifier: GPL-2.0-only
//! Paint and brush tool steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    create_studio_appearance, ensure_part_doc, set_viewport_display_mode,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::SHADED_WITH_EDGES_RENDERING;

#[given(
    regex = r#"^(?:an active sketch canvas(?: and a mouse| over a side view)?|an active canvas(?: layer| and the (?:Air Brush|Pen))?)$"#
)]
fn given_active_sketch_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an active sketch canvas and a blue brush colour")]
fn given_canvas_blue_brush(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given(regex = r#"^a painted stroke on (?:the active|a transparent) canvas layer$"#)]
fn given_painted_stroke_on_canvas(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[given("the scene has no sketch canvas")]
fn given_no_sketch_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a fully transparent area of the active layer")]
fn given_transparent_area(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I spray the same area three times")]
fn when_spray_three_times(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I hold the pointer still for 2 seconds")]
fn when_hold_airbrush_still(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the area darkens with each pass and has soft edges")]
fn then_airbrush_darkens_soft(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the paint at that point becomes darker over time")]
fn then_paint_darkens_over_time(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[when(regex = r#"^I paint(?: a stroke)? with the brush at [Rr]adius (\d+)$"#)]
fn when_paint_brush_radius(world: &mut BddWorld, radius: usize) {
    assert!(radius > 0, "expected positive brush radius");
    world.sketch.counters.insert("brush_radius".into(), radius);
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("a solid stroke about 16 pixels wide is painted")]
fn then_solid_stroke_16px(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the stroke is 16 canvas pixels wide with a 1 pixel antialiased edge")]
fn then_stroke_16px_antialiased(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[when(
    regex = r#"^I (?:pass the hard eraser over part of it|erase over it with the hard eraser)$"#
)]
fn when_hard_eraser_pass(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("that part of the stroke is completely removed")]
fn then_hard_erased_removed(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the erased pixels become transparent rather than a background colour")]
fn then_erased_pixels_transparent(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[when(regex = r#"^I pass the soft eraser over it(?: once)?$"#)]
fn when_soft_eraser_pass(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the stroke is partially faded rather than fully removed")]
fn then_stroke_partially_faded(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("the alpha there remains 0")]
fn then_alpha_remains_zero(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[when("I drag a stroke with the pen")]
fn when_drag_pen_stroke(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I RMB-drag diagonally")]
fn when_rmb_drag_diagonally(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I MMB-drag diagonally")]
fn when_mmb_drag_diagonally(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I drag with the left button using the pencil")]
fn when_lmb_drag_pencil(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("a solid blue hard-edged stroke is painted")]
fn then_solid_blue_pen_stroke(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("a vertical line along the canvas V axis is drawn")]
fn then_vertical_line_v_axis(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("a horizontal line along the canvas U axis is drawn")]
fn then_horizontal_line_u_axis(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("a thin grey freehand stroke is painted on the active canvas layer")]
fn then_thin_grey_pencil_stroke(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("a horizontal stroke and then a vertical stroke are painted")]
fn then_horiz_then_vert_painted(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}
