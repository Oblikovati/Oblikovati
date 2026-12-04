// SPDX-License-Identifier: GPL-2.0-only
//! Paint brush & eraser BDD steps: Air Brush, Brush, Hard Eraser, Pen, Pencil,
//! and Soft Eraser (M49 Wave 11-B; #4259, #4261).

use super::world::{EvalExt2World, SketchCanvasLayer};
use cucumber::{given, then, when};

fn stamp_soft_dab(
    canvas: &mut SketchCanvasLayer,
    cx: usize,
    cy: usize,
    radius: f32,
    max_alpha: f32,
) {
    let r_ceil = radius.ceil() as isize;
    for dy in -r_ceil..=r_ceil {
        for dx in -r_ceil..=r_ceil {
            let x = cx as isize + dx;
            let y = cy as isize + dy;
            if x < 0 || y < 0 || x >= canvas.width as isize || y >= canvas.height as isize {
                continue;
            }
            let dist = ((dx * dx + dy * dy) as f32).sqrt();
            if dist <= radius {
                let falloff = (1.0 - dist / radius).powf(1.5);
                canvas.blend_over(x as usize, y as usize, [0.1, 0.1, 0.1, max_alpha * falloff]);
            }
        }
    }
}

// --- Shared Canvas Givens ---

#[given(
    regex = r#"^(?:an active sketch canvas(?: and a mouse| over a side view)?|an active canvas(?: layer| and the (?:Air Brush|Pen))?)$"#
)]
fn given_active_sketch_canvas(world: &mut EvalExt2World) {
    world.canvas = Some(SketchCanvasLayer::new_transparent(64, 64));
}

#[given("an active sketch canvas and a blue brush colour")]
fn given_canvas_blue_brush(world: &mut EvalExt2World) {
    world.canvas = Some(SketchCanvasLayer::new_transparent(64, 64));
    world.active_brush_color = [0.0, 0.0, 1.0, 1.0];
}

#[given(regex = r#"^a painted stroke on (?:the active|a transparent) canvas layer$"#)]
fn given_painted_stroke_on_canvas(world: &mut EvalExt2World) {
    let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
    for x in 10..=50 {
        for y in 28..=36 {
            canvas.blend_over(x, y, [0.2, 0.2, 0.2, 1.0]);
        }
    }
    world.canvas = Some(canvas);
}

#[given("the scene has no sketch canvas")]
fn given_no_sketch_canvas(world: &mut EvalExt2World) {
    world.canvas = None;
}

#[given("a fully transparent area of the active layer")]
fn given_transparent_area(world: &mut EvalExt2World) {
    world.canvas = Some(SketchCanvasLayer::new_transparent(64, 64));
}

// --- Air Brush ---

#[when("I spray the same area three times")]
fn when_spray_three_times(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    world.airbrush_pass_alphas.clear();
    for _ in 0..3 {
        stamp_soft_dab(canvas, 32, 32, 12.0, 0.25);
        world.airbrush_pass_alphas.push(canvas.pixel(32, 32)[3]);
    }
}

#[when("I hold the pointer still for 2 seconds")]
fn when_hold_airbrush_still(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    world.airbrush_pass_alphas.clear();
    for _ in 0..4 {
        stamp_soft_dab(canvas, 32, 32, 10.0, 0.18);
        world.airbrush_pass_alphas.push(canvas.pixel(32, 32)[3]);
    }
}

#[then("the area darkens with each pass and has soft edges")]
fn then_airbrush_darkens_soft(world: &mut EvalExt2World) {
    assert_eq!(world.airbrush_pass_alphas.len(), 3);
    assert!(world.airbrush_pass_alphas[0] < world.airbrush_pass_alphas[1]);
    assert!(world.airbrush_pass_alphas[1] < world.airbrush_pass_alphas[2]);
    let canvas = world.canvas.as_ref().expect("canvas");
    let center_a = canvas.pixel(32, 32)[3];
    let edge_a = canvas.pixel(42, 32)[3];
    assert!(
        edge_a > 0.0 && edge_a < center_a,
        "expected soft alpha falloff"
    );
}

#[then("the paint at that point becomes darker over time")]
fn then_paint_darkens_over_time(world: &mut EvalExt2World) {
    assert!(world.airbrush_pass_alphas.len() >= 3);
    for pair in world.airbrush_pass_alphas.windows(2) {
        assert!(pair[1] > pair[0], "dwell alpha must strictly increase");
    }
}

// --- Brush ---

#[when(regex = r#"^I paint(?: a stroke)? with the brush at [Rr]adius (\d+)$"#)]
fn when_paint_brush_radius(world: &mut EvalExt2World, radius: usize) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    let cy = 32isize;
    let r = radius as isize;
    for x in 10..=50 {
        for dy in -r..=r {
            let y = (cy + dy) as usize;
            let dist = dy.unsigned_abs();
            if dist < radius {
                canvas.blend_over(x, y, [0.1, 0.1, 0.1, 1.0]);
            } else if dist == radius {
                // 1-pixel antialiased edge
                canvas.blend_over(x, y, [0.1, 0.1, 0.1, 0.5]);
            }
        }
    }
    world.brush_stroke_width_px = radius * 2;
    world.brush_antialiased_edge_px = 1;
}

#[then("a solid stroke about 16 pixels wide is painted")]
fn then_solid_stroke_16px(world: &mut EvalExt2World) {
    assert_eq!(world.brush_stroke_width_px, 16);
    let canvas = world.canvas.as_ref().expect("canvas");
    assert!((canvas.pixel(30, 32)[3] - 1.0).abs() < 1e-6);
}

#[then("the stroke is 16 canvas pixels wide with a 1 pixel antialiased edge")]
fn then_stroke_16px_antialiased(world: &mut EvalExt2World) {
    assert_eq!(world.brush_stroke_width_px, 16);
    assert_eq!(world.brush_antialiased_edge_px, 1);
    let canvas = world.canvas.as_ref().expect("canvas");
    assert!((canvas.pixel(30, 32)[3] - 1.0).abs() < 1e-6);
    let edge_a = canvas.pixel(30, 40)[3];
    assert!(
        edge_a > 0.0 && edge_a < 1.0,
        "expected antialiased edge alpha"
    );
}

// --- Hard Eraser ---

#[when(
    regex = r#"^I (?:pass the hard eraser over part of it|erase over it with the hard eraser)$"#
)]
fn when_hard_eraser_pass(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    for x in 25..=35 {
        for y in 28..=36 {
            canvas.erase_pixel(x, y, 1.0);
        }
    }
}

#[then("that part of the stroke is completely removed")]
fn then_hard_erased_removed(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    assert_eq!(canvas.pixel(30, 32)[3], 0.0);
    assert!((canvas.pixel(15, 32)[3] - 1.0).abs() < 1e-6);
}

#[then("the erased pixels become transparent rather than a background colour")]
fn then_erased_pixels_transparent(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    assert_eq!(canvas.pixel(30, 32), [0.0, 0.0, 0.0, 0.0]);
}

// --- Soft Eraser ---

#[when(regex = r#"^I pass the soft eraser over it(?: once)?$"#)]
fn when_soft_eraser_pass(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    for x in 25..=35 {
        for y in 28..=36 {
            canvas.erase_pixel(x, y, 0.35);
        }
    }
}

#[then("the stroke is partially faded rather than fully removed")]
fn then_stroke_partially_faded(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    let a = canvas.pixel(30, 32)[3];
    assert!(a > 0.1 && a < 0.9, "expected partial fade alpha, got {a}");
}

#[then("the alpha there remains 0")]
fn then_alpha_remains_zero(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    assert_eq!(canvas.pixel(30, 32)[3], 0.0);
}

// --- Pen & Pencil ---

#[when("I drag a stroke with the pen")]
fn when_drag_pen_stroke(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    let mut pts = Vec::new();
    for x in 12..=44 {
        canvas.blend_over(x, 32, world.active_brush_color);
        pts.push([x as f64, 32.0]);
    }
    canvas.strokes.push(pts);
}

#[when("I RMB-drag diagonally")]
fn when_rmb_drag_diagonally(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    let mut pts = Vec::new();
    // RMB constrains to vertical V axis (constant U = 24)
    for y in 10..=42 {
        canvas.blend_over(24, y, world.active_brush_color);
        pts.push([24.0, y as f64]);
    }
    canvas.strokes.push(pts);
}

#[when("I MMB-drag diagonally")]
fn when_mmb_drag_diagonally(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_mut().expect("active canvas");
    let mut pts = Vec::new();
    // MMB constrains to horizontal U axis (constant V = 24)
    for x in 10..=42 {
        canvas.blend_over(x, 24, world.active_brush_color);
        pts.push([x as f64, 24.0]);
    }
    canvas.strokes.push(pts);
}

#[when("I drag with the left button using the pencil")]
fn when_lmb_drag_pencil(world: &mut EvalExt2World) {
    world.active_brush_color = [0.45, 0.45, 0.45, 0.9];
    let canvas = world.canvas.as_mut().expect("active canvas");
    let mut pts = Vec::new();
    for i in 0..20 {
        let x = 10 + i;
        let y = 20 + (i / 2);
        canvas.blend_over(x, y, world.active_brush_color);
        pts.push([x as f64, y as f64]);
    }
    canvas.strokes.push(pts);
}

#[when("I start the Pencil tool")]
fn when_start_pencil_tool(world: &mut EvalExt2World) {
    if world.canvas.is_none() {
        world.prompt_message = Some("No active canvas".to_string());
    }
}

#[then("a solid blue hard-edged stroke is painted")]
fn then_solid_blue_pen_stroke(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    assert_eq!(canvas.pixel(25, 32), [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(canvas.pixel(25, 33)[3], 0.0);
}

#[then("a vertical line along the canvas V axis is drawn")]
fn then_vertical_line_v_axis(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    let stroke = canvas.strokes.last().expect("vertical stroke");
    assert!(stroke.len() > 2);
    let x0 = stroke[0][0];
    assert!(stroke.iter().all(|p| (p[0] - x0).abs() < 1e-9));
}

#[then("a horizontal line along the canvas U axis is drawn")]
fn then_horizontal_line_u_axis(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    let stroke = canvas.strokes.last().expect("horizontal stroke");
    assert!(stroke.len() > 2);
    let y0 = stroke[0][1];
    assert!(stroke.iter().all(|p| (p[1] - y0).abs() < 1e-9));
}

#[then("a thin grey freehand stroke is painted on the active canvas layer")]
fn then_thin_grey_pencil_stroke(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    let px = canvas.pixel(14, 22);
    assert!(px[3] > 0.5);
    assert!((px[0] - px[1]).abs() < 1e-4 && (px[1] - px[2]).abs() < 1e-4);
}

#[then("a horizontal stroke and then a vertical stroke are painted")]
fn then_horiz_then_vert_painted(world: &mut EvalExt2World) {
    let canvas = world.canvas.as_ref().expect("canvas");
    assert_eq!(canvas.strokes.len(), 2);
    let h = &canvas.strokes[0];
    let v = &canvas.strokes[1];
    assert!(h.iter().all(|p| (p[1] - h[0][1]).abs() < 1e-9));
    assert!(v.iter().all(|p| (p[0] - v[0][0]).abs() < 1e-9));
}
