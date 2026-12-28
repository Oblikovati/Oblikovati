// SPDX-License-Identifier: GPL-2.0-only
//! Geometry that each 2D sketch tool makes from the picks and the typed values.
#![allow(unused_crate_dependencies)]

use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchToolKind as K, SketchToolSlice};
use std::collections::BTreeMap;
use std::f64::consts::PI;

const EXACT: f64 = 1.0e-9; // tol:test

/// One sketch, and the document parts that a tool uses.
struct Bench {
    sketch: Sketch2D,
    sheet: ParameterSheet,
    ids: RecipeIdAllocator,
}

fn values(
    points: &[&str],
    entities: &[&str],
    fields: &[(&str, &str)],
) -> BTreeMap<String, PanelValue> {
    let list = |items: &[&str]| PanelValue::Selection(items.iter().map(|s| (*s).into()).collect());
    let mut out: BTreeMap<_, _> = fields
        .iter()
        .map(|(id, raw)| ((*id).to_owned(), PanelValue::Text((*raw).into())))
        .collect();
    out.insert("points".into(), list(points));
    out.insert("entities".into(), list(entities));
    out
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            sketch: Sketch2D::default(),
            sheet: ParameterSheet::new(UnitsOfMeasure::default()),
            ids: RecipeIdAllocator::default(),
        }
    }
}

impl Bench {
    fn run(&mut self, kind: K, values: &BTreeMap<String, PanelValue>) -> Result<Vec<u64>, String> {
        SketchToolSlice::new(kind)
            .edit_sketch(values, &mut self.sketch, &self.sheet, &mut self.ids, None)
            .map(|(entities, _)| entities)
            .map_err(|cause| cause.to_string())
    }

    fn draw(&mut self, kind: K, points: &[&str]) -> Vec<u64> {
        self.run(kind, &values(points, &[], &[]))
            .unwrap_or_else(|cause| panic!("{kind:?}: {cause}"))
    }

    fn at(&self, id: SketchEntityId) -> [f64; 2] {
        self.sketch.point(id).expect("sketch point").position
    }

    fn line(&self, id: u64) -> [[f64; 2]; 2] {
        let ends = self
            .sketch
            .line(SketchEntityId(id))
            .expect("line")
            .endpoints;
        ends.map(|end| self.at(end))
    }

    /// Two lines in centimetres that meet at the origin: along x to 10, and along y to 10.
    fn corner() -> (Self, [u64; 2]) {
        let mut bench = Self::default();
        let lines = bench.draw(K::Line, &["10 cm,0", "0,0", "0,10 cm"]);
        (bench, [lines[0], lines[1]])
    }
}

fn near(actual: [f64; 2], expected: [f64; 2]) {
    let distance = (actual[0] - expected[0]).hypot(actual[1] - expected[1]);
    assert!(distance < EXACT, "{actual:?} is not {expected:?}");
}

#[test]
fn a_chain_shares_its_points_and_closes_at_its_start() {
    let mut bench = Bench::default();
    bench.draw(K::Line, &["0,0", "10,0", "@0,20", "0,0"]);
    assert_eq!(bench.sketch.lines().len(), 3);
    assert_eq!(bench.sketch.points().len(), 3);
    // A number without a unit is in millimetres; the sketch keeps centimetres.
    let positions: Vec<_> = bench.sketch.points().iter().map(|p| p.position).collect();
    near(positions[2], [1.0, 2.0]);
}

#[test]
fn a_picked_point_connects_the_new_line_to_the_old_one() {
    let mut bench = Bench::default();
    let first = bench.draw(K::Line, &["0,0", "1 cm,0"])[0];
    let end = bench.sketch.line(SketchEntityId(first)).unwrap().endpoints[1];
    let second = bench.draw(K::Line, &[&format!("#{}", end.0), "2 cm,1 cm"])[0];
    assert_eq!(bench.sketch.points().len(), 3);
    assert_eq!(
        bench.sketch.line(SketchEntityId(second)).unwrap().endpoints[0],
        end
    );
}

#[test]
fn typed_sizes_keep_the_direction_of_the_pick() {
    let mut bench = Bench::default();
    let length = values(&["0,0", "-1 cm,0"], &[], &[("primary", "3 cm")]);
    let line = bench.run(K::Line, &length).unwrap()[0];
    near(bench.line(line)[1], [-3.0, 0.0]);
    let size = values(
        &["0,0", "-1 cm,1 cm"],
        &[],
        &[("primary", "2 cm"), ("secondary", "4 cm")],
    );
    let sides = bench.run(K::Rectangle, &size).unwrap();
    near(bench.line(sides[1])[1], [-2.0, 4.0]);
}

#[test]
fn a_rectangle_keeps_its_form_with_relations() {
    let mut bench = Bench::default();
    let sides = bench.draw(K::Rectangle, &["0,0", "2 cm,1 cm"]);
    assert_eq!((sides.len(), bench.sketch.points().len()), (4, 4));
    assert!(!bench.sketch.constraints().is_empty());
    let mut centered = Bench::default();
    centered.draw(K::CenterRectangle, &["1 cm,1 cm", "3 cm,2 cm"]);
    // Four sides and two construction diagonals.
    assert_eq!(centered.sketch.lines().len(), 6);
    near(centered.at(centered.sketch.points()[0].id), [-1.0, 0.0]);
}

#[test]
fn circles_and_arcs_go_through_the_picked_points() {
    let mut bench = Bench::default();
    let through = bench.draw(K::ThreePointCircle, &["1 cm,0", "0,1 cm", "-1 cm,0"])[0];
    let circle = bench.sketch.circle(SketchEntityId(through)).unwrap();
    assert!((circle.radius - 1.0).abs() < EXACT);
    near(bench.at(circle.center), [0.0, 0.0]);
    let arc = bench.draw(K::ThreePointArc, &["1 cm,0", "-1 cm,0", "0,-1 cm"])[0];
    assert!(
        !bench
            .sketch
            .arc(SketchEntityId(arc))
            .unwrap()
            .counter_clockwise
    );
    let arc = bench.draw(K::CenterPointArc, &["0,0", "2 cm,0", "0,7 cm"])[0];
    let arc = bench.sketch.arc(SketchEntityId(arc)).unwrap();
    assert!(arc.counter_clockwise);
    near(bench.at(arc.end), [0.0, 2.0]);
}

#[test]
fn a_tangent_arc_continues_the_curve() {
    let mut bench = Bench::default();
    let line = bench.draw(K::Line, &["0,0", "1 cm,0"])[0];
    let end = bench.sketch.line(SketchEntityId(line)).unwrap().endpoints[1].0;
    let arc = bench.draw(K::TangentArc, &[&format!("#{end}"), "2 cm,1 cm"])[0];
    let arc = bench.sketch.arc(SketchEntityId(arc)).unwrap();
    near(bench.at(arc.center), [1.0, 1.0]);
    assert_eq!(bench.sketch.constraints().len(), 1);
    let refused = bench.run(
        K::TangentArc,
        &values(&["5 cm,5 cm", "6 cm,6 cm"], &[], &[]),
    );
    assert!(
        refused
            .unwrap_err()
            .contains("end point of a line or an arc")
    );
}

#[test]
fn tangent_arc_resolves_coincident_origin_endpoint() {
    let mut bench = Bench::default();
    let origin = SketchEntityId(bench.ids.allocate().unwrap());
    bench.sketch.add_point(origin, [0.0, 0.0]).unwrap();
    // Line leaves (1, 0) and ends at (0, 0) using its own endpoint distinct from `origin`.
    let line = bench.draw(K::Line, &["1 cm,0", "0,0"])[0];
    let line_end = bench.sketch.line(SketchEntityId(line)).unwrap().endpoints[1];
    assert_ne!(line_end, origin);
    let arc_id = bench.draw(K::TangentArc, &[&format!("#{}", origin.0), "-1 cm,1 cm"])[0];
    let arc = bench.sketch.arc(SketchEntityId(arc_id)).unwrap();
    assert_eq!(arc.start, line_end);
    near(bench.at(arc.center), [0.0, 1.0]);
    assert_eq!(bench.sketch.constraints().len(), 1);
}

#[test]
fn the_picks_select_the_tangent_circle_of_three_lines() {
    let mut bench = Bench::default();
    let sides = bench.draw(K::Line, &["0,0", "3 cm,0", "0,4 cm", "0,0"]);
    let picks = [
        format!("{}@1 cm,0", sides[0]),
        format!("{}@1.5 cm,2 cm", sides[1]),
        format!("{}@0,1 cm", sides[2]),
    ];
    let picks: Vec<&str> = picks.iter().map(String::as_str).collect();
    let circle = bench
        .run(K::TangentCircle, &values(&[], &picks, &[]))
        .unwrap()[0];
    let circle = bench.sketch.circle(SketchEntityId(circle)).unwrap();
    // The circle inside a 3-4-5 triangle has radius 1.
    assert!((circle.radius - 1.0).abs() < EXACT);
    near(bench.at(circle.center), [1.0, 1.0]);
}

#[test]
fn a_polygon_has_the_typed_number_of_sides() {
    let mut bench = Bench::default();
    let shape = values(&["0,0"], &[], &[("sides", "5"), ("primary", "2 cm")]);
    bench.run(K::Polygon, &shape).unwrap();
    assert_eq!(bench.sketch.lines().len(), 5);
    let vertex = bench.line(bench.sketch.lines()[0].id.0)[0];
    assert!((vertex[0].hypot(vertex[1]) - 2.0).abs() < EXACT);
    let bad = values(&["0,0"], &[], &[("sides", "2"), ("primary", "2 cm")]);
    assert!(bench.run(K::Polygon, &bad).unwrap_err().contains("\"2\""));
}

#[test]
fn slots_have_two_sides_and_two_round_ends() {
    for (kind, picks, lines, arcs) in [
        (K::StraightSlot, vec!["0,0", "4 cm,0"], 2, 2),
        (K::SlotOverall, vec!["0,0", "4 cm,0"], 2, 2),
        (K::SlotCenterPoint, vec!["0,0", "4 cm,0"], 2, 2),
        (
            K::ArcSlot,
            vec![
                "4 cm,0",
                "0,4 cm",
                "2.82842712474619 cm,2.82842712474619 cm",
            ],
            0,
            4,
        ),
        (K::SlotCenterPointArc, vec!["0,0", "4 cm,0", "0,4 cm"], 0, 4),
    ] {
        let mut bench = Bench::default();
        bench
            .run(kind, &values(&picks, &[], &[("secondary", "1 cm")]))
            .unwrap_or_else(|cause| panic!("{kind:?}: {cause}"));
        let is_boundary = |id| !bench.sketch.is_construction(id).unwrap();
        let sides = bench
            .sketch
            .lines()
            .iter()
            .filter(|l| is_boundary(l.id))
            .count();
        let ends = bench
            .sketch
            .arcs()
            .iter()
            .filter(|a| is_boundary(a.id))
            .count();
        assert_eq!((sides, ends), (lines, arcs), "{kind:?}");
    }
}

#[test]
fn slot_overall_rejects_width_greater_or_equal_to_length() {
    for bad_width in ["20 mm", "10 mm"] {
        let mut bench = Bench::default();
        let err = bench
            .run(
                K::SlotOverall,
                &values(&["0,0", "10 mm,0"], &[], &[("secondary", bad_width)]),
            )
            .expect_err("width >= overall length must be refused");
        assert!(
            err.to_string().contains("expected length greater than width"),
            "unexpected error for width {bad_width}: {err}"
        );
        assert!(
            bench.sketch.lines().is_empty() && bench.sketch.arcs().is_empty(),
            "refused SlotOverall must not mutate sketch"
        );
    }
    let mut ok_bench = Bench::default();
    ok_bench
        .run(
            K::SlotOverall,
            &values(&["0,0", "10 mm,0"], &[], &[("secondary", "4 mm")]),
        )
        .expect("width < overall length must succeed");
    assert!(!ok_bench.sketch.lines().is_empty() && !ok_bench.sketch.arcs().is_empty());
}

#[test]
fn an_ellipse_measures_its_minor_radius_from_the_major_axis() {
    let mut bench = Bench::default();
    bench.draw(K::Ellipse, &["0,0", "3 cm,0", "7 cm,1 cm"]);
    let [major, minor] = bench.sketch.ellipses()[0].radii();
    assert!((major - 3.0).abs() < EXACT && (minor - 1.0).abs() < EXACT);
}

#[test]
fn splines_and_points_use_all_picks() {
    let mut bench = Bench::default();
    bench.draw(K::Spline, &["0,0", "1 cm,1 cm", "2 cm,0"]);
    bench.draw(K::SplineControlVertex, &["0,0", "1 cm,1 cm", "2 cm,0"]);
    bench.draw(K::Point, &["9 cm,9 cm"]);
    assert_eq!(
        (bench.sketch.splines().len(), bench.sketch.points().len()),
        (2, 7)
    );
}

#[test]
fn a_fillet_trims_both_lines_and_touches_them() {
    let (mut bench, [a, b]) = Bench::corner();
    let picks = [a.to_string(), b.to_string()];
    let radius = values(&[], &[&picks[0], &picks[1]], &[("primary", "2 cm")]);
    let arc = bench.run(K::Fillet, &radius).unwrap()[0];
    let arc = bench.sketch.arc(SketchEntityId(arc)).unwrap();
    near(bench.at(arc.center), [2.0, 2.0]);
    near(bench.line(a)[1], [2.0, 0.0]);
    near(bench.line(b)[0], [0.0, 2.0]);
}

#[test]
fn a_fillet_of_a_sharp_corner_uses_the_radius_and_not_the_setback() {
    let mut bench = Bench::default();
    let lines = bench.draw(K::Line, &["10 cm,0", "0,0", "10 cm,10 cm"]);
    let picks = [lines[0].to_string(), lines[1].to_string()];
    let radius = values(&[], &[&picks[0], &picks[1]], &[("primary", "1 cm")]);
    let arc = bench.run(K::Fillet, &radius).unwrap()[0];
    let arc = bench.sketch.arc(SketchEntityId(arc)).unwrap();
    let (center, start) = (bench.at(arc.center), bench.at(arc.start));
    assert!(((center[0] - start[0]).hypot(center[1] - start[1]) - 1.0).abs() < EXACT);
    // The setback of a 45 degree corner is the radius divided by tan(22.5 degrees).
    assert!((start[0] - 1.0 / (PI / 8.0).tan()).abs() < EXACT);
}

#[test]
fn a_chamfer_cuts_the_corner() {
    let (mut bench, [a, b]) = Bench::corner();
    let picks = [a.to_string(), b.to_string()];
    let distance = values(&[], &[&picks[0], &picks[1]], &[("primary", "3 cm")]);
    let bevel = bench.run(K::Chamfer, &distance).unwrap()[0];
    let [start, end] = bench.line(bevel);
    near(start, [3.0, 0.0]);
    near(end, [0.0, 3.0]);
}

#[test]
fn a_fillet_at_a_t_junction_trims_only_the_stem() {
    let mut bench = Bench::default();
    let through = bench.draw(K::Line, &["-10 cm,0", "10 cm,0"])[0];
    let stem = bench.draw(K::Line, &["0,0", "0,10 cm"])[0];
    let picks = [format!("{through}@5 cm,0"), format!("{stem}@0,5 cm")];
    let radius = values(&[], &[&picks[0], &picks[1]], &[("primary", "2 cm")]);
    let arc = bench.run(K::Fillet, &radius).unwrap()[0];
    near(
        bench.at(bench.sketch.arc(SketchEntityId(arc)).unwrap().center),
        [2.0, 2.0],
    );
    near(bench.line(through)[0], [-10.0, 0.0]);
    near(bench.line(stem)[0], [0.0, 2.0]);
}

#[test]
fn a_fillet_between_an_arc_and_a_line_touches_both() {
    let mut bench = Bench::default();
    let arc = bench.draw(K::CenterPointArc, &["0,0", "4 cm,0", "0,4 cm"])[0];
    let start = bench.sketch.arc(SketchEntityId(arc)).unwrap().start.0;
    let line = bench.draw(K::Line, &[&format!("#{start}"), "0,0"])[0];
    let picks = [arc.to_string(), line.to_string()];
    let radius = values(&[], &[&picks[0], &picks[1]], &[("primary", "1 cm")]);
    let blend = bench.run(K::Fillet, &radius).unwrap()[0];
    let center = bench.at(bench.sketch.arc(SketchEntityId(blend)).unwrap().center);
    // Inside the arc: 4 - 1 from the arc center, and 1 above the line.
    near(center, [8.0_f64.sqrt(), 1.0]);
}

#[test]
fn trim_extend_and_split_use_the_picked_side() {
    let mut bench = Bench::default();
    let line = bench.draw(K::Line, &["0,0", "10 cm,0"])[0];
    bench.draw(K::Line, &["4 cm,-1 cm", "4 cm,1 cm"]);
    let mut trimmed = Bench {
        sketch: bench.sketch.clone(),
        ids: RecipeIdAllocator::restore(Some(1000), &[]).unwrap(),
        ..Bench::default()
    };
    trimmed
        .run(K::Trim, &values(&[], &[&format!("{line}@8 cm,0")], &[]))
        .unwrap();
    near(trimmed.line(line)[1], [4.0, 0.0]);
    let parts = bench
        .run(K::Split, &values(&[], &[&format!("{line}@8 cm,0")], &[]))
        .unwrap();
    assert!(!parts.is_empty());
    let mut short = Bench::default();
    let line = short.draw(K::Line, &["0,0", "2 cm,0"])[0];
    short.draw(K::Line, &["5 cm,-1 cm", "5 cm,1 cm"]);
    short
        .run(K::Extend, &values(&[], &[&format!("{line}@1.9 cm,0")], &[]))
        .unwrap();
    near(short.line(line)[1], [5.0, 0.0]);
    let blind = short.run(K::Trim, &values(&[], &[&line.to_string()], &[]));
    assert!(blind.unwrap_err().contains("picked position"));
}

#[test]
fn scale_and_stretch_move_the_selected_geometry() {
    let (mut bench, [a, b]) = Bench::corner();
    let line = a.to_string();
    bench
        .run(K::Scale, &values(&["0,0"], &[&line], &[("primary", "0.5")]))
        .unwrap();
    near(bench.line(a)[0], [5.0, 0.0]);
    bench
        .run(K::Stretch, &values(&["0,0", "0,1 cm"], &[&line], &[]))
        .unwrap();
    near(bench.line(a)[0], [5.0, 1.0]);
    // The other line stays connected at the corner.
    near(bench.line(b)[0], [0.0, 1.0]);
}

#[test]
fn a_format_tool_changes_the_selected_lines() {
    let (mut bench, [a, b]) = Bench::corner();
    bench
        .run(K::Construction, &values(&[], &[&a.to_string()], &[]))
        .unwrap();
    bench
        .run(K::Centerline, &values(&[], &[&b.to_string()], &[]))
        .unwrap();
    assert!(bench.sketch.is_construction(SketchEntityId(a)).unwrap());
    assert!(bench.sketch.is_construction(SketchEntityId(b)).unwrap());
    let axis = bench.draw(K::Centerline, &["0,0", "5 cm,5 cm"])[0];
    assert!(bench.sketch.is_construction(SketchEntityId(axis)).unwrap());
}

#[test]
fn a_refused_input_leaves_the_sketch_unchanged() {
    let (mut bench, [a, b]) = Bench::corner();
    let before = bench.sketch.clone();
    let picks = [a.to_string(), b.to_string()];
    let too_large = values(&[], &[&picks[0], &picks[1]], &[("primary", "50 cm")]);
    for (kind, input) in [
        (K::Fillet, too_large),
        (K::Line, values(&["0,0"], &[], &[])),
        (K::Line, values(&["0,0", "1 kg,0"], &[], &[])),
        (K::Circle, values(&["0,0"], &[], &[("primary", "-1 cm")])),
        (K::Scale, values(&[], &[&picks[0]], &[])),
        (K::Offset, values(&[], &[&picks[0]], &[])),
    ] {
        assert!(bench.run(kind, &input).is_err(), "{kind:?} {input:?}");
        assert_eq!(bench.sketch, before, "{kind:?} changed the sketch");
    }
}

#[test]
fn contract_tools_send_the_request_of_an_api_client() {
    let bench = Bench::default();
    let request = |kind, input: &BTreeMap<String, PanelValue>| {
        SketchToolSlice::new(kind)
            .contract_request(7, input, &bench.sketch, &bench.sheet)
            .unwrap_or_else(|cause| panic!("{kind:?}: {cause}"))
    };
    let (method, body) = request(K::Move, &values(&["1 cm,0", "3 cm,1 cm"], &["4"], &[]));
    assert_eq!(method, "sketch.transform");
    assert_eq!(body["vector"], serde_json::json!([2.0, 1.0]));
    assert_eq!(body["sketchIndex"], 7);
    let (_, body) = request(K::Mirror, &values(&[], &["4", "5", "9"], &[]));
    assert_eq!(
        (&body["entities"], &body["mirrorLine"]),
        (&serde_json::json!([4, 5]), &9.into())
    );
    let (_, body) = request(K::CreateBlock, &values(&[], &["4"], &[("text", "Bolt")]));
    assert_eq!(
        (&body["name"], &body["sourceSketchIndex"]),
        (&"Bolt".into(), &7.into())
    );
    let (_, body) = request(
        K::Text,
        &values(&["0,0"], &[], &[("text", "A"), ("primary", "5 mm")]),
    );
    assert_eq!(body["height"], "0.5 cm");
    let (_, body) = request(K::ProjectGeometry, &values(&[], &["edge-key"], &[]));
    assert_eq!(body["refs"], serde_json::json!(["edge-key"]));
}

#[test]
fn a_parameter_name_is_a_valid_size() {
    let mut bench = Bench::default();
    let kind = oblikovati_api::types::MODEL_PARAM;
    bench
        .sheet
        .insert_expression(900, "width", kind, "25 mm")
        .unwrap();
    assert_eq!(
        bench.sheet.evaluate_expression("width").unwrap().dimension,
        Dimension::Length
    );
    let radius = values(&["0,0"], &[], &[("primary", "width * 2")]);
    let circle = bench.run(K::Circle, &radius).unwrap()[0];
    let radius = bench.sketch.circle(SketchEntityId(circle)).unwrap().radius;
    assert!((radius - 5.0).abs() < EXACT);
}
