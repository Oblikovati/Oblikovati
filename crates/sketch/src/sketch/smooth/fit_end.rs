// SPDX-License-Identifier: GPL-2.0-only
//! The tangent and the curvature at an end of an interpolation spline (#4430).
//!
//! Each fit point moves the complete curve. A Smooth relation that read the parabola through the
//! last three fit points was satisfied while a longer spline had a different curvature. This module
//! makes the same curve as the kernel: averaged knots, and one pole for each fit point.

use super::{
    super::residual::point, SmoothSplineSpacing, control_end::polygon_shape, orient_kinematics,
};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::ResidualError,
};

const LARGEST_DEGREE: usize = 3;

/// One end of an open spline through `points` fit points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::sketch) struct FitEnd {
    pub(super) at_end: bool,
    pub(super) points: usize,
    pub(super) spacing: SmoothSplineSpacing,
}

/// One interpolation condition: the poles from `first` on, with these shares, make `place`.
struct FitRow {
    first: usize,
    shares: Vec<DualNumber>,
    place: DualVector<2>,
}

impl FitEnd {
    pub(super) fn width(self) -> usize {
        2 * self.points
    }

    /// The direction and the signed curvature at the end, from the places of all fit points.
    pub(super) fn kinematics(
        self,
        vars: &[DualNumber],
        arriving: bool,
    ) -> Result<(DualVector<2>, DualNumber), ResidualError> {
        let places = self.places_from_end(vars)?;
        let degree = (places.len() - 1).min(LARGEST_DEGREE);
        let stations = stations(&places, self.spacing)?;
        let knots = averaged_knots(&stations, degree)?;
        let rows = fit_rows(places, &stations, &knots, degree)?;
        let poles = first_poles(rows)?;
        let legs = [poles[1].minus(&poles[0])?, poles[2].minus(&poles[1])?];
        let share = knots[degree + 1]
            .quotient(&knots[degree + 2])?
            .scaled((degree as f64 - 1.0) / degree as f64)?;
        let (tangent, curvature) = polygon_shape(&legs, &legs[0], &share)?;
        // The places start at the join, thus this curve always leaves it.
        orient_kinematics(tangent, curvature, !arriving)
    }

    /// The fit points in the order that starts at this end; the reversed curve is the same curve.
    fn places_from_end(self, vars: &[DualNumber]) -> Result<Vec<DualVector<2>>, ResidualError> {
        let places = (0..self.points).map(|index| point(vars, 2 * index));
        let mut places = places.collect::<Result<Vec<_>, _>>()?;
        if self.at_end {
            places.reverse();
        }
        Ok(places)
    }
}

/// The parameters of the fit points. The curvature is the same for each length of the domain, thus
/// the sum of the steps is not made 1.
fn stations(
    places: &[DualVector<2>],
    spacing: SmoothSplineSpacing,
) -> Result<Vec<DualNumber>, ResidualError> {
    let mut stations = vec![DualNumber::constant(0.0)?];
    for pair in places.windows(2) {
        let chord = || pair[1].minus(&pair[0])?.length();
        let step = match spacing {
            SmoothSplineSpacing::Uniform => DualNumber::constant(1.0)?,
            SmoothSplineSpacing::Chord => chord()?,
            SmoothSplineSpacing::Centripetal => chord()?.sqrt()?,
        };
        stations.push(stations[stations.len() - 1].plus(&step)?);
    }
    Ok(stations)
}

/// The clamped knots; each inner knot is the mean of `degree` stations.
fn averaged_knots(
    stations: &[DualNumber],
    degree: usize,
) -> Result<Vec<DualNumber>, ResidualError> {
    let last = stations.len() - 1;
    let mut knots = vec![stations[0].clone(); degree + 1];
    for inner in stations[1..last].windows(degree) {
        let mut sum = inner[0].clone();
        for station in &inner[1..] {
            sum = sum.plus(station)?;
        }
        knots.push(sum.scaled(1.0 / degree as f64)?);
    }
    knots.extend(vec![stations[last].clone(); degree + 1]);
    Ok(knots)
}

fn fit_rows(
    places: Vec<DualVector<2>>,
    stations: &[DualNumber],
    knots: &[DualNumber],
    degree: usize,
) -> Result<Vec<FitRow>, ResidualError> {
    let rows = places.into_iter().zip(stations).map(|(place, at)| {
        let span = knot_span(knots, at.value(), degree);
        Ok(FitRow {
            first: span - degree,
            shares: basis(knots, span, at, degree)?,
            place,
        })
    });
    rows.collect()
}

/// The index of the last knot at or before `at` that starts an interval with a length.
fn knot_span(knots: &[DualNumber], at: f64, degree: usize) -> usize {
    let last = knots.len() - degree - 2;
    let inner = degree + 1..=last;
    degree + inner.filter(|&index| knots[index].value() <= at).count()
}

/// The `degree + 1` basis functions of the interval `span` at the parameter `at` (Cox-de Boor).
fn basis(
    knots: &[DualNumber],
    span: usize,
    at: &DualNumber,
    degree: usize,
) -> Result<Vec<DualNumber>, ResidualError> {
    let mut values = vec![DualNumber::constant(1.0)?];
    for order in 1..=degree {
        values = raise_order(&values, &knots[span + 1 - order..], at)?;
    }
    Ok(values)
}

/// The basis functions of the next order. `knots` starts at the first knot that they use.
fn raise_order(
    values: &[DualNumber],
    knots: &[DualNumber],
    at: &DualNumber,
) -> Result<Vec<DualNumber>, ResidualError> {
    let order = values.len();
    let mut carried = DualNumber::constant(0.0)?;
    let mut next = Vec::with_capacity(order + 1);
    for (index, value) in values.iter().enumerate() {
        let [low, high] = [&knots[index], &knots[index + order]];
        let part = value.quotient(&high.minus(low)?)?;
        next.push(carried.plus(&high.minus(at)?.product(&part)?)?);
        carried = at.minus(low)?.product(&part)?;
    }
    next.push(carried);
    Ok(next)
}

/// The first three poles. The matrix is totally positive, thus the elimination needs no pivot
/// search, and from the last row up it makes no new entries.
fn first_poles(mut rows: Vec<FitRow>) -> Result<Vec<DualVector<2>>, ResidualError> {
    for pivot in (1..rows.len()).rev() {
        let (above, rest) = rows.split_at_mut(pivot);
        let reaching = above.iter_mut().rev();
        for row in reaching.take_while(|row| row.first + row.shares.len() > pivot) {
            row.take_away(&rest[0], pivot)?;
        }
    }
    let mut poles: Vec<DualVector<2>> = Vec::with_capacity(3);
    for (index, row) in rows.iter().take(3).enumerate() {
        poles.push(row.pole(index, &poles)?);
    }
    Ok(poles)
}

impl FitRow {
    /// Remove the pole `pivot` from this row with the row `source`, whose last pole it is.
    fn take_away(&mut self, source: &Self, pivot: usize) -> Result<(), ResidualError> {
        let factor =
            self.shares[pivot - self.first].quotient(&source.shares[pivot - source.first])?;
        for column in source.first..pivot {
            let change = factor.product(&source.shares[column - source.first])?;
            let share = &mut self.shares[column - self.first];
            *share = share.minus(&change)?;
        }
        self.shares.truncate(pivot - self.first);
        self.place = self.place.minus(&source.place.product(&factor)?)?;
        Ok(())
    }

    /// The pole `index` from the poles before it.
    fn pole(&self, index: usize, before: &[DualVector<2>]) -> Result<DualVector<2>, ResidualError> {
        let mut rest = self.place.clone();
        for column in self.first..index {
            rest = rest.minus(&before[column].product(&self.shares[column - self.first])?)?;
        }
        let one = DualNumber::constant(1.0)?;
        Ok(rest.product(&one.quotient(&self.shares[index - self.first])?)?)
    }
}

#[cfg(test)]
#[path = "fit_end_tests.rs"]
mod tests;
