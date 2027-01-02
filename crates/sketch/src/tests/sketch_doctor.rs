// SPDX-License-Identifier: GPL-2.0-only
//! `Sketch.Doctor` finds each problem that it names, and none in a good sketch (#4395).

use crate::{Sketch2D, SketchEntityId, SketchToolKind, SketchToolSlice};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

#[derive(Default)]
struct Drawing {
    sketch: Sketch2D,
    ids: RecipeIdAllocator,
}

impl Drawing {
    /// Draw with a tool; the points are in centimeters.
    fn draw(&mut self, kind: SketchToolKind, points: &[[f64; 2]], closed: bool) -> Vec<u64> {
        let points = points.iter().map(|[x, y]| format!("{x} cm,{y} cm"));
        let values = BTreeMap::from([
            ("points".to_owned(), PanelValue::Selection(points.collect())),
            ("closed".to_owned(), PanelValue::Toggle(closed)),
        ]);
        let sheet = ParameterSheet::new(Default::default());
        let slice = SketchToolSlice::new(kind);
        let drawn = slice.edit_sketch(&values, &mut self.sketch, &sheet, &mut self.ids, None);
        drawn.expect("a drawn shape").0
    }

    fn lines(&mut self, points: &[[f64; 2]], closed: bool) -> Vec<u64> {
        self.draw(SketchToolKind::Line, points, closed)
    }

    fn check(&self, check: &str) -> (String, Vec<u64>) {
        let values = BTreeMap::from([("check".to_owned(), PanelValue::Choice(check.into()))]);
        let doctor = SketchToolSlice::new(SketchToolKind::Doctor);
        doctor.examine(&values, &self.sketch).expect("a report")
    }
}

const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
const GOOD: &str = "Sketch Doctor: no problems found";

#[test]
fn a_closed_square_and_a_circle_across_it_have_no_problem() {
    let mut drawing = Drawing::default();
    drawing.lines(&SQUARE, true);
    drawing.draw(SketchToolKind::Circle, &[[2.0, 1.0], [2.5, 1.0]], false);
    assert_eq!(drawing.check("All").0, GOOD);
}

#[test]
fn an_open_chain_is_found_with_all_its_curves() {
    let mut drawing = Drawing::default();
    let chain = drawing.lines(&SQUARE, false);
    let (report, entities) = drawing.check("All");
    assert!(report.contains("1 problem. Open loop"), "{report}");
    assert_eq!(entities, chain);
    assert_eq!(drawing.check("Overlapping curves").0, GOOD);
}

#[test]
fn a_line_that_ends_on_a_closed_loop_is_not_open() {
    let mut drawing = Drawing::default();
    drawing.lines(&SQUARE, true);
    drawing.lines(&[[0.0, 1.0], [2.0, 1.0]], false);
    assert_eq!(drawing.check("Open loops").0, GOOD);
}

#[test]
fn a_loop_that_crosses_itself_is_found() {
    let mut drawing = Drawing::default();
    let bow = drawing.lines(&[[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]], true);
    let (report, entities) = drawing.check("All");
    assert!(
        report.contains("1 problem. Self-intersecting loop"),
        "{report}"
    );
    assert_eq!(entities, bow, "the complete loop");
}

/// The titles of the problems that the tests with these codes find.
fn titles(sketch: &Sketch2D, tests: &[&str]) -> Vec<String> {
    let found = SketchToolSlice::diagnose(sketch, tests).expect("findings");
    let defects = found.into_iter().filter_map(|it| it.defect);
    defects.map(|defect| defect.offending).collect()
}

#[test]
fn the_test_of_crossed_loops_reports_a_loop_that_is_open() {
    let mut drawing = Drawing::default();
    let bow = drawing.lines(&[[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]], true);
    let crossed = ["sketch.self-intersecting-loop"];
    assert_eq!(
        titles(&drawing.sketch, &crossed),
        ["Self-intersecting loop"]
    );
    let diagonal = SketchEntityId(bow[0]);
    let role = crate::sketch::SketchCurveFormat::Construction;
    drawing
        .sketch
        .toggle_curve_format(&[diagonal], role)
        .unwrap();
    assert_eq!(titles(&drawing.sketch, &crossed), ["Open loop"]);
    assert!(titles(&drawing.sketch, &["sketch.overlapping-curves"]).is_empty());
    assert!(titles(&drawing.sketch, &[]).is_empty());
}

#[test]
fn a_spline_that_crosses_itself_is_found() {
    let mut drawing = Drawing::default();
    let kind = SketchToolKind::Spline;
    let ring = [[0.0, 0.0], [3.0, 3.0], [3.0, 0.0], [0.0, 3.0]];
    let crossed = drawing.draw(kind, &ring, false);
    let (report, entities) = drawing.check("Self-intersecting loops");
    assert!(report.contains("Self-intersecting loop: "), "{report}");
    assert_eq!(entities, crossed);
}

#[test]
fn a_smooth_closed_spline_does_not_cross_itself() {
    for closed in [false, true] {
        let mut drawing = Drawing::default();
        drawing.draw(SketchToolKind::Spline, &SQUARE, closed);
        assert_eq!(drawing.check("Self-intersecting loops").0, GOOD, "{closed}");
    }
}

#[test]
fn curves_with_a_common_part_are_found_and_collinear_neighbours_are_not() {
    let mut drawing = Drawing::default();
    drawing.lines(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], false);
    assert_eq!(drawing.check("Overlapping curves").0, GOOD);
    let on_top = drawing.lines(&[[0.5, 0.0], [0.8, 0.0]], false);
    let (report, entities) = drawing.check("Overlapping curves");
    assert!(report.contains("Overlapping curves: "), "{report}");
    assert!(entities.contains(&on_top[0]), "{entities:?}");
}

#[test]
fn ends_that_only_look_joined_are_found() {
    let mut drawing = Drawing::default();
    let first = drawing.lines(&[[0.0, 0.0], [1.0, 0.0]], false);
    let second = drawing.lines(&[[1.0, 0.00002], [1.0, 1.0]], false);
    let (report, entities) = drawing.check("Missing coincident constraints");
    assert!(
        report.contains("Missing coincident constraint: "),
        "{report}"
    );
    assert_eq!(entities, [first[0], second[0]]);
}

#[test]
fn two_free_points_at_one_position_are_found() {
    let mut drawing = Drawing::default();
    for id in [901, 902] {
        let added = drawing.sketch.add_point(SketchEntityId(id), [1.0, 1.0]);
        added.expect("a point");
    }
    let (report, entities) = drawing.check("Redundant points");
    assert!(report.contains("Redundant points: 901, 902"), "{report}");
    assert_eq!(entities, [901, 902]);
}

#[test]
fn an_open_arc_and_construction_lines_are_judged_by_their_role() {
    let mut drawing = Drawing::default();
    let arc = drawing.draw(
        SketchToolKind::ThreePointArc,
        &[[0.0, 0.0], [2.0, 0.0], [1.0, 1.0]],
        false,
    );
    assert_eq!(drawing.check("Open loops").1, arc);
    let arc = SketchEntityId(arc[0]);
    let role = crate::sketch::SketchCurveFormat::Construction;
    drawing.sketch.toggle_curve_format(&[arc], role).unwrap();
    assert_eq!(drawing.check("All").0, GOOD);
}

#[test]
fn a_problem_tells_its_entities_and_its_treatment() {
    let mut drawing = Drawing::default();
    let line = drawing.lines(&[[0.0, 0.0], [2.0, 0.0]], false);
    let found = SketchToolSlice::diagnose(&drawing.sketch, &["sketch.open-loop"]).unwrap();
    let [open] = found.as_slice() else {
        panic!("expected one open loop, got {found:?}");
    };
    assert_eq!(SketchToolSlice::entities_of_problem(open), line);
    assert!(SketchToolSlice::can_close_loop(open));
    let mut other = open.clone();
    other.code = "sketch.overlapping-curves".into();
    assert!(!SketchToolSlice::can_close_loop(&other));
    other.defect = None;
    assert!(SketchToolSlice::entities_of_problem(&other).is_empty());
}
