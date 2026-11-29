// SPDX-License-Identifier: GPL-2.0-only
//! Shared Perpendicular helpers, fixture openers, and scenarios 01 & 03.
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, sketch_pixel, synthetic_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

#[derive(Default)]
struct PerpendicularScratch {
    initial_angle_deg: Option<f64>,
    committed_geometry: Option<Sketch2D>,
    undone_geometry: Option<Sketch2D>,
    redone_geometry: Option<Sketch2D>,
    undone_glyph_count: usize,
    redone_glyph_count: usize,
}

thread_local! {
    static SCRATCH: RefCell<PerpendicularScratch> = RefCell::new(PerpendicularScratch::default());
}

pub(super) fn record_initial_angle(angle: f64) {
    SCRATCH.with(|cell| cell.borrow_mut().initial_angle_deg = Some(angle));
}

pub(super) fn record_committed_geometry(geometry: Sketch2D) {
    SCRATCH.with(|cell| cell.borrow_mut().committed_geometry = Some(geometry));
}

pub(super) fn committed_geometry() -> Sketch2D {
    SCRATCH.with(|cell| {
        cell.borrow()
            .committed_geometry
            .clone()
            .expect("expected committed geometry")
    })
}

pub(super) fn record_undo_redo_geometries(undone: Sketch2D, redone: Sketch2D) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.undone_geometry = Some(undone);
        s.redone_geometry = Some(redone);
    });
}

pub(super) fn undo_redo_geometries() -> (Sketch2D, Sketch2D) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        (
            s.undone_geometry.clone().expect("expected undone geometry"),
            s.redone_geometry.clone().expect("expected redone geometry"),
        )
    })
}

pub(super) fn record_undo_redo_glyph_counts(undone: usize, redone: usize) {
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.undone_glyph_count = undone;
        s.redone_glyph_count = redone;
    });
}

pub(super) fn undo_redo_glyph_counts() -> (usize, usize) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        (s.undone_glyph_count, s.redone_glyph_count)
    })
}

pub(super) fn invoke_constraint(
    world: &mut ApplicationWorld,
    label: &str,
    expected: oblikovati_gui::GuiSketchConstraint,
) {
    let ribbon_has_label = world.window_text("##application-ribbon").contains(label);
    let pos = if ribbon_has_label {
        diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", label).center())
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", label)
                .center(),
        )
    };
    synthetic_click(world, pos);
    assert_eq!(world.state().active_sketch_constraint, Some(expected));
}

pub(super) fn invoke_perpendicular(world: &mut ApplicationWorld) {
    invoke_constraint(
        world,
        "Perpendicular",
        oblikovati_gui::GuiSketchConstraint::Perpendicular,
    );
}

pub(super) fn invoke_parallel(world: &mut ApplicationWorld) {
    invoke_constraint(
        world,
        "Parallel",
        oblikovati_gui::GuiSketchConstraint::Parallel,
    );
}

pub(super) fn line_unit_dir(geometry: &Sketch2D, id: SketchEntityId) -> [f64; 2] {
    let line = geometry.line(id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    assert!(len > 1e-9, "expected non-degenerate line {id:?}");
    [dx / len, dy / len]
}

pub(super) fn line_length_mm(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let line = geometry.line(id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0
}

pub(super) fn lines_angle_deg(
    geometry: &Sketch2D,
    first: SketchEntityId,
    second: SketchEntityId,
) -> f64 {
    let u = line_unit_dir(geometry, first);
    let v = line_unit_dir(geometry, second);
    let dot = (u[0] * v[0] + u[1] * v[1]).abs().clamp(0.0, 1.0);
    dot.acos().to_degrees()
}

pub(super) fn lines_are_perpendicular(
    geometry: &Sketch2D,
    first: SketchEntityId,
    second: SketchEntityId,
) -> bool {
    (lines_angle_deg(geometry, first, second) - 90.0).abs() < 1e-3
}

pub(super) fn lines_are_parallel(
    geometry: &Sketch2D,
    first: SketchEntityId,
    second: SketchEntityId,
) -> bool {
    lines_angle_deg(geometry, first, second).abs() < 1e-3
}

pub(super) fn perpendicular_glyph_count(world: &ApplicationWorld) -> usize {
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == "Perp")
        .count()
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        world.escape();
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_none(),
        "expected Measure window to close"
    );
}

pub(super) fn select_both_lines_in_measure(world: &mut ApplicationWorld) {
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(lines.len(), 2, "expected two sketch lines for Measure");
    let first = line_fraction_pixel(world, lines[0], 0.35);
    let second = line_fraction_pixel(world, lines[1], 0.65);
    synthetic_click(world, first);
    synthetic_click(world, second);
}

pub(super) fn ellipse_boundary_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    let center = geometry.point(ellipse.center()).unwrap().position;
    let axis = ellipse.major_axis();
    let len = axis[0].hypot(axis[1]);
    let ux = axis[0] / len;
    let uy = axis[1] / len;
    let r = ellipse.radii()[0];
    sketch_pixel(world, [center[0] + ux * r, center[1] + uy * r])
}

// Fixture openers
#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/oblique-lines.opd");
}

#[given("`fixtures/cad/perpendicular/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/perpendicular/related-lines.opd");
}

#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
fn open_oblique_preserved_lengths(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/collinear/oblique-preserved-lengths.opd",
    );
}

#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/fixed-lines.opd");
}

#[given("`fixtures/cad/parallel/fixed-line-ellipse.opd` is open with Sketch1 being edited")]
fn open_fixed_line_ellipse(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/parallel/fixed-line-ellipse.opd");
}

// perpendicular-01
#[given("two free line segments are initially nonperpendicular")]
fn verify_two_free_nonperpendicular_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    let angle = lines_angle_deg(&geometry, geometry.lines()[0].id, geometry.lines()[1].id);
    assert!(
        (angle - 90.0).abs() > 1.0,
        "expected initially nonperpendicular lines, got angle {angle:.2} deg"
    );
    record_initial_angle(angle);
}

#[when("the user invoke Perpendicular and select both line interiors")]
fn invoke_perpendicular_select_both_interiors(world: &mut ApplicationWorld) {
    invoke_perpendicular(world);
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(lines.len(), 2);
    let first = line_fraction_pixel(world, lines[0], 0.35);
    let second = line_fraction_pixel(world, lines[1], 0.65);
    synthetic_click(world, first);
    synthetic_click(world, second);
}

#[then("the first line rotates and paired Perpendicular glyphs appear")]
fn first_line_rotates_and_paired_glyphs_appear(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let lines = geometry.lines();
    assert!(
        lines_are_perpendicular(&geometry, lines[0].id, lines[1].id),
        "expected lines to become perpendicular, got {:.2} deg",
        lines_angle_deg(&geometry, lines[0].id, lines[1].id)
    );
    assert!(geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines {
                relation: LineRelation::Perpendicular,
                ..
            }
        )
    }));
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let old_dir = line_unit_dir(before, lines[0].id);
    let new_dir = line_unit_dir(&geometry, lines[0].id);
    assert!(
        (old_dir[0] * new_dir[0] + old_dir[1] * new_dir[1]).abs() < 0.99,
        "expected first line to rotate"
    );
    assert_eq!(
        perpendicular_glyph_count(world),
        2,
        "expected paired Perpendicular glyphs"
    );
}

#[then("the command requests its first curve again")]
fn command_requests_first_curve_again(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Perpendicular)
    );
    world.expect_status("Perpendicular: Select first line or ellipse axis");
}

// perpendicular-03
#[when("the user invoke Perpendicular and select only the upper line")]
fn invoke_perpendicular_select_upper_only(world: &mut ApplicationWorld) {
    invoke_perpendicular(world);
    let upper = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, upper, 0.35);
    synthetic_click(world, pixel);
}

#[then("the second line or ellipse axis is requested")]
fn second_line_or_ellipse_axis_requested(world: &mut ApplicationWorld) {
    world.expect_status("Perpendicular: Select second line or ellipse axis");
}

#[then("the selected upper line is highlighted blue")]
fn selected_upper_line_highlighted_blue(world: &mut ApplicationWorld) {
    let upper = world.edited_geometry().lines()[0].id;
    let selected: Vec<SketchEntityId> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, entity)| *entity)
        .collect();
    assert_eq!(selected, vec![upper]);
}

#[then("both original slopes remain unchanged")]
fn both_original_slopes_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    for line in before.lines() {
        let old_dir = line_unit_dir(before, line.id);
        let new_dir = line_unit_dir(&current, line.id);
        assert!(
            (old_dir[0] - new_dir[0]).abs() < 1e-6 && (old_dir[1] - new_dir[1]).abs() < 1e-6,
            "expected line {:?} slope unchanged",
            line.id
        );
    }
}
