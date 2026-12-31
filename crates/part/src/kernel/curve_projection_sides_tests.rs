// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// A closed curve of degree 2 with corners at X -1 and 1 that is round at no other place.
fn lens() -> NurbsCurve3D {
    let points = vec![
        [0.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let ends = |at: f64| [at; 2];
    let knots = [
        vec![0.0; 3],
        ends(1.0).into(),
        ends(2.0).into(),
        ends(3.0).into(),
    ];
    let knots = [knots.concat(), vec![4.0; 3]].concat();
    NurbsCurve3D::from_explicit(2, points, None, knots).unwrap()
}

#[test]
fn a_loop_becomes_its_front_and_its_back() {
    let parts = split_at_outline(lens(), [0.0, 1.0, 0.0]).unwrap();
    assert_eq!(parts.len(), 2);
    let middles = parts.iter().map(|part| {
        let (start, end) = part.domain();
        let ends = [start, end].map(|at| part.eval(at)[0].abs());
        assert!(ends.iter().all(|x| (x - 1.0).abs() < 1e-9), "{ends:?}");
        part.eval(0.5 * (start + end))[1]
    });
    let middles: Vec<f64> = middles.collect();
    assert!(middles[0] * middles[1] < -0.9, "{middles:?}");
}

#[test]
fn a_curve_that_does_not_turn_stays_complete() {
    let points = vec![[0.0; 3], [1.0, 2.0, 0.0], [2.0, -1.0, 0.0], [3.0, 0.0, 0.0]];
    let curve = NurbsCurve3D::from_cvs(3, points, None).unwrap();
    let parts = split_at_outline(curve.clone(), [0.0, 1.0, 0.0]).unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].control_points, curve.control_points);
}

#[test]
fn a_line_along_the_direction_has_no_side() {
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0; 3], [0.0, 2.0, 0.0]], None).unwrap();
    assert_eq!(split_at_outline(line, [0.0, 1.0, 0.0]).unwrap().len(), 1);
}
