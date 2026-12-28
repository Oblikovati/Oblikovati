// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for #4426 sketch tool domain functions.
#![allow(unused_crate_dependencies)]

use oblikovati_command_core::{CommandSlice, PanelValue, Surface};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchToolKind as K, SketchToolSlice};
use std::collections::BTreeMap;
use std::f64::consts::PI;

const EXACT: f64 = 1.0e-9; // tol:test

struct Bench {
    sketch: Sketch2D,
    sheet: ParameterSheet,
    ids: RecipeIdAllocator,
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

impl Bench {
    fn run_with_dims(
        &mut self,
        kind: K,
        values: &BTreeMap<String, PanelValue>,
    ) -> Result<(Vec<u64>, Vec<oblikovati_api::wire::AddDimensionArgs>), String> {
        SketchToolSlice::new(kind)
            .edit_sketch(values, &mut self.sketch, &self.sheet, &mut self.ids, None)
            .map_err(|cause| cause.to_string())
    }

    fn run(&mut self, kind: K, values: &BTreeMap<String, PanelValue>) -> Result<Vec<u64>, String> {
        self.run_with_dims(kind, values)
            .map(|(entities, _)| entities)
    }

    fn draw(&mut self, kind: K, points: &[&str]) -> Vec<u64> {
        self.run(kind, &values(points, &[], &[]))
            .unwrap_or_else(|cause| panic!("{kind:?}: {cause}"))
    }

    fn line(&self, id: u64) -> [[f64; 2]; 2] {
        let ends = self
            .sketch
            .line(SketchEntityId(id))
            .expect("line")
            .endpoints;
        ends.map(|end| self.sketch.point(end).expect("point").position)
    }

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
fn chamfer_supports_two_distances_and_distance_angle() {
    let (mut bench, [a, b]) = Bench::corner();
    let picks = [a.to_string(), b.to_string()];
    let two_dist = values(
        &[],
        &[&picks[0], &picks[1]],
        &[("primary", "2 cm"), ("secondary", "3 cm")],
    );
    let bevel = bench.run(K::Chamfer, &two_dist).unwrap()[0];
    let [p0, p1] = bench.line(bevel);
    near(p0, [2.0, 0.0]);
    near(p1, [0.0, 3.0]);

    let (mut bench, [a, b]) = Bench::corner();
    let picks = [a.to_string(), b.to_string()];
    let dist_angle = values(
        &[],
        &[&picks[0], &picks[1]],
        &[("primary", "2 cm"), ("angle", "30 deg")],
    );
    let bevel = bench.run(K::Chamfer, &dist_angle).unwrap()[0];
    let [p0, p1] = bench.line(bevel);
    near(p0, [2.0, 0.0]);
    near(p1, [0.0, 2.0 * (PI / 6.0).tan()]);

    let (mut bench, [a, b]) = Bench::corner();
    let picks = [a.to_string(), b.to_string()];
    let both = values(
        &[],
        &[&picks[0], &picks[1]],
        &[
            ("primary", "2 cm"),
            ("secondary", "3 cm"),
            ("angle", "45 deg"),
        ],
    );
    assert!(
        bench
            .run(K::Chamfer, &both)
            .unwrap_err()
            .contains("not both")
    );
}

#[test]
fn stretch_copy_preserves_original_entities_and_panel_exposes_copy_toggle() {
    let mut bench = Bench::default();
    let line = bench.draw(K::Line, &["0,0", "2 cm,0"])[0];
    let pick = line.to_string();
    let mut input = values(&["0,0", "1 cm,3 cm"], &[&pick], &[]);
    input.insert("copy".into(), PanelValue::Toggle(true));
    let copied = bench.run(K::Stretch, &input).unwrap();
    assert_eq!(copied.len(), 1);
    assert_eq!(bench.sketch.lines().len(), 2);
    near(bench.line(line)[0], [0.0, 0.0]);
    near(bench.line(line)[1], [2.0, 0.0]);
    near(bench.line(copied[0])[0], [1.0, 3.0]);
    near(bench.line(copied[0])[1], [3.0, 3.0]);
    let Surface::Provided(panel) = SketchToolSlice::new(K::Stretch).ui_panel_spec() else {
        panic!("Sketch.Stretch should provide a panel spec");
    };
    assert!(
        panel
            .sections
            .iter()
            .flat_map(|s| &s.controls)
            .any(|c| c.id() == "copy"),
        "Sketch.Stretch panel should expose Copy toggle"
    );
}

#[test]
fn slot_polygon_and_ellipse_tools_preserve_parameter_expressions() {
    let mut bench = Bench::default();
    let kind = oblikovati_api::types::MODEL_PARAM;
    for (id, name, expr) in [
        (901, "slot_len", "40 mm"),
        (902, "slot_w", "10 mm"),
        (903, "poly_r", "15 mm"),
        (904, "maj_r", "30 mm"),
        (905, "min_r", "12 mm"),
    ] {
        bench.sheet.insert_expression(id, name, kind, expr).unwrap();
    }

    let slot_in = values(
        &["0,0", "1 cm,0", "0,1 cm"],
        &[],
        &[("primary", "slot_len"), ("secondary", "slot_w")],
    );
    let (_, slot_dims) = bench.run_with_dims(K::StraightSlot, &slot_in).unwrap();
    let slot_exprs: Vec<(&str, &str)> = slot_dims
        .iter()
        .map(|d| (d.kind.as_str(), d.expression.as_str()))
        .collect();
    assert_eq!(
        slot_exprs,
        vec![("distance", "slot_len"), ("diameter", "slot_w")]
    );

    let arc_slot_in = values(
        &["0,0", "4 cm,0", "0,4 cm"],
        &[],
        &[("secondary", "slot_w")],
    );
    let (_, arc_dims) = bench
        .run_with_dims(K::SlotCenterPointArc, &arc_slot_in)
        .unwrap();
    assert_eq!(arc_dims.len(), 1);
    assert_eq!(arc_dims[0].kind, "diameter");
    assert_eq!(arc_dims[0].expression, "slot_w");

    let poly_in = values(&["0,0"], &[], &[("sides", "6"), ("primary", "poly_r")]);
    let (_, inscribed_dims) = bench.run_with_dims(K::Polygon, &poly_in).unwrap();
    assert_eq!(inscribed_dims.len(), 1);
    assert_eq!(inscribed_dims[0].kind, "radius");
    assert_eq!(inscribed_dims[0].expression, "poly_r");

    let mut circ_in = poly_in;
    circ_in.insert("circumscribed".into(), PanelValue::Toggle(true));
    let (_, circ_dims) = bench.run_with_dims(K::Polygon, &circ_in).unwrap();
    assert_eq!(circ_dims.len(), 1);
    assert_eq!(circ_dims[0].kind, "offsetDim");
    assert_eq!(circ_dims[0].expression, "poly_r");

    let ellipse_in = values(
        &["0,0"],
        &[],
        &[("primary", "maj_r"), ("secondary", "min_r")],
    );
    let (_, ellipse_dims) = bench.run_with_dims(K::Ellipse, &ellipse_in).unwrap();
    let ellipse_exprs: Vec<(&str, &str)> = ellipse_dims
        .iter()
        .map(|d| (d.kind.as_str(), d.expression.as_str()))
        .collect();
    assert_eq!(
        ellipse_exprs,
        vec![("ellipseRadius", "maj_r"), ("ellipseMinorRadius", "min_r")]
    );
}

#[test]
fn spline_tool_persists_fit_method_and_evaluates_distinct_curves() {
    use oblikovati_api::types::{SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET};
    use oblikovati_sketch::SketchKernelService;

    let Surface::Provided(panel) = SketchToolSlice::new(K::Spline).ui_panel_spec() else {
        panic!("Sketch.Spline should provide a panel spec");
    };
    assert!(
        panel
            .sections
            .iter()
            .flat_map(|s| &s.controls)
            .any(|c| c.id() == "fitMethod"),
        "Sketch.Spline panel should expose fitMethod control"
    );

    let pts = &["0,0", "1 cm,0", "5 cm,4 cm", "6 cm,0"];
    let mut sampled = Vec::new();
    for (name, expected_method) in [
        ("smooth", SPLINE_FIT_SMOOTH),
        ("chord", SPLINE_FIT_CHORD),
        ("sweet", SPLINE_FIT_SWEET),
    ] {
        let mut bench = Bench::default();
        let input = values(pts, &[], &[("fitMethod", name)]);
        let id = SketchEntityId(bench.run(K::Spline, &input).unwrap()[0]);
        let rows = bench
            .sketch
            .inspect_entities(&bench.sheet, &[], Default::default())
            .unwrap();
        let inspected = rows.iter().find(|r| r.id == id).expect("spline inspection");
        assert_eq!(inspected.fit_method, Some(expected_method));
        let curves = SketchKernelService::sample_curves(&bench.sketch, 0.01).unwrap();
        sampled.push((name, curves[0].clone()));
    }
    let max_diff = |a: &[[f64; 2]], b: &[[f64; 2]]| -> f64 {
        a.iter()
            .map(|p| {
                b.iter()
                    .map(|q| (p[0] - q[0]).hypot(p[1] - q[1]))
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0_f64, f64::max)
    };
    assert!(
        max_diff(&sampled[0].1, &sampled[1].1) > 1.0e-3,
        "smooth and chord fit methods must produce distinct geometry"
    );
    assert!(
        max_diff(&sampled[1].1, &sampled[2].1) > 1.0e-3,
        "chord and sweet fit methods must produce distinct geometry"
    );
    assert!(
        max_diff(&sampled[0].1, &sampled[2].1) > 1.0e-3,
        "smooth and sweet fit methods must produce distinct geometry"
    );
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
            err.to_string()
                .contains("expected length greater than width"),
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
