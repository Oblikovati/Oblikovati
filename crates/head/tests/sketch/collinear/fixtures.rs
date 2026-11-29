// SPDX-License-Identifier: GPL-2.0-only
//! Shared Collinear helpers and line-pair scenarios (collinear-01, 03, 06, 07, 08).
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, sketch_pixel, synthetic_click, synthetic_hover,
};
use super::tangent_fixtures::{close_measure, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, Sketch2D, SketchEntityId};

pub(super) fn invoke_collinear(world: &mut ApplicationWorld) {
    for _ in 0..2 {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        let ribbon_has_collinear = world
            .window_text("##application-ribbon")
            .contains("Collinear");
        let pos = if ribbon_has_collinear {
            diagnostics::pointer_pixels(
                world
                    .run_in_window("##application-ribbon", "Collinear")
                    .center(),
            )
        } else {
            let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
            synthetic_hover(world, point);
            synthetic_click(world, point);
            diagnostics::pointer_pixels(
                world
                    .run_in_window("##ribbon-temporary-panel", "Collinear")
                    .center(),
            )
        };
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        synthetic_hover(world, pos);
        synthetic_click(world, pos);
        if world.state().active_sketch_constraint
            == Some(oblikovati_gui::GuiSketchConstraint::Collinear)
        {
            return;
        }
    }
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Collinear)
    );
}

fn line_endpoints(geometry: &Sketch2D, id: SketchEntityId) -> ([f64; 2], [f64; 2]) {
    let line = geometry.line(id).expect("expected sketch line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    (a, b)
}

fn line_length(geometry: &Sketch2D, id: SketchEntityId) -> f64 {
    let (a, b) = line_endpoints(geometry, id);
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn point_to_supporting_line_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len
}

fn lines_are_collinear(geometry: &Sketch2D, first: SketchEntityId, second: SketchEntityId) -> bool {
    let (a1, b1) = line_endpoints(geometry, first);
    let (a2, b2) = line_endpoints(geometry, second);
    point_to_supporting_line_distance(a1, a2, b2) < 1e-4
        && point_to_supporting_line_distance(b1, a2, b2) < 1e-4
}

fn distinct_line_pick_pixels(world: &mut ApplicationWorld) -> ([i32; 2], [i32; 2]) {
    let geometry = world.edited_geometry();
    let l1 = geometry.lines()[0].id;
    let l2 = geometry.lines()[1].id;
    if !lines_are_collinear(&geometry, l1, l2) {
        return (
            line_fraction_pixel(world, l1, 0.35),
            line_fraction_pixel(world, l2, 0.65),
        );
    }
    let (a1, b1) = line_endpoints(&geometry, l1);
    let (a2, b2) = line_endpoints(&geometry, l2);
    let dx = b2[0] - a2[0];
    let dy = b2[1] - a2[1];
    let len = dx.hypot(dy);
    let dir = [dx / len, dy / len];
    let proj = |p: [f64; 2]| (p[0] - a2[0]) * dir[0] + (p[1] - a2[1]) * dir[1];
    let mut s1 = [proj(a1), proj(b1)];
    if s1[0] > s1[1] {
        s1.swap(0, 1);
    }
    let s2 = [0.0, len];
    let p2_t = if s2[1] > s1[1] + 1e-3 {
        (s1[1].max(s2[0]) + s2[1]) * 0.5
    } else {
        (s2[0] + s1[0].min(s2[1])) * 0.5
    };
    let p1_t = if s1[0] < s2[0] - 1e-3 {
        (s1[0] + s2[0].min(s1[1])) * 0.5
    } else if s1[1] > s2[1] + 1e-3 {
        (s2[1].max(s1[0]) + s1[1]) * 0.5
    } else {
        (s1[0] + s1[1]) * 0.5
    };
    let pt1 = [a2[0] + dir[0] * p1_t, a2[1] + dir[1] * p1_t];
    let pt2 = [a2[0] + dir[0] * p2_t, a2[1] + dir[1] * p2_t];
    (sketch_pixel(world, pt1), sketch_pixel(world, pt2))
}

fn measure_both_lines(world: &mut ApplicationWorld) {
    let (p1, p2) = distinct_line_pick_pixels(world);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
    world.pump(Vec::new());
}

fn assert_first_segment_on_second_line(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let l1 = current.lines()[0].id;
    let l2 = current.lines()[1].id;
    let (b2_a, b2_b) = line_endpoints(before, l2);
    let (c1_a, c1_b) = line_endpoints(&current, l1);
    let (c2_a, c2_b) = line_endpoints(&current, l2);
    assert!(
        point_to_supporting_line_distance(c1_a, b2_a, b2_b) < 1e-4
            && point_to_supporting_line_distance(c1_b, b2_a, b2_b) < 1e-4,
        "expected first segment on second supporting line: c1=({c1_a:?},{c1_b:?}), b2=({b2_a:?},{b2_b:?})"
    );
    assert!(
        (c2_a[0] - b2_a[0]).hypot(c2_a[1] - b2_a[1]) < 1e-4
            && (c2_b[0] - b2_b[0]).hypot(c2_b[1] - b2_b[1]) < 1e-4,
        "expected second segment to remain stationary"
    );
    assert!(
        current.constraints().iter().any(|c| matches!(
            c.relation,
            PlanarConstraint::Lines {
                relation: LineRelation::Collinear,
                ..
            }
        )),
        "expected a Collinear constraint"
    );
}

fn assert_paired_collinear_glyphs(world: &mut ApplicationWorld) {
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.text == "Col")
        .collect();
    assert_eq!(
        marks.len(),
        2,
        "expected paired Collinear glyphs, found {}",
        marks.len()
    );
    world.expect_annotation("Col");
}

fn assert_lines_unchanged(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    for line in current.lines() {
        let (ba, bb) = line_endpoints(before, line.id);
        let (ca, cb) = line_endpoints(&current, line.id);
        assert!((ca[0] - ba[0]).hypot(ca[1] - ba[1]) < 1e-5);
        assert!((cb[0] - bb[0]).hypot(cb[1] - bb[1]) < 1e-5);
    }
}

// collinear-01 & collinear-03
#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/oblique-lines.opd");
}

#[given("the two free lines are noncollinear")]
fn verify_two_free_noncollinear_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert!(!lines_are_collinear(
        &geometry,
        geometry.lines()[0].id,
        geometry.lines()[1].id
    ));
}

#[when("the user invoke Collinear and select the upper then lower line interior")]
fn invoke_collinear_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_collinear(world);
    let geometry = world.edited_geometry();
    let upper = line_fraction_pixel(world, geometry.lines()[0].id, 0.45);
    let lower = line_fraction_pixel(world, geometry.lines()[1].id, 0.55);
    synthetic_click(world, upper);
    synthetic_click(world, lower);
}

#[then("the first segment moves onto the second segment's supporting line and partly overlaps it")]
fn verify_first_moves_and_overlaps(world: &mut ApplicationWorld) {
    assert_first_segment_on_second_line(world);
    let current = world.edited_geometry();
    let (a1, b1) = line_endpoints(&current, current.lines()[0].id);
    let (a2, b2) = line_endpoints(&current, current.lines()[1].id);
    let x1_min = a1[0].min(b1[0]);
    let x1_max = a1[0].max(b1[0]);
    let x2_min = a2[0].min(b2[0]);
    let x2_max = a2[0].max(b2[0]);
    assert!(
        x1_max.min(x2_max) > x1_min.max(x2_min),
        "expected segments to overlap along x: [{x1_min}, {x1_max}] vs [{x2_min}, {x2_max}]"
    );
}

#[then("paired Collinear glyphs appear")]
fn verify_paired_collinear_glyphs(world: &mut ApplicationWorld) {
    assert_paired_collinear_glyphs(world);
}

#[then("the command requests its first selection again")]
#[then("the command requests its first line again")]
fn verify_requests_first_selection(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Collinear)
    );
    world.expect_status("Select first line or ellipse axis");
}

// collinear-03
#[when("the user invoke Collinear and select only the first line")]
fn invoke_collinear_first_line_only(world: &mut ApplicationWorld) {
    invoke_collinear(world);
    let first = world.edited_geometry().lines()[0].id;
    let px = line_fraction_pixel(world, first, 0.45);
    synthetic_click(world, px);
}

#[then("the command requests a second line or ellipse axis")]
#[then("the command requests the second line or ellipse axis")]
fn verify_requests_second_line_or_ellipse(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Collinear)
    );
    world.expect_status("Select second line or ellipse axis");
}

#[then("the selected first line is highlighted blue")]
fn verify_first_line_highlighted_blue(world: &mut ApplicationWorld) {
    let selected = world.state().sketch_selection.entities;
    let first = world.edited_geometry().lines()[0].id;
    assert!(
        selected.iter().any(|(_, id)| *id == first),
        "expected first line {first:?} to be highlighted blue: {selected:?}"
    );
}

#[then("Ready returns with the original separated slopes")]
fn verify_ready_with_original_slopes(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert_eq!(world.state().active_sketch_constraint, None);
    assert_lines_unchanged(world);
}

// collinear-06
#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
fn open_oblique_preserved_lengths(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/collinear/oblique-preserved-lengths.opd",
    );
}

#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
fn verify_preserved_lengths_fixture(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert!((line_length(&geometry, geometry.lines()[0].id) - 1.657).abs() < 1e-3);
    assert!((line_length(&geometry, geometry.lines()[1].id) - 1.712).abs() < 1e-3);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Distance { .. }))
    );
}

#[then("both original slopes and separation remain unchanged")]
fn verify_original_slopes_and_separation(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert_lines_unchanged(world);
}

#[when("the user invoke Collinear again and select the upper then lower line")]
fn invoke_collinear_again_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_collinear_upper_then_lower(world);
}

#[then("the first segment moves onto the second supporting line and Collinear glyphs appear")]
fn verify_first_moves_with_collinear_glyphs(world: &mut ApplicationWorld) {
    assert_first_segment_on_second_line(world);
    assert_paired_collinear_glyphs(world);
}

#[when("the user press Escape and measure distinct portions of both curves")]
fn escape_and_measure_both_curves(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure(world);
    measure_both_lines(world);
}

fn compact_measure_text(world: &ApplicationWorld) -> String {
    world
        .window_text("Measure")
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect()
}

#[then("their inter-line angle is 0.00 degrees and minimum distance is 0.000 mm")]
#[then("Measure reports 0.00 degrees and minimum distance 0.000 mm")]
fn verify_measure_zero_angle_and_distance(world: &mut ApplicationWorld) {
    let text = compact_measure_text(world);
    assert!(
        text.contains("Angle0.00deg"),
        "expected Angle 0.00 deg in Measure:\n{text}"
    );
    assert!(
        text.contains("Minimumdistance0.000mm"),
        "expected Minimum distance 0.000 mm in Measure:\n{text}"
    );
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
#[then("the two lengths remain unchanged")]
#[then("both lengths remain unchanged")]
fn verify_both_lengths_preserved(world: &mut ApplicationWorld) {
    let text = compact_measure_text(world);
    assert!(
        text.contains("Length16.570mm"),
        "expected Length 16.570 mm in Measure:\n{text}"
    );
    assert!(
        text.contains("Length17.120mm"),
        "expected Length 17.120 mm in Measure:\n{text}"
    );
}

#[when("the user close Measure and undo Collinear once")]
fn close_measure_and_undo_collinear(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("the user reopen Measure and select distinct portions of both curves")]
fn reopen_measure_and_select_both_curves(world: &mut ApplicationWorld) {
    open_measure(world);
    measure_both_lines(world);
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_measure_original_angle(world: &mut ApplicationWorld) {
    let text = compact_measure_text(world);
    assert!(
        text.contains("Angle18.71deg"),
        "expected Angle 18.71 deg in Measure:\n{text}"
    );
}

#[when("the user close Measure and redo Collinear once")]
fn close_measure_and_redo_collinear(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
}

// collinear-07
#[given("`fixtures/cad/collinear/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/related-lines.opd");
}

#[when("the user invoke Collinear and select both curves again")]
fn invoke_collinear_both_related_curves(world: &mut ApplicationWorld) {
    invoke_collinear(world);
    let (p1, p2) = distinct_line_pick_pixels(world);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
}

#[then("Create Constraint reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(world: &mut ApplicationWorld) {
    world.expect_text("Create Constraint");
    world.expect_text("Sketch constraint already exists");
}

#[then("the dialog closes and Collinear requests its first line again")]
fn verify_dialog_closed_and_collinear_ready(world: &mut ApplicationWorld) {
    world.expect_no_text("Sketch constraint already exists");
    verify_requests_first_selection(world);
}

#[then("the command returns to Ready and the existing geometry remains visible")]
fn verify_ready_and_existing_geometry(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert_eq!(world.state().active_sketch_constraint, None);
    assert_lines_unchanged(world);
}

// collinear-08
#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/fixed-lines.opd");
}

#[given("both independent noncollinear lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    let ground_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
        .count();
    assert_eq!(ground_count, 2);
}

#[when("the user invoke Collinear and select the first then second line")]
fn invoke_collinear_first_then_second(world: &mut ApplicationWorld) {
    invoke_collinear_upper_then_lower(world);
}

#[when("the user click Cancel and press Escape")]
fn click_cancel_and_escape(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
    synthetic_click(world, cancel);
    world.escape();
    world.pump(Vec::new());
}

#[then("the fixed geometry remains and the command returns Ready")]
fn verify_fixed_geometry_and_ready(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert_eq!(world.state().active_sketch_constraint, None);
    assert_lines_unchanged(world);
}
