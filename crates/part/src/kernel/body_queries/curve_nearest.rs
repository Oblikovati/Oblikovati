// SPDX-License-Identifier: GPL-2.0-only
//! The nearest place of an edge to a point (#4405).
//!
//! The search divides the edge in Bezier pieces. The control points of a piece limit its distance,
//! thus a near place between two samples cannot stay hidden.

use super::{
    bezier_pieces::{Piece, curve_pieces},
    differential::edge_curve_and_range,
};
use crate::{
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{dist, dot, normalize, sub},
};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topods::Shape};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkmath::{
    elclib::{in_period, parameter},
    geom_abs::CurveType,
    gp::Point3,
};
use std::f64::consts::TAU;

type Vec3 = [f64; 3];

/// More steps than Newton needs from a place that is already within the length tolerance.
const POLISH_STEPS: usize = 12;

/// The parameter and the place of an edge that are nearest to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CurveFoot {
    pub(crate) parameter: f64,
    pub(crate) place: Vec3,
}

/// The place of `edge` that is nearest to `target`.
///
/// Example: `let foot = nearest_on_edge(&edge, [1.0, 2.0, 0.0])?.place;`
pub(crate) fn nearest_on_edge(edge: &Shape, target: Vec3) -> Result<CurveFoot, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    nearest_on_curve(&curve, target, [start, end])
}

/// The place of the part `range` of the parameters of `curve` that is nearest to `target`.
pub(super) fn nearest_on_curve(
    curve: &BRepAdaptorCurve,
    target: Vec3,
    range: [f64; 2],
) -> Result<CurveFoot, String> {
    let mut search = FootSearch::new(target);
    // The first end wins, because most points are the vertex there.
    for parameter in range {
        let place = value(curve, parameter)?;
        search.take(CurveFoot { parameter, place }, None);
    }
    search.run(curve_pieces(curve, range)?);
    let Some(from) = search.inside else {
        return Ok(search.best);
    };
    let parameter = parameter_of(curve, from, range)?;
    polish(curve, target, parameter, range)
}

struct FootSearch {
    target: Vec3,
    best: CurveFoot,
    distance: f64,
    /// The best place, when it is not an end. Its parameter is that of the pieces.
    inside: Option<CurveFoot>,
}

impl FootSearch {
    fn new(target: Vec3) -> Self {
        let best = CurveFoot {
            parameter: 0.0,
            place: target,
        };
        Self {
            target,
            best,
            distance: f64::INFINITY,
            inside: None,
        }
    }

    fn take(&mut self, foot: CurveFoot, inside: Option<CurveFoot>) {
        let distance = dist(foot.place, self.target);
        if distance < self.distance {
            (self.best, self.distance, self.inside) = (foot, distance, inside);
        }
    }

    fn run(&mut self, mut open: Vec<([f64; 2], Piece)>) {
        while !open.is_empty() {
            let middles: Vec<_> = open.iter().map(|(_, piece)| piece.middle()).collect();
            for (([low, high], _), &place) in open.iter().zip(&middles) {
                let parameter = 0.5 * (low + high);
                let foot = CurveFoot { parameter, place };
                self.take(foot, Some(foot));
            }
            let pieces = open.iter().zip(&middles);
            let wanted = pieces.filter(|((_, piece), middle)| self.can_be_nearer(piece, **middle));
            open = wanted.flat_map(|(ranged, _)| halves(ranged)).collect();
        }
    }

    /// The control points limit how near the piece comes, along the line to its middle.
    fn can_be_nearer(&self, piece: &Piece, middle: Vec3) -> bool {
        let Some(away) = normalize(sub(middle, self.target), SINGULARITY_TOL) else {
            return false;
        };
        let heights = piece.control_points();
        let heights = heights.map(|point| dot(sub(point, self.target), away));
        let low = heights.fold(f64::INFINITY, f64::min);
        low < self.distance - CONFUSION_TOL && piece.reach(middle) > CONFUSION_TOL
    }
}

fn halves(([low, high], piece): &([f64; 2], Piece)) -> [([f64; 2], Piece); 2] {
    let middle = 0.5 * (low + high);
    let [first, second] = piece.split();
    [([*low, middle], first), ([middle, *high], second)]
}

/// A conic as a spline has a different parameter than the conic, but the same places.
fn parameter_of(curve: &BRepAdaptorCurve, foot: CurveFoot, range: [f64; 2]) -> Result<f64, String> {
    let [x, y, z] = foot.place;
    let at = Point3::new(x, y, z);
    let around = |angle: Result<f64, Failure>| {
        let turned = |angle| in_period(angle, range[0], range[0] + TAU);
        angle.map(turned)
    };
    let found = match curve.get_type().map_err(text)? {
        CurveType::Circle => around(curve.circle().and_then(|it| parameter(&it, at))),
        CurveType::Ellipse => around(curve.ellipse().and_then(|it| parameter(&it, at))),
        CurveType::Hyperbola => curve.hyperbola().and_then(|it| parameter(&it, at)),
        CurveType::Parabola => curve.parabola().and_then(|it| parameter(&it, at)),
        _ => Ok(foot.parameter),
    };
    found.map_err(text)
}

/// Newton steps to the place at which the curve is square to the line from `target`.
fn polish(
    curve: &BRepAdaptorCurve,
    target: Vec3,
    from: f64,
    range: [f64; 2],
) -> Result<CurveFoot, String> {
    let mut foot = foot_at(curve, from, range)?;
    for _ in 0..POLISH_STEPS {
        let Some(step) = newton_step(curve, target, &foot)? else {
            break;
        };
        let next = foot_at(curve, foot.parameter - step, range)?;
        if dist(next.place, target) >= dist(foot.place, target) {
            break;
        }
        foot = next;
    }
    Ok(foot)
}

fn foot_at(
    curve: &BRepAdaptorCurve,
    parameter: f64,
    [start, end]: [f64; 2],
) -> Result<CurveFoot, String> {
    let parameter = parameter.clamp(start, end);
    let place = value(curve, parameter)?;
    Ok(CurveFoot { parameter, place })
}

/// `None` where the distance does not have a lowest value near the foot.
fn newton_step(
    curve: &BRepAdaptorCurve,
    target: Vec3,
    foot: &CurveFoot,
) -> Result<Option<f64>, String> {
    let (_, d1, d2) = curve.d2(foot.parameter).map_err(text)?;
    let [d1, d2] = [d1, d2].map(|v| [v.x(), v.y(), v.z()]);
    let offset = sub(foot.place, target);
    let slope = dot(d1, d1) + dot(offset, d2);
    Ok((slope > 0.0).then(|| dot(offset, d1) / slope))
}

fn value(curve: &BRepAdaptorCurve, parameter: f64) -> Result<Vec3, String> {
    let place = curve.value(parameter).map_err(text)?;
    Ok([place.x(), place.y(), place.z()])
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}

#[cfg(test)]
#[path = "curve_nearest_tests.rs"]
mod tests;
