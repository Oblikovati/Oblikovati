// SPDX-License-Identifier: GPL-2.0-only
//! Every constraint kind and dimension kind of the contract, through the host (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::SketchAnnotation;
use serde_json::{Value, json};

/// A sketch with two of each shape, all separate.
struct Shapes {
    bench: SketchBench,
    points: [u64; 3],
    lines: [u64; 3],
    circles: [u64; 2],
    arc: u64,
    ellipse: u64,
}

impl Shapes {
    fn new() -> Self {
        let mut bench = SketchBench::open();
        let mut line = |a: [f64; 2], b: [f64; 2]| bench.add("line", json!({"points": [a, b]}));
        let lines = [
            line([0.0, 0.0], [0.4, 0.02]),
            line([0.0, 0.2], [0.4, 0.3]),
            line([2.0, -0.5], [2.0, 0.5]),
        ];
        let mut point = |at: [f64; 2]| bench.add("point", json!({"points": [at]}));
        let points = [point([0.6, 0.1]), point([0.7, 0.2]), point([0.8, 0.15])];
        let mut circle = |at: [f64; 2], radius: f64| {
            bench.add(
                "circle",
                json!({"points": [at], "radius": format!("{radius} mm")}),
            )
        };
        let circles = [circle([1.0, 0.0], 1.0), circle([1.4, 0.05], 1.5)];
        let arc = bench.add(
            "arc",
            json!({"points": [[1.0, 0.8], [1.2, 0.8], [1.0, 1.0]]}),
        );
        let axis = json!({"points": [[0.0, 1.0], [0.3, 1.05]], "majorRadius": "20 mm", "minorRadius": "1 mm"});
        let ellipse = bench.add("ellipse", axis);
        Self {
            bench,
            points,
            lines,
            circles,
            arc,
            ellipse,
        }
    }

    fn constrain(&mut self, kind: &str, entities: &[u64]) -> Result<Value, String> {
        let body = json!({"sketchIndex": self.bench.sketch, "kind": kind, "entities": entities});
        self.bench.call(METHOD_SKETCH_ADD_CONSTRAINT, body)
    }

    fn annotations(&mut self) -> Vec<SketchAnnotation> {
        let read = self.bench.workspace.sketch_annotations();
        read.expect("annotations")
    }

    fn measure(&mut self, kind: &str, entities: &[u64], size: &str) -> Result<Value, String> {
        let body = json!({
            "sketchIndex": self.bench.sketch, "kind": kind, "entities": entities, "expression": size
        });
        self.bench.call(METHOD_SKETCH_ADD_DIMENSION, body)
    }
}

#[test]
fn every_constraint_kind_solves_for_its_shapes() {
    let s = Shapes::new();
    let ([p, q, _], [a, b, axis], [c, d]) = (s.points, s.lines, s.circles);
    let (arc, ellipse) = (s.arc, s.ellipse);
    let cases: Vec<(&str, Vec<u64>)> = vec![
        ("ground", vec![p]),
        ("ground", vec![a]),
        ("fix", vec![p]),
        ("fix", vec![c]),
        ("horizontal", vec![a]),
        ("vertical", vec![axis]),
        ("horizontal", vec![p, q]),
        ("verticalAlign", vec![p, q]),
        ("horizontal", vec![ellipse]),
        ("coincident", vec![p, q]),
        ("pointOnLine", vec![p, a]),
        ("midpoint", vec![p, a]),
        ("midpoint", vec![p, arc]),
        ("pointOnCircle", vec![p, c]),
        ("parallel", vec![a, b]),
        ("perpendicular", vec![a, b]),
        ("collinear", vec![a, b]),
        ("equalLength", vec![a, b]),
        ("parallel", vec![ellipse, a]),
        ("concentric", vec![c, d]),
        ("equalRadius", vec![c, arc]),
        ("tangent", vec![a, c]),
        ("tangent", vec![arc, a]),
        ("tangent", vec![c, d]),
        ("symmetry", vec![p, q, axis]),
        ("symmetry", vec![c, d, axis]),
    ];
    for (kind, entities) in cases {
        let mut s = Shapes::new();
        let reply = s
            .constrain(kind, &entities)
            .unwrap_or_else(|cause| panic!("{kind} {entities:?}: {cause}"));
        assert_eq!(reply["kind"], kind);
        assert!(reply["dof"].as_i64().unwrap() > 0, "{kind}: {reply}");
        let marked = |row: &SketchAnnotation| matches!(row, SketchAnnotation::Relation { .. });
        assert!(
            s.annotations().iter().any(marked),
            "{kind}: expected a mark"
        );
    }
}

#[test]
fn every_dimension_kind_drives_its_shapes() {
    let s = Shapes::new();
    let ([p, q, r], [a, b, _], [c, _]) = (s.points, s.lines, s.circles);
    for (kind, entities, size, value) in [
        ("distance", vec![p, q], "3 mm", 0.3),
        ("distance", vec![a], "5 mm", 0.5),
        ("radius", vec![c], "2 mm", 0.2),
        ("diameter", vec![c], "3 mm", 0.3),
        ("arcLength", vec![s.arc], "4 mm", 0.4),
        ("ellipseRadius", vec![s.ellipse], "4 mm", 0.4),
        ("ellipseMinorRadius", vec![s.ellipse], "2 mm", 0.2),
        ("angle", vec![a, b], "0.5 rad", 0.5),
        ("threePointAngle", vec![p, q, r], "1 rad", 1.0),
        ("offsetDim", vec![p, a], "2 mm", 0.2),
        ("tangentDistance", vec![b, c], "3 mm", 0.3),
    ] {
        let mut s = Shapes::new();
        let reply = s
            .measure(kind, &entities, size)
            .unwrap_or_else(|cause| panic!("{kind}: {cause}"));
        let labelled = |row: &SketchAnnotation| matches!(row, SketchAnnotation::Dimension(_));
        let rows = s.annotations();
        assert!(
            rows.iter().any(labelled),
            "{kind}: expected a label, got {rows:?}"
        );
        let actual = reply["value"].as_f64().unwrap();
        assert!((actual - value).abs() < 1.0e-6, "{kind}: {reply}");
        assert_eq!(reply["kind"], kind);
    }
}

#[test]
fn a_wrong_shape_or_a_wrong_unit_is_refused_and_changes_nothing() {
    let mut s = Shapes::new();
    let (p, a) = (s.points[0], s.lines[0]);
    let before = s.bench.entities();
    for (kind, entities) in [
        ("parallel", vec![p, a]),
        ("tangent", vec![a]),
        ("custom", vec![a]),
    ] {
        let refused = s.constrain(kind, &entities).unwrap_err();
        assert!(refused.contains(kind), "{refused}");
    }
    let refused = s.measure("radius", &[a], "2 mm").unwrap_err();
    assert!(refused.contains("Line"), "{refused}");
    assert!(s.measure("distance", &[a], "2 rad").is_err());
    assert!(s.constrain("horizontal", &[999_999]).is_err());
    assert_eq!(s.bench.entities(), before);
}

#[test]
fn a_tangency_keeps_the_sizes_of_the_circles() {
    let mut s = Shapes::new();
    let circles = s.circles;
    s.constrain("tangent", &circles).expect("tangent");
    let radii: Vec<f64> = s
        .bench
        .of_kind("circle")
        .iter()
        .map(|row| row["radius"].as_f64().unwrap())
        .collect();
    assert!(
        (radii[0] - 0.1).abs() < 1.0e-6 && (radii[1] - 0.15).abs() < 1.0e-6,
        "{radii:?}"
    );
}

#[test]
fn a_repeated_driving_dimension_is_refused_but_a_driven_one_is_not() {
    let mut s = Shapes::new();
    let circle = s.circles[0];
    s.measure("radius", &[circle], "2 mm").expect("radius");
    let refused = s.measure("diameter", &[circle], "4 mm").unwrap_err();
    assert!(refused.contains("driven"), "{refused}");
    let body = json!({
        "sketchIndex": s.bench.sketch, "kind": "diameter", "entities": [circle],
        "expression": "4 mm", "driven": true
    });
    let reply = s.bench.ok(METHOD_SKETCH_ADD_DIMENSION, body);
    assert!((reply["value"].as_f64().unwrap() - 0.4).abs() < 1.0e-9);
}

#[test]
fn a_dimension_that_conflicts_with_another_one_over_constrains() {
    let mut s = Shapes::new();
    let line = s.lines[0];
    s.measure("distance", &[line], "10 mm").expect("length");
    let refused = s.measure("distance", &[line], "20 mm").unwrap_err();
    assert!(refused.contains("over-constrains"), "{refused}");
}

/// `sketch/vertical-13`: only a line without a length is horizontal and also vertical.
#[test]
fn a_relation_that_collapses_a_line_over_constrains() {
    let mut s = Shapes::new();
    let line = s.lines[1];
    s.constrain("horizontal", &[line]).expect("horizontal");
    let before = s.bench.entities();
    let refused = s.constrain("vertical", &[line]).unwrap_err();
    assert!(refused.contains("over-constrains"), "{refused}");
    assert_eq!(s.bench.entities(), before);
}

/// `sketch/symmetric-02`: the user compares the points with the axis, thus the axis must not move.
#[test]
fn symmetric_refuses_two_fixed_points_with_a_free_axis() {
    let mut s = Shapes::new();
    let ([p, q, _], axis) = (s.points, s.lines[2]);
    for point in [p, q] {
        s.constrain("fix", &[point]).expect("fix");
    }
    let before = s.bench.entities();
    let refused = s.bench.apply("GCSYMMETRIC", &[p, q, axis]).unwrap_err();
    assert!(refused.contains("reference or fixed geometry"), "{refused}");
    assert_eq!(s.bench.entities(), before);
}

/// Two level lines with fixed ends.
fn fixed_level_lines(s: &mut Shapes) -> [u64; 2] {
    let level = [[0.0, -1.0], [0.0, -1.2]].map(|[x, y]| {
        let ends = json!({"points": [[x, y], [x + 0.4, y]]});
        s.bench.add("line", ends)
    });
    for y in [-1.0, -1.2] {
        for x in [0.0, 0.4] {
            let end = s.bench.workspace.sketch_entities_near([x, y], 1.0e-3)[0].0;
            s.constrain("fix", &[end]).expect("fix");
        }
    }
    level
}

/// Fixed level lines are parallel already. The relation says nothing, thus the tool tells the user to
/// select other geometry, and a program gets the same answer. A fixed oblique line cannot become
/// horizontal (`horizontal-02`).
#[test]
fn a_tool_and_a_program_refuse_a_relation_of_fixed_geometry() {
    for (tool, kind) in [("GCPARALLEL", "parallel"), ("GCHORIZONTAL", "horizontal")] {
        let mut s = Shapes::new();
        let fixed = match kind {
            "parallel" => fixed_level_lines(&mut s).to_vec(),
            _ => {
                s.constrain("ground", &[s.lines[1]]).expect("ground");
                vec![s.lines[1]]
            }
        };
        let before = s.bench.entities();
        let refusals = [
            s.bench.apply(tool, &fixed).unwrap_err(),
            s.constrain(kind, &fixed).unwrap_err(),
        ];
        for refused in refusals {
            assert!(refused.contains("reference or fixed geometry"), "{refused}");
            assert!(refused.contains(&fixed[0].to_string()), "{refused}");
        }
        assert_eq!(s.bench.entities(), before);
    }
}

/// The relation was there before Fix, thus a program gets its index as for each other relation.
#[test]
fn a_program_gets_the_index_of_a_known_relation_of_fixed_geometry() {
    let mut s = Shapes::new();
    let line = s.lines[2];
    let first = s.constrain("vertical", &[line]).expect("vertical");
    s.constrain("ground", &[line]).expect("ground");
    let again = s.constrain("vertical", &[line]).expect("the same relation");
    assert_eq!(again["index"], first["index"]);
}

/// Give `tool` a click at each of `places`; returns the refusal of the last one.
fn click(s: &mut Shapes, tool: &str, places: &[[f64; 2]]) -> String {
    s.bench.type_line(tool);
    let answers = places
        .iter()
        .map(|at| s.bench.workspace.pick_with_sketch_tool(*at, 0.01));
    let last = answers.last();
    last.expect("a click").error
}

/// `horizontal-09`: the direction of a fixed line cannot change, but its midpoint is a point.
#[test]
fn the_midpoint_of_a_fixed_line_aligns_a_free_point() {
    for (tool, kind) in [("GCHORIZONTAL", "horizontal"), ("GCVERTICAL", "vertical")] {
        let mut s = Shapes::new();
        let line = s.lines[1];
        s.constrain("ground", &[line]).expect("ground");
        let away = click(&mut s, tool, &[[0.1, 0.225]]);
        assert!(away.contains("reference or fixed geometry"), "{away}");
        let mut s = Shapes::new();
        s.constrain("ground", &[line]).expect("ground");
        assert_eq!(click(&mut s, tool, &[[0.2, 0.25]]), "");
        let marks = s.annotations().len();
        let second = s.bench.workspace.pick_with_sketch_tool([0.6, 0.1], 0.01);
        assert_eq!(second.error, "");
        assert!(s.annotations().len() > marks, "{kind}: expected its mark");
        let level = usize::from(kind == "horizontal");
        let near = [[0.2, 0.1], [0.6, 0.25]][level];
        let found = s.bench.workspace.sketch_point_near(near, 1.0e-6);
        assert!(found.is_some(), "{kind}: expected the point at {near:?}");
    }
}

/// A free line takes the relation itself, thus its midpoint counts only after another point.
#[test]
fn the_midpoint_of_a_free_line_is_a_point_only_as_the_second_pick() {
    let mut s = Shapes::new();
    let points = s.bench.of_kind("point").len();
    assert_eq!(click(&mut s, "GCHORIZONTAL", &[[0.2, 0.25]]), "");
    assert_eq!(s.bench.of_kind("point").len(), points);
    let mut s = Shapes::new();
    assert_eq!(
        click(&mut s, "GCHORIZONTAL", &[[0.6, 0.1], [0.2, 0.25]]),
        ""
    );
    assert_eq!(s.bench.of_kind("point").len(), points + 1);
}

/// `dimension-arc-length-15`: near its middle, an arc gives a point to a dimension. With the arc
/// itself as the second pick, there is no size to choose. A pick at a different place gives the arc.
#[test]
fn the_middle_of_an_arc_is_a_point_for_a_dimension() {
    let mut s = Shapes::new();
    let arc = json!({"points": [[5, 0], [6, 0], [5, 1]], "ccw": true});
    s.bench.add("arc", arc);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let near_start = [5.0 + 0.2_f64.cos(), 0.2_f64.sin()];
    assert_eq!(click(&mut s, "DIM", &[[5.0 + half, half]]), "");
    assert!(s.bench.workspace.dimension_measures().is_empty());
    assert!(s.bench.workspace.dimension_preview([7.0, 2.0]).is_none());
    let second = s.bench.workspace.pick_with_sketch_tool(near_start, 0.01);
    assert_eq!(second.error, "");
    assert!(s.bench.workspace.dimension_measures().is_empty());
    s.bench.workspace.escape_command_line();
    assert_eq!(click(&mut s, "DIM", &[near_start]), "");
    let offered = s.bench.workspace.dimension_measures();
    let expected = [("Radius", true), ("Diameter", false), ("Arc Length", false)];
    assert_eq!(offered, expected);
}

/// The dimension holds the middle of the arc with a point and its relation.
#[test]
fn a_dimension_from_the_middle_of_an_arc_has_a_point_there() {
    let mut s = Shapes::new();
    let arc = json!({"points": [[5, 0], [6, 0], [5, 1]], "ccw": true});
    s.bench.add("arc", arc);
    s.bench.add("point", json!({"points": [[8, 0]]}));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let middle = [5.0 + half, half];
    let picks = [middle, [8.0, 0.0]];
    assert_eq!(click(&mut s, "DIM", &picks), "");
    let shown = s.bench.workspace.dimension_preview([7.0, 2.0]);
    assert!(shown.is_some(), "a label before the click");
    let placed = s.bench.workspace.pick_with_sketch_tool([7.0, 2.0], 0.01);
    assert_eq!(placed.error, "");
    let found = s.bench.workspace.sketch_point_near(middle, 1.0e-6);
    assert!(found.is_some(), "expected the point at {middle:?}");
}

/// `symmetric-13`: the second point tells that the pair is symmetric already, before the axis.
#[test]
fn symmetric_refuses_a_symmetric_pair_before_the_axis() {
    let mut s = Shapes::new();
    let pair = [[2.5, 0.2], [1.5, 0.2]];
    let ends = pair.map(|at| s.bench.add("point", json!({"points": [at]})));
    let first = click(&mut s, "GCSYMMETRIC", &pair);
    assert_eq!(first, "", "a new pair waits for its axis");
    s.bench.workspace.escape_command_line();
    s.constrain("symmetry", &[ends[0], ends[1], s.lines[2]])
        .expect("symmetry");
    let again = click(&mut s, "GCSYMMETRIC", &[pair[1], pair[0]]);
    assert!(again.contains("already exists"), "{again}");
}

/// `symmetric-08`: a repeated pair of circles waits for its axis.
#[test]
fn symmetric_asks_for_the_axis_of_a_symmetric_pair_of_circles() {
    let mut s = Shapes::new();
    let right = s
        .bench
        .add("circle", json!({"points": [[2.8, 0.3]], "radius": "1 mm"}));
    let left = s
        .bench
        .add("circle", json!({"points": [[1.2, 0.3]], "radius": "1 mm"}));
    s.constrain("symmetry", &[right, left, s.lines[2]])
        .expect("symmetry");
    let edges = [[2.8, 0.4], [1.2, 0.4]];
    assert_eq!(click(&mut s, "GCSYMMETRIC", &edges), "");
}

/// `collinear-07`: the lines lie on each other, and two clicks at one place take both of them.
#[test]
fn a_relation_takes_the_second_of_two_lines_at_one_place() {
    let mut s = Shapes::new();
    for x in [3.0, 3.1] {
        let ends = json!({"points": [[x, 0.0], [x + 0.4, 0.2]]});
        s.bench.add("line", ends);
    }
    let level = [[4.0, 0.0], [4.1, 0.0]].map(|[x, y]| {
        let ends = json!({"points": [[x, y], [x + 0.4, y]]});
        s.bench.add("line", ends)
    });
    s.constrain("collinear", &level).expect("collinear");
    let again = click(&mut s, "GCCOLLINEAR", &[[4.25, 0.0], [4.25, 0.0]]);
    assert!(again.contains("already exists"), "{again}");
}

/// A program joins two lines at the origin and fixes this corner. The sketch holds the point there
/// already, thus both are true and the program continues (#4436).
#[test]
fn a_program_can_join_and_fix_a_corner_at_the_origin() {
    let mut s = Shapes::new();
    let origin = s.bench.workspace.sketch_entities_near([0.0, 0.0], 1.0e-3)[0].0;
    s.constrain("coincident", &[origin, origin])
        .expect("the shared point");
    s.constrain("fix", &[origin]).expect("the held corner");
}
