// SPDX-License-Identifier: GPL-2.0-only
//! The least-squares fit of a curve with given knots to a curve (#4405).
use crate::{
    surfacing::{
        curves::NurbsCurve3D,
        curves_math::{basis_funs_ders, find_span, solve_linear_system_3d},
    },
    tolerances::CURVE_PARAM_KNOT_TOL,
    vec3,
};

type Vec3 = [f64; 3];

/// The weight of an even control polygon, as a part of the weight of the distance.
const STIFFNESS: f64 = 0.1;

#[derive(Clone, Copy)]
pub(super) struct FitOptions {
    pub(super) keeps_tangents: bool,
    pub(super) is_smooth: bool,
}

/// One condition on the points of the curve: the sum of them with these factors is `wanted`.
struct Row {
    first: usize,
    factors: Vec<f64>,
    wanted: Vec3,
}

/// Fit a curve with these knots to the source. Both have parameters from 0 to 1.
pub(super) fn fit_curve(
    (source, source_knots): (&NurbsCurve3D, &[f64]),
    (degree, knots): (usize, Vec<f64>),
    options: FitOptions,
) -> Result<NurbsCurve3D, String> {
    let count = knots.len() - degree - 1;
    let mut rows = sample_rows((source, source_knots), degree, &knots);
    if options.is_smooth {
        rows.extend(even_rows(&rows, count));
    }
    let fixed = fixed_points(source, (degree, &knots), options.keeps_tangents);
    let points = solved_points(&rows, &fixed, count)?;
    NurbsCurve3D::from_explicit(degree, points, None, knots)
}

/// Each span of both curves has more places than the curve has points there, thus the fit has one
/// solution.
fn sample_rows(
    (source, source_knots): (&NurbsCurve3D, &[f64]),
    degree: usize,
    knots: &[f64],
) -> Vec<Row> {
    let (start, end) = source.domain();
    let count = knots.len() - degree - 1;
    let row = |at: f64| {
        let span = find_span(count - 1, degree, at, knots);
        Row {
            first: span - degree,
            factors: basis_funs_ders(span, at, degree, 0, knots).remove(0),
            wanted: source.eval(start + at * (end - start)),
        }
    };
    let knots = [source_knots, knots].concat();
    let places = places_in_spans(knots, source.degree.max(degree) + 3);
    places.into_iter().map(row).collect()
}

/// Put `count` places between each two knots that follow one another.
fn places_in_spans(mut knots: Vec<f64>, count: usize) -> Vec<f64> {
    knots.sort_by(f64::total_cmp);
    knots.dedup_by(|a, b| (*a - *b).abs() <= CURVE_PARAM_KNOT_TOL);
    let in_span = |ends: &[f64]| {
        let (from, length) = (ends[0], ends[1] - ends[0]);
        (0..count).map(move |place| from + (place as f64 + 0.5) / count as f64 * length)
    };
    knots.windows(2).flat_map(in_span).collect()
}

/// Conditions that each point is in the middle of its neighbours.
fn even_rows(samples: &[Row], count: usize) -> Vec<Row> {
    let weight = (STIFFNESS * samples.len() as f64 / count as f64).sqrt();
    let row = |first| Row {
        first,
        factors: [1.0, -2.0, 1.0].map(|factor| weight * factor).to_vec(),
        wanted: [0.0; 3],
    };
    (0..count.saturating_sub(2)).map(row).collect()
}

/// The points at the start and at the end that the fit does not move.
fn fixed_points(
    source: &NurbsCurve3D,
    (degree, knots): (usize, &[f64]),
    keeps_tangents: bool,
) -> Vec<(usize, Vec3)> {
    let (start, end) = source.domain();
    let last = knots.len() - degree - 2;
    let mut fixed = vec![(0, source.eval(start)), (last, source.eval(end))];
    if keeps_tangents && last >= 3 {
        let length = end - start;
        let step = |from: f64, to: f64| (to - from) * length / degree as f64;
        let first = vec3::scale(source.d1(start), step(0.0, knots[degree + 1]));
        let second = vec3::scale(source.d1(end), step(knots[last], 1.0));
        fixed.push((1, vec3::add(fixed[0].1, first)));
        fixed.push((last - 1, vec3::sub(fixed[1].1, second)));
    }
    fixed
}

fn solved_points(rows: &[Row], fixed: &[(usize, Vec3)], count: usize) -> Result<Vec<Vec3>, String> {
    let mut points = vec![[0.0; 3]; count];
    for (index, at) in fixed {
        points[*index] = *at;
    }
    let is_fixed = |index: &usize| fixed.iter().any(|(own, _)| own == index);
    let free: Vec<usize> = (0..count).filter(|index| !is_fixed(index)).collect();
    if free.is_empty() {
        return Ok(points);
    }
    let unknown = |index: usize| free.iter().position(|own| *own == index);
    let place: Vec<_> = (0..count).map(unknown).collect();
    let (matrix, side) = normal_equations(rows, &points, &place);
    let solved = solve_linear_system_3d(matrix, side)?;
    for (index, at) in free.into_iter().zip(solved) {
        points[index] = at;
    }
    Ok(points)
}

type Equations = (Vec<Vec<f64>>, Vec<Vec3>);

/// The fixed points go to the right side of the equations.
fn normal_equations(rows: &[Row], points: &[Vec3], place: &[Option<usize>]) -> Equations {
    let size = place.iter().flatten().count();
    let (mut matrix, mut side) = (vec![vec![0.0; size]; size], vec![[0.0; 3]; size]);
    let place = |(index, factor): (usize, &f64)| Some((place[index]?, *factor));
    for row in rows {
        let parts = || (row.first..).zip(&row.factors);
        let rest = parts().fold(row.wanted, |rest, (index, factor)| {
            vec3::sub(rest, vec3::scale(points[index], *factor))
        });
        for (i, a) in parts().filter_map(place) {
            side[i] = vec3::add(side[i], vec3::scale(rest, a));
            for (j, b) in parts().filter_map(place) {
                matrix[i][j] += a * b;
            }
        }
    }
    (matrix, side)
}
