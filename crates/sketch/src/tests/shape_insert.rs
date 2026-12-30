// SPDX-License-Identifier: GPL-2.0-only
//! Geometry of the composite shapes that the contract inserts (#4308).

use crate::parameter::ParameterCollection;
use crate::sketch::{Sketch2D, SketchEntityId as Id, SketchError};
use oblikovati_foundation::UnitsOfMeasure;
use std::f64::consts::{FRAC_PI_2, TAU};

const NEAR: f64 = 1.0e-9; // tol:test-coordinates

type Points<'a> = &'a [[f64; 2]];

fn ids_from(first: u64) -> impl FnMut() -> Result<Id, SketchError> {
    let mut next = first;
    move || {
        next += 1;
        Ok(Id(next - 1))
    }
}

fn at(sketch: &Sketch2D, id: Id) -> [f64; 2] {
    sketch.point(id).expect("point").position
}

fn gap(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < NEAR,
        "{actual}, expected {expected}"
    );
}

fn ends(sketch: &Sketch2D, line: Id) -> [[f64; 2]; 2] {
    let line = sketch.line(line).expect("line");
    line.endpoints.map(|id| at(sketch, id))
}

#[test]
fn a_polygon_has_equal_sides_on_a_construction_circle() {
    for inscribed in [true, false] {
        let mut sketch = Sketch2D::default();
        let made = sketch.insert_polygon([1., 1.], [3., 1.], 6, inscribed, false, ids_from(1));
        let (points, curves) = made.expect("polygon");
        assert_eq!((points.len(), curves.len()), (7, 7));
        let reach = if inscribed {
            2.0
        } else {
            2.0 / 30_f64.to_radians().cos()
        };
        for &corner in &points[1..] {
            near(gap(at(&sketch, points[0]), at(&sketch, corner)), reach);
        }
        for &side in &curves[..6] {
            let [a, b] = ends(&sketch, side);
            near(gap(a, b), reach);
        }
        near(sketch.circle(curves[6]).expect("circle").radius, reach);
        assert!(
            sketch.is_construction(curves[6]).expect("role")
                && !sketch.is_construction(curves[0]).expect("role")
        );
    }
    let two = Sketch2D::default().insert_polygon([0.; 2], [1., 0.], 2, true, false, ids_from(1));
    assert!(two.expect_err("two sides").to_string().contains('2'));
}

/// The centres of the two round ends of a slot.
fn slot(variant: &str, points: &[[f64; 2]], sweep: (bool, f64)) -> (Sketch2D, Vec<Id>) {
    let mut sketch = Sketch2D::default();
    let made = sketch.insert_slot(variant, points, 1.0, sweep, true, ids_from(1));
    let (_, curves) = made.unwrap_or_else(|cause| panic!("{variant}: {cause}"));
    assert!(
        curves
            .iter()
            .all(|&curve| sketch.is_construction(curve).expect("role")),
        "{variant}"
    );
    (sketch, curves)
}

fn cap_centers(sketch: &Sketch2D, curves: &[Id]) -> Vec<[f64; 2]> {
    let arcs = curves.iter().filter_map(|&id| sketch.arc(id).ok());
    let caps =
        arcs.filter(|arc| (gap(at(sketch, arc.center), at(sketch, arc.start)) - 0.5).abs() < NEAR);
    caps.map(|arc| at(sketch, arc.center)).collect()
}

fn assert_caps(sketch: &Sketch2D, curves: &[Id], expected: [[f64; 2]; 2]) {
    let caps = cap_centers(sketch, curves);
    assert_eq!(caps.len(), 2);
    for center in expected {
        assert!(
            caps.iter().any(|cap| gap(*cap, center) < NEAR),
            "{caps:?}, expected {center:?}"
        );
    }
}

#[test]
fn a_straight_slot_has_its_round_ends_where_the_variant_says() {
    let points = [[0., 0.], [4., 0.]];
    for (variant, expected) in [
        ("", [[0., 0.], [4., 0.]]),
        ("centerToCenter", [[0., 0.], [4., 0.]]),
        ("overall", [[0.5, 0.], [3.5, 0.]]),
        ("slotCenter", [[-4., 0.], [4., 0.]]),
    ] {
        let (sketch, curves) = slot(variant, &points, (true, 0.0));
        assert_eq!(curves.len(), 4);
        assert_caps(&sketch, &curves, expected);
    }
}

#[test]
fn an_arc_slot_follows_its_center_line() {
    let (start, end) = ([4., 0.], [0., 4.]);
    let middle = [4.0 * 0.5_f64.sqrt(); 2];
    let quarter = [[0., 0.], start, end];
    let cases: [(&str, Points<'_>, (bool, f64)); 3] = [
        ("arc", &quarter, (true, 0.0)),
        ("arcThreePoint", &[start, end, middle], (false, 0.0)),
        ("arcCenterPoint", &[[0., 0.], start], (false, FRAC_PI_2)),
    ];
    for (variant, points, sweep) in cases {
        let (sketch, curves) = slot(variant, points, sweep);
        assert_caps(&sketch, &curves, [start, end]);
        let mut radii: Vec<f64> = curves
            .iter()
            .filter_map(|&id| sketch.arc(id).ok())
            .map(|arc| gap(at(&sketch, arc.center), at(&sketch, arc.start)))
            .collect();
        radii.sort_by(f64::total_cmp);
        near(radii[2], 3.5);
        near(radii[3], 4.5);
    }
}

#[test]
fn a_slot_refuses_a_wrong_variant_or_wrong_points() {
    let cases: [(&str, &[[f64; 2]], &str); 4] = [
        ("wavy", &[[0., 0.], [1., 0.]], "\"wavy\""),
        ("overall", &[[0., 0.]], "expected exactly 2 defining points"),
        (
            "arc",
            &[[0., 0.], [1., 0.]],
            "expected exactly 3 defining points",
        ),
        (
            "arcThreePoint",
            &[[0., 0.], [2., 0.], [1., 0.]],
            "arcThreePoint slot",
        ),
    ];
    for (variant, points, expected) in cases {
        let mut sketch = Sketch2D::default();
        let refused = sketch.insert_slot(variant, points, 1.0, (true, 0.0), false, ids_from(1));
        let reason = refused.expect_err(variant).to_string();
        assert!(reason.contains(expected), "{reason}");
        assert!(sketch.owned_entity_ids().is_empty());
    }
}

#[test]
fn a_rectangle_has_the_corners_of_its_variant() {
    let cases: [(&str, Points<'_>, [f64; 2], [f64; 2]); 3] = [
        ("corners", &[[0., 0.], [4., 3.]], [0., 0.], [4., 3.]),
        ("center", &[[0., 0.], [4., 3.]], [-4., -3.], [4., 3.]),
        (
            "threePoint",
            &[[0., 0.], [4., 0.], [4., 3.]],
            [0., 0.],
            [4., 3.],
        ),
    ];
    for (variant, points, low, high) in cases {
        let mut sketch = Sketch2D::default();
        let made = sketch.insert_rectangle(variant, points, false, ids_from(1));
        let (corners, sides) = made.expect(variant);
        assert_eq!((corners.len(), sides.len()), (4, 4));
        let corners: Vec<_> = corners.into_iter().map(|id| at(&sketch, id)).collect();
        for corner in [low, high, [low[0], high[1]], [high[0], low[1]]] {
            assert!(
                corners.iter().any(|at| gap(*at, corner) < NEAR),
                "{variant}: {corners:?}"
            );
        }
    }
    let refused =
        Sketch2D::default().insert_rectangle("threePoint", &[[0.; 2]; 2], false, ids_from(1));
    let reason = refused.expect_err("two points").to_string();
    assert!(reason.contains("with 2 points"), "{reason}");
}

#[test]
fn a_polyline_shares_its_corners() {
    let points = [[0., 0.], [2., 0.], [2., 1.]];
    for (closed, sides) in [(false, 2), (true, 3)] {
        let mut sketch = Sketch2D::default();
        let made = sketch.insert_polyline(&points, closed, true, ids_from(1));
        let (corners, lines) = made.expect("polyline");
        assert_eq!((corners.len(), lines.len()), (3, sides));
        assert_eq!(ends(&sketch, lines[1]), [points[1], points[2]]);
        assert!(sketch.is_construction(lines[0]).expect("role"));
    }
    let single = Sketch2D::default().insert_polyline(&points[..1], false, false, ids_from(1));
    assert!(single.is_err());
}

fn equation(
    variant: &str,
    exprs: (&str, &str),
    range: [f64; 2],
) -> Result<(Sketch2D, Id, usize), String> {
    let sheet = ParameterCollection::new(UnitsOfMeasure::default());
    let mut sketch = Sketch2D::default();
    let made = sketch.insert_equation_curve(variant, exprs, range, true, &sheet, ids_from(1));
    let (id, ends) = made.map_err(|cause| cause.to_string())?;
    Ok((sketch, id, ends.len()))
}

#[test]
fn an_equation_curve_goes_through_the_calculated_points() {
    let circle = ("2 cm * cos(t * 1 rad)", "2 cm * sin(t * 1 rad)");
    let (sketch, id, ends) = equation("parametric", circle, [0.0, FRAC_PI_2]).expect("quarter");
    let curve = sketch.equation_curve(id).expect("curve");
    assert_eq!(ends, 2);
    assert!(sketch.is_construction(id).expect("role"));
    assert!(
        curve
            .samples
            .iter()
            .all(|at| (at[0].hypot(at[1]) - 2.0).abs() < 1e-6)
    );
    let last = *curve.samples.last().expect("samples");
    assert!(gap(last, [0., 2.]) < 1e-6, "{last:?}");
    let (sketch, id, ends) = equation("", circle, [0.0, TAU]).expect("full circle");
    assert_eq!((ends, sketch.points().len()), (0, 0));
    assert!(
        sketch
            .equation_curve(id)
            .expect("curve")
            .endpoints
            .is_none()
    );
}

#[test]
fn an_equation_curve_refuses_wrong_bounds_and_variants() {
    let line = ("t * 1 cm", "0 cm");
    for (variant, range, expected) in [
        ("parametric", [1.0, 1.0], "expected finite t0 < t1"),
        (
            "parametric",
            [0.0, f64::INFINITY],
            "expected finite t0 < t1",
        ),
        ("spiral", [0.0, 1.0], "\"spiral\""),
    ] {
        let reason = equation(variant, line, range)
            .map(|_| ())
            .expect_err(expected);
        assert!(reason.contains(expected), "{reason}");
    }
    let unknown = equation("parametric", ("nothing * t", "0 cm"), [0., 1.]).map(|_| ());
    assert!(unknown.expect_err("unknown name").contains("nothing * t"));
}

#[test]
fn a_bridge_continues_the_direction_of_both_lines() {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(1, [0., 0.]), (2, [2., 0.]), (4, [5., 3.]), (5, [5., 6.])] {
        sketch.add_defining_point(Id(id), at).expect("point");
    }
    sketch.add_line(Id(3), [Id(1), Id(2)]).expect("line");
    sketch.add_line(Id(6), [Id(4), Id(5)]).expect("line");
    let made = sketch.insert_bridge_curve(
        [(Id(3), [2., 0.]), (Id(6), [5., 3.])],
        true,
        (&ParameterCollection::new(Default::default()), &[]),
        ids_from(10),
    );
    let (bridge, vertices) = made.expect("bridge");
    assert_eq!((vertices[0], vertices[3]), (Id(2), Id(4)));
    assert!(sketch.is_construction(bridge).expect("role"));
    let [first, second] = [at(&sketch, vertices[1]), at(&sketch, vertices[2])];
    assert!(
        first[0] > 2.0 && first[1].abs() < NEAR,
        "{first:?} continues the level line"
    );
    assert!(
        second[1] < 3.0 && (second[0] - 5.0).abs() < NEAR,
        "{second:?} meets the upright line"
    );
}
