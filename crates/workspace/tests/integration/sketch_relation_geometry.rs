// SPDX-License-Identifier: GPL-2.0-only
//! The solver keeps each relation of the API after a later edit. These tests read the solved
//! geometry, because a correct reply does not prove a correct sketch (#4396).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

type Point = [f64; 2];

/// Shapes at general positions, and a parameter `size` that later drives one of them.
struct Drawing {
    bench: SketchBench,
    a: u64,
    /// The end point of the first line.
    a_end: u64,
    b: u64,
    axis: u64,
    circles: [u64; 2],
}

fn minus(p: Point, q: Point) -> Point {
    [p[0] - q[0], p[1] - q[1]]
}

fn cross(p: Point, q: Point) -> f64 {
    p[0] * q[1] - p[1] * q[0]
}

fn dot(p: Point, q: Point) -> f64 {
    p[0] * q[0] + p[1] * q[1]
}

fn length(p: Point) -> f64 {
    p[0].hypot(p[1])
}

fn near(kind: &str, actual: f64, expected: f64) {
    let gap = (actual - expected).abs();
    assert!(gap < 1.0e-6, "{kind}: {actual}, expected {expected}");
}

impl Drawing {
    fn new() -> Self {
        let mut bench = SketchBench::open();
        let size = json!({"name": "size", "expression": "30 mm"});
        bench.ok(METHOD_PARAMETERS_ADD, size);
        let first = json!({"points": [[1.0, 1.0], [4.0, 1.5]]});
        let (a, ends) = bench.add_with_points("line", first);
        let mut line = |a: Point, b: Point| bench.add("line", json!({"points": [a, b]}));
        let b = line([1.0, 3.0], [4.0, 5.0]);
        let axis = line([9.0, -5.0], [9.0, 5.0]);
        let mut circle = |at: Point, radius: &str| {
            bench.add("circle", json!({"points": [at], "radius": radius}))
        };
        let circles = [circle([12.0, 1.0], "10 mm"), circle([16.0, 1.5], "15 mm")];
        Self {
            bench,
            a,
            a_end: ends[1],
            b,
            axis,
            circles,
        }
    }

    fn constrain(&mut self, kind: &str, entities: &[u64]) {
        let body = json!({"sketchIndex": self.bench.sketch, "kind": kind, "entities": entities});
        self.bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, body);
    }

    fn drive(&mut self, kind: &str, entities: &[u64], expression: &str) -> String {
        let body = json!({
            "sketchIndex": self.bench.sketch, "kind": kind, "entities": entities,
            "expression": expression
        });
        let reply = self.bench.ok(METHOD_SKETCH_ADD_DIMENSION, body);
        reply["parameter"].as_str().expect("parameter").to_owned()
    }

    fn set_param(&mut self, name: &str, expression: &str) {
        let change = json!({"name": name, "expression": expression});
        self.bench.ok(METHOD_PARAMETERS_SET, change);
    }

    fn set_size(&mut self, expression: &str) {
        self.set_param("size", expression);
    }

    fn row(&mut self, id: u64) -> Value {
        let mut rows = self.bench.entities();
        rows.retain(|row| row["id"] == id);
        rows.pop().expect("entity")
    }

    fn point(&mut self, id: u64, index: usize) -> Point {
        let row = self.row(id);
        let at = |axis: usize| row["points"][index][axis].as_f64().expect("coordinate");
        [at(0), at(1)]
    }

    fn ends(&mut self, line: u64) -> [Point; 2] {
        [self.point(line, 0), self.point(line, 1)]
    }

    fn direction(&mut self, line: u64) -> Point {
        let [start, end] = self.ends(line);
        minus(end, start)
    }

    fn radius(&mut self, circle: u64) -> f64 {
        self.row(circle)["radius"].as_f64().expect("radius")
    }

    /// Relate the lines, then make the first line 50 mm long with the parameter.
    fn related_lines(kind: &str) -> (Self, [Point; 2]) {
        let mut drawing = Self::new();
        let (a, b) = (drawing.a, drawing.b);
        drawing.constrain(kind, &[a, b]);
        drawing.drive("distance", &[a], "size");
        drawing.set_size("50 mm");
        let directions = [drawing.direction(a), drawing.direction(b)];
        near(kind, length(directions[0]), 5.0);
        assert!(length(directions[1]) > 0.1, "{kind}: {directions:?}");
        (drawing, directions)
    }

    /// Relate the circles, then make the first radius 25 mm with the parameter.
    fn related_circles(kind: &str) -> (Self, [f64; 2], f64) {
        let mut drawing = Self::new();
        let [c, d] = drawing.circles;
        drawing.constrain(kind, &[c, d]);
        drawing.drive("radius", &[c], "size");
        drawing.set_size("25 mm");
        let radii = [drawing.radius(c), drawing.radius(d)];
        near(kind, radii[0], 2.5);
        let centers = [drawing.point(c, 0), drawing.point(d, 0)];
        (drawing, radii, length(minus(centers[0], centers[1])))
    }
}

#[test]
fn line_relations_stay_after_a_parameter_edit() {
    let (_, [a, b]) = Drawing::related_lines("parallel");
    near("parallel", cross(a, b), 0.0);
    let (_, [a, b]) = Drawing::related_lines("perpendicular");
    near("perpendicular", dot(a, b), 0.0);
    let (_, [_, b]) = Drawing::related_lines("equalLength");
    near("equalLength", length(b), 5.0);
    let (mut drawing, [a, b]) = Drawing::related_lines("collinear");
    near("collinear", cross(a, b), 0.0);
    let offset = minus(drawing.point(drawing.b, 0), drawing.point(drawing.a, 0));
    near("collinear", cross(a, offset), 0.0);
}

#[test]
fn circle_relations_stay_after_a_parameter_edit() {
    let (_, _, centers) = Drawing::related_circles("concentric");
    near("concentric", centers, 0.0);
    let (_, [_, second], _) = Drawing::related_circles("equalRadius");
    near("equalRadius", second, 2.5);
    let (_, [first, second], centers) = Drawing::related_circles("tangent");
    near("tangent", centers, first + second);
}

#[test]
fn a_symmetry_stays_after_a_parameter_edit() {
    let mut drawing = Drawing::new();
    let (axis, [c, d]) = (drawing.axis, drawing.circles);
    drawing.constrain("ground", &[axis]);
    drawing.constrain("symmetry", &[c, d, axis]);
    drawing.drive("radius", &[c], "size");
    drawing.set_size("25 mm");
    near("symmetry", drawing.radius(d), 2.5);
    let (first, second) = (drawing.point(c, 0), drawing.point(d, 0));
    near("symmetry", first[0] + second[0], 18.0);
    near("symmetry", first[1], second[1]);
}

#[test]
fn a_symmetry_of_equal_circles_adds_no_redundant_equation() {
    let freedoms = |equal: bool| {
        let mut drawing = Drawing::new();
        let (axis, [c, d]) = (drawing.axis, drawing.circles);
        if equal {
            drawing.constrain("equalRadius", &[c, d]);
        }
        drawing.constrain("symmetry", &[c, d, axis]);
        let body = json!({"sketchIndex": drawing.bench.sketch});
        let state = drawing.bench.ok(METHOD_SKETCH_CONSTRAINT_STATUS, body);
        ["dof", "redundant"].map(|count| state[count].as_i64().expect("count"))
    };
    assert_eq!(freedoms(true), freedoms(false));
    assert_eq!(freedoms(true)[1], 0);
}

#[test]
fn a_spline_continues_smoothly_from_a_line_after_a_parameter_edit() {
    let mut drawing = Drawing::new();
    let line = drawing.a;
    let fields = json!({"points": [[4.0, 1.5], [6.0, 4.0], [8.0, 3.0], [9.0, 0.0]]});
    let (spline, poles) = drawing.bench.add_with_points("controlSpline", fields);
    drawing.constrain("coincident", &[drawing.a_end, poles[0]]);
    drawing.constrain("smooth", &[line, spline]);
    drawing.drive("distance", &[line], "size");
    drawing.set_size("50 mm");
    let along = drawing.direction(line);
    near("smooth", length(along), 5.0);
    let poles = [0, 1, 2].map(|index| drawing.point(spline, index));
    // The tangent and the curvature of the spline continue those of the line.
    near("smooth", cross(along, minus(poles[1], poles[0])), 0.0);
    near("smooth", cross(along, minus(poles[2], poles[0])), 0.0);
}

#[test]
fn each_dimension_kind_follows_its_parameter() {
    let mut drawing = Drawing::new();
    let circle = drawing.circles[0];
    drawing.drive("diameter", &[circle], "size + 1 mm");
    drawing.set_size("40 mm");
    near("diameter", drawing.radius(circle), 2.05);

    let mut drawing = Drawing::new();
    let (a, b) = (drawing.a, drawing.b);
    let turn = json!({"name": "turn", "expression": "20 deg"});
    drawing.bench.ok(METHOD_PARAMETERS_ADD, turn);
    drawing.drive("angle", &[a, b], "turn");
    let change = json!({"name": "turn", "expression": "60 deg"});
    drawing.bench.ok(METHOD_PARAMETERS_SET, change);
    let (a, b) = (drawing.direction(a), drawing.direction(b));
    near("angle", dot(a, b) / (length(a) * length(b)), 0.5);

    let mut drawing = Drawing::new();
    let fields = json!({"points": [[0.0, 8.0], [2.0, 8.0], [0.0, 10.0]], "ccw": true});
    let arc = drawing.bench.add("arc", fields);
    drawing.drive("arcLength", &[arc], "size");
    drawing.set_size("40 mm");
    let [center, start, end] = [0, 1, 2].map(|index| drawing.point(arc, index));
    let (from, to) = (minus(start, center), minus(end, center));
    let sweep = cross(from, to).atan2(dot(from, to));
    let sweep = sweep.rem_euclid(std::f64::consts::TAU);
    near("arcLength", length(from) * sweep, 4.0);
}

/// Run a sketch tool with API methods only: select, start the tool, and type its input.
fn run_tool(bench: &mut SketchBench, word: &str, entities: &[u64], input: &[&str]) {
    let sketch = bench.sketch_id();
    let refs: Vec<String> = entities
        .iter()
        .map(|id| format!("sketch:{sketch}/entity/{id}"))
        .collect();
    bench.ok(
        METHOD_MODEL_SELECT,
        json!({"refs": refs, "mode": "replace"}),
    );
    for line in std::iter::once(&word).chain(input) {
        let reply = bench.ok(METHOD_COMMAND_LINE_SUBMIT, json!({"line": line}));
        assert_eq!(reply["error"].as_str().unwrap_or(""), "", "{word} {line}");
    }
}

#[test]
fn an_api_client_scales_the_selected_geometry_about_a_point() {
    let mut drawing = Drawing::new();
    let (line, circle) = (drawing.a, drawing.circles[0]);
    run_tool(
        &mut drawing.bench,
        "SCALE",
        &[line, circle],
        &["3", "10,10"],
    );
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [10.0, 2.5]]);
    near("scale", drawing.radius(circle), 3.0);
    assert_eq!(drawing.point(circle, 0), [34.0, 1.0]);
}

#[test]
fn an_api_client_stretches_one_end_and_the_other_end_stays() {
    let mut drawing = Drawing::new();
    let (line, end) = (drawing.a, drawing.a_end);
    run_tool(&mut drawing.bench, "STRETCH", &[end], &["0,0", "20,5"]);
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [6.0, 2.0]]);
    let shift = json!({
        "sketchIndex": drawing.bench.sketch, "op": "move", "entities": [end], "vector": [1, 0]
    });
    drawing.bench.ok(METHOD_SKETCH_TRANSFORM, shift);
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [7.0, 2.0]]);
}

#[test]
fn one_command_line_stretches_two_selected_points() {
    let mut drawing = Drawing::new();
    let line = drawing.a;
    let ends = json!({"points": [[1.0, 3.0], [4.0, 5.0]]});
    let (other, points) = drawing.bench.add_with_points("line", ends);
    let picked = [drawing.a_end, points[1]];
    run_tool(&mut drawing.bench, "STRETCH 0,0 20,5", &picked, &[]);
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [6.0, 2.0]]);
    assert_eq!(drawing.ends(other), [[1.0, 3.0], [6.0, 5.5]]);
}

#[test]
fn stretch_and_scale_transforms_edit_sketch_geometry_and_reject_unknown_ops() {
    let mut drawing = Drawing::new();
    let (line, end) = (drawing.a, drawing.a_end);
    let stretch = json!({
        "sketchIndex": drawing.bench.sketch,
        "op": "stretch",
        "entities": [end],
        "vector": [2.0, 0.5]
    });
    drawing.bench.ok(METHOD_SKETCH_TRANSFORM, stretch);
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [6.0, 2.0]]);

    let scale = json!({
        "sketchIndex": drawing.bench.sketch,
        "op": "scale",
        "entities": [line],
        "center": [1.0, 1.0],
        "vector": [2.0, 2.0]
    });
    drawing.bench.ok(METHOD_SKETCH_TRANSFORM, scale);
    assert_eq!(drawing.ends(line), [[1.0, 1.0], [11.0, 3.0]]);

    let body = json!({"sketchIndex": drawing.bench.sketch, "op": "shear", "entities": [line]});
    let refused = drawing
        .bench
        .call(METHOD_SKETCH_TRANSFORM, body)
        .unwrap_err();
    assert!(
        refused.contains("move, rotate, copy, mirror, stretch, or scale"),
        "{refused}"
    );
}

#[test]
fn dimensions_follow_chained_dimension_expressions_and_angle_literals() {
    let mut drawing = Drawing::new();
    let base = drawing.drive("distance", &[drawing.a], "15 mm");
    let circle = drawing.circles[0];
    let arc_fields = json!({"points": [[0.0, 8.0], [2.0, 8.0], [0.0, 10.0]], "ccw": true});
    let arc = drawing.bench.add("arc", arc_fields);
    drawing.drive("diameter", &[circle], &format!("2 * {base}"));
    drawing.drive("arcLength", &[arc], &format!("2 * {base}"));
    drawing.set_param(&base, "20 mm");
    near("diameter from 2 * d0", drawing.radius(circle), 2.0);
    let [center, start, end] = [0, 1, 2].map(|index| drawing.point(arc, index));
    let (from, to) = (minus(start, center), minus(end, center));
    let sweep = cross(from, to)
        .atan2(dot(from, to))
        .rem_euclid(std::f64::consts::TAU);
    near("arcLength from 2 * d0", length(from) * sweep, 4.0);
}

#[test]
fn angle_dimension_accepts_degree_literal_and_arithmetic_expression() {
    let mut drawing = Drawing::new();
    let (a, b) = (drawing.a, drawing.b);
    let angle_param = drawing.drive("angle", &[a, b], "45 deg");
    let cosine = |d: &mut Drawing| {
        let (u, v) = (d.direction(a), d.direction(b));
        dot(u, v) / (length(u) * length(v))
    };
    near(
        "angle 45 deg",
        cosine(&mut drawing),
        std::f64::consts::FRAC_1_SQRT_2,
    );
    drawing.bench.ok(
        METHOD_PARAMETERS_ADD,
        json!({"name": "turn", "expression": "15 deg"}),
    );
    drawing.set_param(&angle_param, "2 * turn + 30 deg");
    near("angle 60 deg", cosine(&mut drawing), 0.5);
    drawing.set_param("turn", "30 deg");
    near("angle 90 deg", cosine(&mut drawing), 0.0);
}

#[test]
fn line_circle_tangent_stays_after_a_radius_edit() {
    let mut drawing = Drawing::new();
    let (line, circle) = (drawing.a, drawing.circles[0]);
    drawing.constrain("ground", &[line]);
    drawing.constrain("tangent", &[line, circle]);
    drawing.drive("radius", &[circle], "size");
    drawing.set_size("25 mm");
    let [start, _] = drawing.ends(line);
    let dir = drawing.direction(line);
    let dist = cross(dir, minus(drawing.point(circle, 0), start)).abs() / length(dir);
    near("line-circle tangent", dist, 2.5);
}

#[test]
fn point_symmetry_stays_after_a_parameter_edit() {
    let mut drawing = Drawing::new();
    let axis = drawing.axis;
    let p = drawing.bench.add("point", json!({"points": [[5.0, 2.0]]}));
    let q = drawing.bench.add("point", json!({"points": [[13.0, 4.0]]}));
    let origin = drawing.bench.add("point", json!({"points": [[0.0, 2.0]]}));
    drawing.constrain("ground", &[axis]);
    drawing.constrain("ground", &[origin]);
    drawing.constrain("symmetry", &[p, q, axis]);
    drawing.drive("distance", &[origin, p], "size");
    drawing.set_size("40 mm");
    let (p_pos, q_pos) = (drawing.point(p, 0), drawing.point(q, 0));
    near("point symmetry x", p_pos[0] + q_pos[0], 18.0);
    near("point symmetry y", p_pos[1], q_pos[1]);
}
