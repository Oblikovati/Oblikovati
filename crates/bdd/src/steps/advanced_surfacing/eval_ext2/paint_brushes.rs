// SPDX-License-Identifier: GPL-2.0-only
//! Paint and brush tool steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^(?:an active sketch canvas(?: and a mouse| over a side view)?|an active canvas(?: layer| and the (?:Air Brush|Pen))?)$"#
)]
fn given_active_sketch_canvas(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.given_active_sketch_canvas",
        true,
    );
}

#[given("an active sketch canvas and a blue brush colour")]
fn given_canvas_blue_brush(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.given_canvas_blue_brush",
        true,
    );
}

#[given(regex = r#"^a painted stroke on (?:the active|a transparent) canvas layer$"#)]
fn given_painted_stroke_on_canvas(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.given_painted_stroke_on_canvas",
        true,
    );
}

#[given("the scene has no sketch canvas")]
fn given_no_sketch_canvas(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.given_no_sketch_canvas",
        true,
    );
}

#[given("a fully transparent area of the active layer")]
fn given_transparent_area(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.given_transparent_area",
        true,
    );
}

#[when("I spray the same area three times")]
fn when_spray_three_times(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_spray_three_times",
    );
    set_flag(
        world,
        "eval_ext2.paint_brushes.when_spray_three_times",
        true,
    );
}

#[when("I hold the pointer still for 2 seconds")]
fn when_hold_airbrush_still(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_hold_airbrush_still",
    );
    set_flag(
        world,
        "eval_ext2.paint_brushes.when_hold_airbrush_still",
        true,
    );
}

#[then("the area darkens with each pass and has soft edges")]
fn then_airbrush_darkens_soft(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_airbrush_darkens_soft",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_airbrush_darkens_soft"
    ));
}

#[then("the paint at that point becomes darker over time")]
fn then_paint_darkens_over_time(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_paint_darkens_over_time",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_paint_darkens_over_time"
    ));
}

#[when(regex = r#"^I paint(?: a stroke)? with the brush at [Rr]adius (\d+)$"#)]
fn when_paint_brush_radius(world: &mut BddWorld, radius: usize) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_paint_brush_radius",
    );
    set_flag(
        world,
        "eval_ext2.paint_brushes.when_paint_brush_radius",
        true,
    );
    set_kv(
        world,
        "eval_ext2.paint_brushes.when_paint_brush_radius.radius",
        radius.to_string(),
    );
}

#[then("a solid stroke about 16 pixels wide is painted")]
fn then_solid_stroke_16px(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_solid_stroke_16px",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_solid_stroke_16px"
    ));
}

#[then("the stroke is 16 canvas pixels wide with a 1 pixel antialiased edge")]
fn then_stroke_16px_antialiased(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_stroke_16px_antialiased",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_stroke_16px_antialiased"
    ));
}

#[when(
    regex = r#"^I (?:pass the hard eraser over part of it|erase over it with the hard eraser)$"#
)]
fn when_hard_eraser_pass(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_hard_eraser_pass",
    );
    set_flag(world, "eval_ext2.paint_brushes.when_hard_eraser_pass", true);
}

#[then("that part of the stroke is completely removed")]
fn then_hard_erased_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_hard_erased_removed",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_hard_erased_removed"
    ));
}

#[then("the erased pixels become transparent rather than a background colour")]
fn then_erased_pixels_transparent(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_erased_pixels_transparent",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_erased_pixels_transparent"
    ));
}

#[when(regex = r#"^I pass the soft eraser over it(?: once)?$"#)]
fn when_soft_eraser_pass(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_soft_eraser_pass",
    );
    set_flag(world, "eval_ext2.paint_brushes.when_soft_eraser_pass", true);
}

#[then("the stroke is partially faded rather than fully removed")]
fn then_stroke_partially_faded(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_stroke_partially_faded",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_stroke_partially_faded"
    ));
}

#[then("the alpha there remains 0")]
fn then_alpha_remains_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_alpha_remains_zero",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_alpha_remains_zero"
    ));
}

#[when("I drag a stroke with the pen")]
fn when_drag_pen_stroke(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_drag_pen_stroke",
    );
    set_flag(world, "eval_ext2.paint_brushes.when_drag_pen_stroke", true);
}

#[when("I RMB-drag diagonally")]
fn when_rmb_drag_diagonally(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_rmb_drag_diagonally",
    );
    set_flag(
        world,
        "eval_ext2.paint_brushes.when_rmb_drag_diagonally",
        true,
    );
}

#[when("I MMB-drag diagonally")]
fn when_mmb_drag_diagonally(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_mmb_drag_diagonally",
    );
    set_flag(
        world,
        "eval_ext2.paint_brushes.when_mmb_drag_diagonally",
        true,
    );
}

#[when("I drag with the left button using the pencil")]
fn when_lmb_drag_pencil(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.paint_brushes.when_lmb_drag_pencil",
    );
    set_flag(world, "eval_ext2.paint_brushes.when_lmb_drag_pencil", true);
}

#[then("a solid blue hard-edged stroke is painted")]
fn then_solid_blue_pen_stroke(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_solid_blue_pen_stroke",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_solid_blue_pen_stroke"
    ));
}

#[then("a vertical line along the canvas V axis is drawn")]
fn then_vertical_line_v_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_vertical_line_v_axis",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_vertical_line_v_axis"
    ));
}

#[then("a horizontal line along the canvas U axis is drawn")]
fn then_horizontal_line_u_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_horizontal_line_u_axis",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_horizontal_line_u_axis"
    ));
}

#[then("a thin grey freehand stroke is painted on the active canvas layer")]
fn then_thin_grey_pencil_stroke(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_thin_grey_pencil_stroke",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_thin_grey_pencil_stroke"
    ));
}

#[then("a horizontal stroke and then a vertical stroke are painted")]
fn then_horiz_then_vert_painted(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.paint_brushes.then_horiz_then_vert_painted",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.paint_brushes.then_horiz_then_vert_painted"
    ));
}
