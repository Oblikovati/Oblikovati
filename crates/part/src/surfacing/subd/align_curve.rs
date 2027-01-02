// SPDX-License-Identifier: GPL-2.0-only
//! A row of cage vertices on a curve (#4405).
use super::{
    AlignedPart, SubdCage, SubdError,
    chains::{Chain, refused},
    picked_row::shares_along,
};
use crate::{
    surfacing::{
        NurbsCurve3D,
        align_rebuild::{
            closest_param_on_curve_norm, curve_math::sample_curve_params_at_arc_fractions,
        },
    },
    tolerances::SQUARED_LENGTH_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

type Point = [f64; 3];

/// The direction in which a vertex goes to its curve.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveProjection {
    /// To the nearest point.
    Closest,
    /// Along the normal of the cage at the vertex.
    Normal,
    /// Along this direction, which is that of a view.
    Along([f64; 3]),
}

/// How the vertices between the two ends of a row go over the curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveDistribution {
    Parameter,
    ArcLength,
}

/// How a row of vertices goes to a curve.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveAlignment {
    pub part: AlignedPart,
    pub projection: CurveProjection,
    /// The projection to the nearest point has no distribution: each vertex has its own point.
    pub distribution: CurveDistribution,
    /// The used part of the curve, from 0 to 1.
    pub range: [f64; 2],
}

impl SubdCage {
    /// Put a row of vertices on `curve`, which is the used part of the target.
    ///
    /// With a direction, the two ends of the row go to the curve in this direction. The vertices
    /// between them keep their shares of the length of the row.
    ///
    /// Example: `let made = cage.aligned_to_curve(&[0, 1, 2], &curve, alignment)?;`
    pub(crate) fn aligned_to_curve(
        &self,
        vertices: &[usize],
        curve: &NurbsCurve3D,
        alignment: CurveAlignment,
    ) -> Result<SubdCage, SubdError> {
        let row = self.row_of(vertices, "contiguous")?;
        let curve = curve.normalized_domain();
        let params = self.row_params(&row, &curve, alignment)?;
        let places = params.into_iter().map(|param| curve.eval(param));
        let targets: Vec<(usize, Point)> = row.vertices.iter().copied().zip(places).collect();
        require_apart(&targets)?;
        let mut made = self.clone();
        made.put_on(&targets, alignment.part)?;
        made.validate()?;
        Ok(made)
    }

    fn row_params(
        &self,
        row: &Chain,
        curve: &NurbsCurve3D,
        alignment: CurveAlignment,
    ) -> Result<Vec<f64>, SubdError> {
        if alignment.projection != CurveProjection::Closest {
            return self.spread_params(row, curve, alignment);
        }
        let places = row.vertices.iter().map(|vertex| self.vertices[*vertex]);
        Ok(places
            .map(|at| closest_param_on_curve_norm(curve, at))
            .collect())
    }

    /// The parameters between those of the two ends. A closed row goes around the complete curve.
    fn spread_params(
        &self,
        row: &Chain,
        curve: &NurbsCurve3D,
        alignment: CurveAlignment,
    ) -> Result<Vec<f64>, SubdError> {
        let mut places: Vec<Point> = row.vertices.iter().map(|it| self.vertices[*it]).collect();
        if row.is_closed {
            places.push(places[0]);
        }
        let shares = shares_along(&places).into_iter().take(row.vertices.len());
        let ends = self.end_params(row, curve, alignment.projection)?;
        let spread = CurveSpread { curve, ends };
        Ok(match alignment.distribution {
            CurveDistribution::Parameter => spread.by_parameter(shares),
            CurveDistribution::ArcLength => spread.by_length(shares),
        })
    }

    fn end_params(
        &self,
        row: &Chain,
        curve: &NurbsCurve3D,
        projection: CurveProjection,
    ) -> Result<[f64; 2], SubdError> {
        let at = |vertex: usize| {
            let direction = self.direction_at(vertex, projection)?;
            param_along(curve, self.vertices[vertex], direction)
        };
        let first = at(row.vertices[0])?;
        Ok(match row.is_closed {
            true => [first, first + 1.0],
            false => [first, at(row.vertices[row.vertices.len() - 1])?],
        })
    }

    fn direction_at(&self, vertex: usize, projection: CurveProjection) -> Result<Point, SubdError> {
        let direction = match projection {
            CurveProjection::Along(direction) => direction,
            _ => self.area_around(vertex),
        };
        vec3::normalize(direction, SQUARED_LENGTH_TOL).ok_or_else(|| {
            refused(format!(
                "projection {direction:?} at vertex {vertex}, expected a direction"
            ))
        })
    }
}

/// The parameters between two ends of a curve for shares of the way. A parameter above 1 goes on
/// at the start of a closed curve.
struct CurveSpread<'a> {
    curve: &'a NurbsCurve3D,
    ends: [f64; 2],
}

impl CurveSpread<'_> {
    fn by_parameter(&self, shares: impl Iterator<Item = f64>) -> Vec<f64> {
        shares.map(|share| between(self.ends, share)).collect()
    }

    fn by_length(&self, shares: impl Iterator<Item = f64>) -> Vec<f64> {
        let ends = self.ends.map(|param| self.length_to(param));
        let lengths: Vec<f64> = shares.map(|share| between(ends, share)).collect();
        sample_curve_params_at_arc_fractions(self.curve, &lengths)
    }

    /// The part of the length of the curve before a parameter.
    fn length_to(&self, param: f64) -> f64 {
        let turns = if param > 1.0 { 1.0 } else { 0.0 };
        let part = self.curve.arc_length_between(0.0, param - turns, ARC_STEPS);
        turns + part / self.curve.arc_length(ARC_STEPS)
    }
}

fn between([first, last]: [f64; 2], share: f64) -> f64 {
    let at = first + (last - first) * share;
    if at > 1.0 { at - 1.0 } else { at }
}

/// Parts of a curve for the integration of its length.
const ARC_STEPS: usize = 64;

/// The parameter at which the line through `place` in `direction` is nearest to the curve.
fn param_along(curve: &NurbsCurve3D, place: Point, direction: Point) -> Result<f64, SubdError> {
    let flat = |at: Point| vec3::sub(at, vec3::scale(direction, vec3::dot(at, direction)));
    let mut shadow = curve.clone();
    shadow
        .control_points
        .iter_mut()
        .for_each(|at| *at = flat(*at));
    Ok(closest_param_on_curve_norm(&shadow, flat(place)))
}

/// Two vertices at one point of the curve give faces without area.
fn require_apart(targets: &[(usize, Point)]) -> Result<(), SubdError> {
    let is_same = |pair: &&[(usize, Point)]| {
        vec3::dist(pair[0].1, pair[1].1) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    };
    match targets.windows(2).find(is_same) {
        None => Ok(()),
        Some(pair) => Err(refused(format!(
            "the vertices {} and {} have one nearest point on the curve, expected a curve that is \
             beside the complete row",
            pair[0].0, pair[1].0
        ))),
    }
}

#[cfg(test)]
#[path = "align_curve_tests.rs"]
mod tests;
