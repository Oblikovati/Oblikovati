// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input, projection, overlay, and geometry inspection helpers for 3D Sketch Construction BDD.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{
    SpatialSketch, SpatialSketchArc, SpatialSketchControlVertexSpline, SpatialSketchLine,
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn wayland_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    wayland_click(world, pixel);
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

pub(super) fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn first_line(world: &mut ApplicationWorld) -> (SpatialSketch, SpatialSketchLine) {
    let sketch = active_spatial_sketch(world);
    let line = *sketch.lines().first().expect("expected a 3D line");
    (sketch, line)
}

pub(super) fn first_arc(world: &mut ApplicationWorld) -> (SpatialSketch, SpatialSketchArc) {
    let sketch = active_spatial_sketch(world);
    let arc = *sketch.arcs().first().expect("expected a 3D arc");
    (sketch, arc)
}

pub(super) fn first_spline(
    world: &mut ApplicationWorld,
) -> (SpatialSketch, SpatialSketchControlVertexSpline) {
    let sketch = active_spatial_sketch(world);
    let spline = sketch
        .splines()
        .first()
        .cloned()
        .expect("expected a 3D control-vertex spline");
    (sketch, spline)
}

pub(super) fn line_midpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("line endpoints");
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn arc_body_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_arc(world);
    let (center, start, _) = sketch.arc_points(&arc).expect("arc points");
    arc.point_at_fraction(center, start, 0.5)
}

pub(super) fn spline_body_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, spline) = first_spline(world);
    let positions = sketch
        .spline_control_positions(&spline)
        .expect("spline control positions");
    let pts = spline.sample_points(&positions, 32);
    pts[pts.len() / 2]
}

pub(super) fn spline_interior_vertex(
    world: &mut ApplicationWorld,
) -> (oblikovati_model::sketch::SketchEntityId, [f64; 3]) {
    let (sketch, spline) = first_spline(world);
    let id = *spline
        .interior_control_vertices()
        .first()
        .expect("expected interior control vertex");
    let pos = sketch.point(id).expect("vertex point").position;
    (id, pos)
}

pub(super) fn click_format_construction(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let run = world
        .run_in_window("##application-ribbon", "Construction")
        .clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn is_purple(c: &oblikovati_model::theme::Rgba) -> bool {
    c.r > 0.5 && c.g < 0.45 && c.b > 0.75
}

pub(super) fn is_cyan(c: &oblikovati_model::theme::Rgba) -> bool {
    c.r < 0.3 && c.g > 0.75 && c.b > 0.85
}

pub(super) fn is_blue(c: &oblikovati_model::theme::Rgba) -> bool {
    c.r < 0.35 && c.g > 0.4 && c.g < 0.7 && c.b > 0.85
}

pub(super) fn segment_matches_endpoints(seg: &[[f64; 3]; 2], a: [f64; 3], b: [f64; 3]) -> bool {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    if len_sq < 1e-9 {
        return false;
    }
    seg.iter().all(|p| {
        let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let t = (ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / len_sq;
        if !(-1e-3..=1.0 + 1e-3).contains(&t) {
            return false;
        }
        let proj = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
        let d2 = (p[0] - proj[0]).powi(2) + (p[1] - proj[1]).powi(2) + (p[2] - proj[2]).powi(2);
        d2 < 1e-4
    })
}
