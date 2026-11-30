// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/smooth` native BDD scenarios.
use super::horizontal_fixtures::{open_fixture_with_sketch, sketch_pixel, synthetic_click};
use super::*;
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
struct SmoothScratch {
    initial_geometry: Option<Sketch2D>,
    reshaped_geometry: Option<Sketch2D>,
    hovered_tooltip: Option<String>,
}

thread_local! {
    static SMOOTH_SCRATCH: RefCell<SmoothScratch> = RefCell::new(SmoothScratch::default());
}

pub(super) fn save_initial_geometry(geometry: Sketch2D) {
    SMOOTH_SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.initial_geometry = Some(geometry);
        s.reshaped_geometry = None;
    });
}

pub(super) fn initial_geometry() -> Sketch2D {
    SMOOTH_SCRATCH.with(|cell| {
        cell.borrow()
            .initial_geometry
            .clone()
            .expect("expected saved initial geometry")
    })
}

pub(super) fn save_reshaped_geometry(geometry: Sketch2D) {
    SMOOTH_SCRATCH.with(|cell| cell.borrow_mut().reshaped_geometry = Some(geometry));
}

pub(super) fn reshaped_geometry() -> Sketch2D {
    SMOOTH_SCRATCH.with(|cell| {
        cell.borrow()
            .reshaped_geometry
            .clone()
            .expect("expected saved reshaped geometry")
    })
}

pub(super) fn save_tooltip(text: String) {
    SMOOTH_SCRATCH.with(|cell| cell.borrow_mut().hovered_tooltip = Some(text));
}

pub(super) fn last_tooltip() -> String {
    SMOOTH_SCRATCH.with(|cell| {
        cell.borrow()
            .hovered_tooltip
            .clone()
            .expect("expected captured Smooth tooltip")
    })
}

pub(super) fn open_smooth_fixture(world: &mut ApplicationWorld, relative: &str) {
    open_fixture_with_sketch(world, relative);
    save_initial_geometry(world.edited_geometry());
}

pub(super) fn smooth_ribbon_point(world: &mut ApplicationWorld) -> [i32; 2] {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.pump(Vec::new());
    if !world.shows("Smooth (G2)") {
        let point = diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Constrain")
                .center(),
        );
        synthetic_click(world, point);
    }
    diagnostics::pointer_pixels(world.run("Smooth (G2)").center())
}

pub(super) fn hover_smooth_control(world: &mut ApplicationWorld) -> String {
    let pos = smooth_ribbon_point(world);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    let tip = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let t = run.text.to_lowercase();
            t.contains("smooth") || t.contains("curvature")
        })
        .map(|run| run.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    save_tooltip(tip.clone());
    // Move pointer away so the tooltip dismisses before a subsequent button click.
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: [4, 4],
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    tip
}

pub(super) fn invoke_smooth(world: &mut ApplicationWorld) {
    let pos = smooth_ribbon_point(world);
    world.pump(vec![ViewportEvent::Focus(true)]);
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Smooth)
    );
}

pub(super) fn invoke_fix(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.pump(Vec::new());
    if !world.shows("Fix") {
        let point = diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Constrain")
                .center(),
        );
        synthetic_click(world, point);
    }
    let pos = diagnostics::pointer_pixels(world.run("Fix").center());
    world.pump(vec![ViewportEvent::Focus(true)]);
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Fix)
    );
}

pub(super) fn spline_interior_pixel(
    world: &mut ApplicationWorld,
    spline_id: SketchEntityId,
    fraction: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let spline = geometry.spline(spline_id).expect("expected sketch spline");
    let pts: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .map(|id| geometry.point(*id).unwrap().position)
        .collect();
    assert!(pts.len() >= 3, "expected at least 3 spline fit points");
    // Evaluate quadratic Bezier/Lagrange curve at `fraction` in (0, 1) using chord parameterization.
    let h0 = (pts[1][0] - pts[0][0]).hypot(pts[1][1] - pts[0][1]);
    let h1 = (pts[2][0] - pts[1][0]).hypot(pts[2][1] - pts[1][1]);
    let s = (h0 / (h0 + h1)).clamp(0.1, 0.9);
    let t = fraction;
    let l0 = (t - s) * (t - 1.0) / s;
    let l1 = t * (t - 1.0) / (s * (s - 1.0));
    let l2 = t * (t - s) / (1.0 - s);
    let at = [
        l0 * pts[0][0] + l1 * pts[1][0] + l2 * pts[2][0],
        l0 * pts[0][1] + l1 * pts[1][1] + l2 * pts[2][1],
    ];
    sketch_pixel(world, at)
}

pub(super) fn spline_points(geometry: &Sketch2D, id: SketchEntityId) -> Vec<[f64; 2]> {
    geometry
        .spline(id)
        .expect("expected sketch spline")
        .points()
        .iter()
        .map(|pid| geometry.point(*pid).unwrap().position)
        .collect()
}

pub(super) fn max_point_delta(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]))
        .fold(0.0, f64::max)
}

pub(super) fn smooth_constraints(geometry: &Sketch2D) -> Vec<SketchConstraintId> {
    geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Smooth { .. }))
        .map(|c| c.id)
        .collect()
}

pub(super) fn smooth_glyph_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    world.pump(Vec::new());
    let run = world.run("G2");
    diagnostics::pointer_pixels(run.center())
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn press_shortcut(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    world.key(key, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn apply_smooth_to_splines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let a = geometry.splines()[0].id();
    let b = geometry.splines()[1].id();
    invoke_smooth(world);
    let px_a = spline_interior_pixel(world, a, 0.75);
    let px_b = spline_interior_pixel(world, b, 0.15);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
    world.pump(Vec::new());
    save_reshaped_geometry(world.edited_geometry());
}
