// SPDX-License-Identifier: GPL-2.0-only
//! Shared Parallel helpers and basic scenarios (parallel-01, parallel-03, parallel-05).
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, sketch_pixel, synthetic_click, synthetic_hover,
};
use super::vertical_fixtures::annotation_count;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct ParallelScratch {
    pub initial_angles: [f64; 2],
    pub ellipse_before_angle: Option<f64>,
    pub ellipse_after_angle: Option<f64>,
    pub undone_ellipse_angle: Option<f64>,
    pub redone_ellipse_angle: Option<f64>,
    pub undone_glyph_count: usize,
    pub redone_glyph_count: usize,
}

thread_local! {
    static SCRATCH: RefCell<ParallelScratch> = RefCell::new(ParallelScratch::default());
}

pub(super) fn with_scratch<R>(f: impl FnOnce(&mut ParallelScratch) -> R) -> R {
    SCRATCH.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn invoke_parallel(world: &mut ApplicationWorld) {
    let ribbon_has_parallel = world
        .window_text("##application-ribbon")
        .contains("Parallel");
    let pos = if ribbon_has_parallel {
        diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Parallel")
                .center(),
        )
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Parallel")
                .center(),
        )
    };
    synthetic_hover(world, pos);
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Parallel)
    );
}

pub(super) fn upper_and_lower_lines(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let mut lines: Vec<(SketchEntityId, f64)> = geometry
        .lines()
        .iter()
        .map(|line| {
            let a = geometry.point(line.endpoints[0]).unwrap().position;
            let b = geometry.point(line.endpoints[1]).unwrap().position;
            (line.id, (a[1] + b[1]) * 0.5)
        })
        .collect();
    assert!(lines.len() >= 2, "expected at least two sketch lines");
    lines.sort_by(|a, b| b.1.total_cmp(&a.1));
    (lines[0].0, lines[1].0)
}

pub(super) fn line_angle_deg(geometry: &Sketch2D, line_id: SketchEntityId) -> f64 {
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let mut deg = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees() % 180.0;
    if deg < 0.0 {
        deg += 180.0;
    }
    deg
}

pub(super) fn angle_diff_deg(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 180.0;
    d.min(180.0 - d)
}

pub(super) fn line_length_mm(geometry: &Sketch2D, line_id: SketchEntityId) -> f64 {
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0
}

pub(super) fn ellipse_major_angle_deg(geometry: &Sketch2D, ellipse_id: SketchEntityId) -> f64 {
    let ellipse = geometry.ellipse(ellipse_id).expect("expected ellipse");
    let [u, v] = ellipse.major_axis();
    let mut deg = v.atan2(u).to_degrees() % 180.0;
    if deg < 0.0 {
        deg += 180.0;
    }
    deg
}

pub(super) fn record_initial_line_angles(geometry: &Sketch2D) {
    let (upper, lower) = upper_and_lower_lines(geometry);
    let angles = [
        line_angle_deg(geometry, upper),
        line_angle_deg(geometry, lower),
    ];
    with_scratch(|s| s.initial_angles = angles);
}

pub(super) fn open_measure_and_pick_both_lines(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to open"
    );
    let (upper, lower) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    let p2 = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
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

pub(super) fn expect_parallel_first_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Parallel: Select first line or ellipse axis");
}

pub(super) fn glyph_centers(world: &ApplicationWorld, text: &str) -> Vec<[i32; 2]> {
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == text)
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .collect()
}

pub(super) fn line_midpoint_pixel(
    world: &mut ApplicationWorld,
    line_id: SketchEntityId,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let line = geometry.line(line_id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    sketch_pixel(world, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

// parallel-01 & parallel-03
#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/oblique-lines.opd");
    record_initial_line_angles(&world.edited_geometry());
}

#[given("two independent free lines have lengths 16.570 mm and 17.120 mm")]
fn verify_two_free_lines_lengths(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    assert!((line_length_mm(&geometry, upper) - 16.570).abs() < 0.01);
    assert!((line_length_mm(&geometry, lower) - 17.120).abs() < 0.01);
    assert!(geometry.constraints().is_empty());
}

#[when("the user invoke Parallel and select the upper then lower line interior")]
fn parallel_select_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let (upper, lower) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    let p2 = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
}

#[then("the first line rotates to match the second direction and paired Parallel glyphs appear")]
fn first_line_rotates_and_paired_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    let second_initial = with_scratch(|s| s.initial_angles[1]);
    let upper_now = line_angle_deg(&geometry, upper);
    let lower_now = line_angle_deg(&geometry, lower);
    assert!(
        angle_diff_deg(lower_now, second_initial) < 0.05,
        "expected second line direction {second_initial:.3} unchanged, got {lower_now:.3}"
    );
    assert!(
        angle_diff_deg(upper_now, lower_now) < 0.05,
        "expected first line ({upper_now:.3}) to match second ({lower_now:.3})"
    );
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::Lines {
            relation: LineRelation::Parallel,
            ..
        }
    )));
    assert_eq!(
        annotation_count(world, "//"),
        2,
        "expected paired Parallel glyphs"
    );
}

#[then("the relation remains")]
fn parallel_relation_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    if geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines {
                relation: LineRelation::Parallel,
                ..
            }
        )
    }) {
        let (upper, lower) = upper_and_lower_lines(&geometry);
        assert!(
            angle_diff_deg(
                line_angle_deg(&geometry, upper),
                line_angle_deg(&geometry, lower)
            ) < 0.05
        );
        return;
    }
    assert!(
        geometry.constraints().iter().any(|c| matches!(
            c.relation,
            PlanarConstraint::Coincident { .. } | PlanarConstraint::PointOnLine { .. }
        )),
        "expected Parallel or Coincident relation to remain"
    );
}

// parallel-03
#[when("the user invoke Parallel and select only the first line")]
fn parallel_select_only_first_line(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let (upper, _) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    synthetic_click(world, p1);
}

#[then("the second line or ellipse axis is requested")]
fn second_line_or_ellipse_axis_requested(world: &mut ApplicationWorld) {
    world.expect_status("Select second line or ellipse axis");
}

#[then("the original slopes remain unchanged")]
fn original_slopes_remain_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    let expected = with_scratch(|s| s.initial_angles);
    assert!(angle_diff_deg(line_angle_deg(&geometry, upper), expected[0]) < 0.05);
    assert!(angle_diff_deg(line_angle_deg(&geometry, lower), expected[1]) < 0.05);
    assert!(geometry.constraints().is_empty());
}

// parallel-05 & parallel-07
#[given("`fixtures/cad/parallel/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/parallel/related-lines.opd");
    record_initial_line_angles(&world.edited_geometry());
}

#[given("the lines have a retained Parallel relation")]
fn verify_retained_parallel_relation(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::Lines {
            relation: LineRelation::Parallel,
            ..
        }
    )));
}

#[when("the user measure both curves")]
fn measure_both_curves(world: &mut ApplicationWorld) {
    if world.edited_geometry().lines().len() < 2 && world.edited_geometry().circles().len() >= 2 {
        super::equal_circles::measure_both_circles(world);
        return;
    }
    open_measure_and_pick_both_lines(world);
}

#[then("their angle is 0.00 degrees and minimum distance is 12.464 mm")]
fn verify_parallel_angle_and_distance(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 0.00 deg");
    world.expect_measure("Minimum distance 12.464 mm");
}

#[then("their lengths are 16.570 mm and 17.120 mm")]
fn verify_parallel_line_lengths(world: &mut ApplicationWorld) {
    world.expect_measure("Length 16.570 mm");
    world.expect_measure("Length 17.120 mm");
    close_measure(world);
}
