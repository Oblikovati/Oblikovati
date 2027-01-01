// SPDX-License-Identifier: GPL-2.0-only
//! Two objects with the same control points, knots, and weights (#4405).

use crate::{
    feature::non_parametric_base::{BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel},
    vec3::dist,
};

/// The largest difference of two knots in the range 0 to 1, or of two weights.
const SAME_NUMBER: f64 = 1.0e-9; // tol:parameter

/// A control point and its weight.
type Point = ([f64; 3], f64);

/// The control points of a surface in rows along `u`. A curve has one row.
#[derive(Clone)]
pub(super) struct ControlForm {
    rows: Vec<Vec<Point>>,
    /// The knots across the rows, and the ones along a row, each from 0 to 1.
    knots: [Vec<f64>; 2],
}

fn points(poles: &[BsplinePoint3], weights: Option<&[f64]>) -> Vec<Point> {
    let weight = |index: usize| weights.and_then(|all| all.get(index)).copied();
    let places = poles.iter().map(|it| [it.x, it.y, it.z]).enumerate();
    places
        .map(|(index, at)| (at, weight(index).unwrap_or(1.0)))
        .collect()
}

fn unit_range(knots: &[f64]) -> Vec<f64> {
    let (Some(first), Some(last)) = (knots.first(), knots.last()) else {
        return Vec::new();
    };
    knots
        .iter()
        .map(|knot| (knot - first) / (last - first))
        .collect()
}

fn are_same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() <= SAME_NUMBER)
}

impl ControlForm {
    pub(super) fn of_surface(form: &BsplineSurfaceModel) -> Self {
        let points = points(&form.poles, form.weights.as_deref());
        let count = form.poles_v.max(1) as usize;
        Self {
            rows: points.chunks(count).map(<[_]>::to_vec).collect(),
            knots: [&form.knots_u, &form.knots_v].map(|knots| unit_range(knots)),
        }
    }

    pub(super) fn of_curve(form: &BsplineCurveModel) -> Self {
        Self {
            rows: vec![points(&form.poles, form.weights.as_deref())],
            knots: [Vec::new(), unit_range(&form.knots)],
        }
    }

    /// The same object with `u` and `v` in the place of each other.
    fn turned(&self) -> Self {
        let columns = self.rows.first().map_or(0, Vec::len);
        let column = |at: usize| self.rows.iter().map(|row| row[at]).collect();
        let [across, along] = self.knots.clone();
        Self {
            rows: (0..columns).map(column).collect(),
            knots: [along, across],
        }
    }

    /// The same object with the other direction along its rows.
    fn reversed(&self) -> Self {
        let mut other = self.clone();
        other.rows.iter_mut().for_each(|row| row.reverse());
        other.knots[1] = self.knots[1].iter().rev().map(|knot| 1.0 - knot).collect();
        other
    }

    /// Each control point is not farther than `reach` cm from the one of `other`. The directions of the
    /// parameters are not important.
    pub(super) fn is_copy_of(&self, other: &Self, reach: f64) -> bool {
        let mut turned = other.clone();
        // A turn and a change of the direction give each of the eight sequences in turn.
        (0..8).any(|step| {
            if step > 0 {
                turned = if step % 2 == 1 {
                    turned.reversed()
                } else {
                    turned.turned()
                };
            }
            self.is_near(&turned, reach)
        })
    }

    fn is_near(&self, other: &Self, reach: f64) -> bool {
        let same_point =
            |(a, b): (&Point, &Point)| dist(a.0, b.0) <= reach && (a.1 - b.1).abs() <= SAME_NUMBER;
        let same_row = |(a, b): (&Vec<Point>, &Vec<Point>)| {
            a.len() == b.len() && a.iter().zip(b).all(same_point)
        };
        let same_knots = || (0..2).all(|axis| are_same(&self.knots[axis], &other.knots[axis]));
        self.rows.len() == other.rows.len()
            && self.rows.iter().zip(&other.rows).all(same_row)
            && same_knots()
    }
}
