// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::f64::consts::FRAC_1_SQRT_2;

const TOL: f64 = 1e-10;

fn bend() -> NurbsCurve3D {
    let points = vec![[0.0; 3], [1.0, 3.0, 0.0], [3.0, -1.0, 1.0], [5.0, 2.0, 0.0]];
    NurbsCurve3D::from_explicit(2, points, None, vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0]).unwrap()
}

/// A circle with a radius of 2 cm from four rational arcs.
fn circle(z: f64) -> NurbsCurve3D {
    let at = [
        [2.0, 0.0],
        [2.0, 2.0],
        [0.0, 2.0],
        [-2.0, 2.0],
        [-2.0, 0.0],
        [-2.0, -2.0],
        [0.0, -2.0],
        [2.0, -2.0],
        [2.0, 0.0],
    ];
    let points = at.iter().map(|[x, y]| [*x, *y, z]).collect();
    let weights = (0..9).map(|i| [1.0, FRAC_1_SQRT_2][i % 2]).collect();
    let knots = [
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ];
    NurbsCurve3D::from_explicit(2, points, Some(weights), knots.to_vec()).unwrap()
}

/// `rows` as the U rows of a patch that is straight along V.
fn ruled(rows: [&NurbsCurve3D; 2]) -> NurbsSurfacePatch {
    let count = rows[0].control_points.len();
    let grid = (0..count).map(|i| rows.map(|row| row.control_points[i]).to_vec());
    let weights = rows[0].weights.as_ref().map(|w| {
        let pairs = w.iter().map(|weight| vec![*weight; 2]);
        pairs.collect()
    });
    let along = rows[0].knots.clone();
    let across = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(rows[0].degree, 1, along, across, grid.collect(), weights).unwrap()
}

fn assert_near(a: [f64; 3], b: [f64; 3]) {
    assert!(vec3::dist(a, b) < TOL, "{a:?} != {b:?}");
}

#[test]
fn the_pieces_of_a_curve_keep_its_shape_and_its_parameters() {
    let whole = bend();
    let pieces = detach_curve(&whole, 0.3).unwrap();
    let ranges: Vec<_> = pieces.iter().map(NurbsCurve3D::domain).collect();
    assert_eq!(ranges, [(0.0, 0.3), (0.3, 1.0)]);
    for (piece, (start, end)) in pieces.iter().zip(ranges) {
        for step in 0..=8 {
            let u = start + (end - start) * f64::from(step) / 8.0;
            assert_near(piece.eval(u), whole.eval(u));
        }
    }
}

#[test]
fn a_closed_curve_stays_in_one_piece_that_starts_at_the_parameter() {
    let whole = circle(0.0);
    for at in [0.3, 0.5] {
        let pieces = detach_curve(&whole, at).unwrap();
        let [open] = pieces.as_slice() else {
            panic!("{pieces:?}");
        };
        assert_eq!(open.domain(), (at, at + 1.0));
        for step in 0..=16 {
            let u = at + f64::from(step) / 16.0;
            assert_near(open.eval(u), whole.eval(if u > 1.0 { u - 1.0 } else { u }));
        }
    }
}

#[test]
fn a_patch_has_two_pieces_with_a_common_border() {
    let patch = ruled([&bend(), &bend().translated_by_z(4.0)]);
    for in_v in [false, true] {
        let pieces = detach_patch(&patch, in_v, 0.5).unwrap();
        let [start, end] = pieces.as_slice() else {
            panic!("{pieces:?}");
        };
        for step in 0..=8 {
            let t = f64::from(step) / 8.0;
            let place = if in_v { (t, 0.5) } else { (0.5, t) };
            let expected = patch.eval(place.0, place.1);
            assert_near(start.eval(place.0, place.1), expected);
            assert_near(end.eval(place.0, place.1), expected);
        }
    }
}

#[test]
fn a_closed_patch_stays_in_one_piece_only_in_its_closed_direction() {
    let tube = ruled([&circle(0.0), &circle(3.0)]);
    let along = detach_patch(&tube, false, 0.3).unwrap();
    assert_eq!(along.len(), 1);
    assert_near(along[0].eval(0.8, 0.5), tube.eval(0.8, 0.5));
    assert_near(along[0].eval(1.2, 0.5), tube.eval(0.2, 0.5));
    assert_eq!(detach_patch(&tube, true, 0.3).unwrap().len(), 2);
}

#[test]
fn an_end_of_the_range_is_refused() {
    for at in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
        let error = detach_curve(&bend(), at).unwrap_err();
        assert!(error.contains("between 0 and 1"), "{error}");
        assert!(detach_patch(&ruled([&circle(0.0), &circle(1.0)]), true, at).is_err());
    }
}

trait Lifted {
    fn translated_by_z(self, height: f64) -> Self;
}

impl Lifted for NurbsCurve3D {
    fn translated_by_z(mut self, height: f64) -> Self {
        self.control_points
            .iter_mut()
            .for_each(|at| at[2] += height);
        self
    }
}
