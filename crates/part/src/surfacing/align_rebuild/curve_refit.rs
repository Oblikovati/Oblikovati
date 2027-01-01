// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild Curve: the same shape with other knots, each type with its own rule for them (#4405).
//!
//! All types make a non-rational curve with the parameters of the source, from 0 to 1. The ends
//! stay, and the tangents at the ends stay when the degree does not change.
use super::{
    curve_math::{closest_point_distance, compress_knots},
    refit_knots::{clamped, even_knots, knots_by_bend, normalized},
    refit_solve::{FitOptions, fit_curve},
};
use crate::{surfacing::curves::NurbsCurve3D, vec3};
use serde::{Deserialize, Serialize};

/// Most spans of a rebuilt curve.
pub(crate) const MOST_SPANS: usize = 64;
/// Ends that are nearer than this make a closed curve.
const CLOSED_CM: f64 = crate::tolerances::PLANARITY_SEW_TOL;

/// How a rebuild finds its knots.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum RebuildType {
    /// More spans where the curve bends more.
    Curvature {
        degree: usize,
        limit: SpanLimit,
    },
    ReduceSpans {},
    DelMultiKnots {},
    /// Equal spans. No value keeps the one of the source.
    UniformKnots {
        degree: Option<usize>,
        cvs: Option<usize>,
    },
    /// The knots of a reference curve.
    MatchKnots {},
}

impl RebuildType {
    /// The other types have exact demands for their knots, thus they accept each distance.
    pub(crate) fn has_tolerance(self) -> bool {
        !matches!(self, Self::UniformKnots { .. } | Self::MatchKnots {})
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpanLimit {
    Absolute(usize),
    /// A factor on the number of spans of the source.
    Relative(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveRefit {
    pub method: RebuildType,
    /// Largest permitted distance from the source in cm.
    pub tolerance: f64,
    /// Also keep the control polygon even.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub smoothing: bool,
}

/// The source with its parameters from 0 to 1.
struct Source<'a> {
    curve: &'a NurbsCurve3D,
    knots: Vec<f64>,
    refit: &'a CurveRefit,
}

/// Rebuild `source`. `reference` has the knots for [`RebuildType::MatchKnots`].
///
/// A curve that is not near enough is also a result, because the caller shows the distance.
///
/// # Example
/// `let rebuilt = refit_curve(&source, None, &refit)?;`
pub(crate) fn refit_curve(
    source: &NurbsCurve3D,
    reference: Option<&NurbsCurve3D>,
    refit: &CurveRefit,
) -> Result<NurbsCurve3D, String> {
    let from = Source {
        curve: source,
        knots: normalized(source),
        refit,
    };
    match refit.method {
        RebuildType::Curvature { degree, limit } => from.by_curvature(degree, limit),
        RebuildType::ReduceSpans {} => from.with_fewer_spans(),
        RebuildType::DelMultiKnots {} => from.with_single_knots(),
        RebuildType::UniformKnots { degree, cvs } => from.with_even_knots(degree, cvs),
        RebuildType::MatchKnots {} => from.with_knots_of(reference),
    }
}

impl Source<'_> {
    fn fitted(&self, degree: usize, inner: &[f64]) -> Result<NurbsCurve3D, String> {
        let options = FitOptions {
            keeps_tangents: degree == self.curve.degree && degree > 1,
            is_smooth: self.refit.smoothing,
        };
        fit_curve(
            (self.curve, &self.knots),
            (degree, clamped(degree, inner)),
            options,
        )
    }

    fn inner_knots(&self) -> &[f64] {
        let end = self.curve.degree + 1;
        &self.knots[end..self.knots.len() - end]
    }

    fn is_near(&self, rebuilt: &NurbsCurve3D) -> bool {
        distance_from(self.curve, rebuilt) <= self.refit.tolerance
    }

    fn by_curvature(&self, degree: usize, limit: SpanLimit) -> Result<NurbsCurve3D, String> {
        let own = compress_knots(&self.knots).0.len() - 1;
        let most = match limit {
            SpanLimit::Absolute(count) => count,
            SpanLimit::Relative(factor) => (factor * own as f64).round() as usize,
        };
        let mut best: Option<(NurbsCurve3D, f64)> = None;
        for spans in 1..=most.clamp(1, MOST_SPANS) {
            let rebuilt = self.fitted(degree, &knots_by_bend(self.curve, spans))?;
            let distance = distance_from(self.curve, &rebuilt);
            if best.as_ref().is_none_or(|(_, least)| distance < *least) {
                best = Some((rebuilt, distance));
            }
            if distance <= self.refit.tolerance {
                break;
            }
        }
        best.map(|(curve, _)| curve)
            .ok_or_else(|| "expected one span or more".into())
    }

    /// The knots with the smallest effect go first. Each candidate is measured, thus the result is
    /// within the tolerance, or it has all knots.
    fn with_fewer_spans(&self) -> Result<NurbsCurve3D, String> {
        let (degree, inner) = (self.curve.degree, self.inner_knots());
        let order = self.knots_by_effect()?;
        let mut best = self.fitted(degree, inner)?;
        let (mut kept, mut failed) = (0, order.len() + 1);
        while failed - kept > 1 {
            let count = usize::midpoint(kept, failed);
            let rebuilt = self.fitted(degree, &without(inner, &order[..count]))?;
            match self.is_near(&rebuilt) {
                true => (kept, best) = (count, rebuilt),
                false => failed = count,
            }
        }
        Ok(best)
    }

    /// The inner knots in the sequence of the distance that the curve moves without each one.
    fn knots_by_effect(&self) -> Result<Vec<usize>, String> {
        let inner = self.inner_knots();
        let mut effects = Vec::with_capacity(inner.len());
        for index in 0..inner.len() {
            let rebuilt = self.fitted(self.curve.degree, &without(inner, &[index]))?;
            effects.push((distance_from(self.curve, &rebuilt), index));
        }
        effects.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        Ok(effects.into_iter().map(|(_, index)| index).collect())
    }

    fn with_even_knots(
        &self,
        degree: Option<usize>,
        cvs: Option<usize>,
    ) -> Result<NurbsCurve3D, String> {
        let degree = degree.unwrap_or(self.curve.degree);
        let count = cvs.unwrap_or(self.curve.control_points.len());
        if count < degree + 1 {
            return Err("Not enough CVs for the degree".into());
        }
        self.fitted(degree, &even_knots(count - degree))
    }

    fn with_single_knots(&self) -> Result<NurbsCurve3D, String> {
        let (values, _) = compress_knots(&self.knots);
        self.fitted(self.curve.degree, &values[1..values.len() - 1])
    }

    fn with_knots_of(&self, reference: Option<&NurbsCurve3D>) -> Result<NurbsCurve3D, String> {
        let reference = reference.ok_or("Match Knots: expected a reference curve")?;
        if is_closed(reference) != is_closed(self.curve) {
            return Err("Match Knots: expected two open curves or two closed curves".into());
        }
        let degree = self.curve.degree;
        let (values, counts) = compress_knots(&normalized(reference));
        let inner = values.iter().zip(counts).skip(1).take(values.len() - 2);
        let knots = inner.flat_map(|(knot, count)| std::iter::repeat_n(*knot, count.min(degree)));
        self.fitted(degree, &knots.collect::<Vec<f64>>())
    }
}

fn without(knots: &[f64], removed: &[usize]) -> Vec<f64> {
    let kept = knots.iter().enumerate();
    let kept = kept.filter(|(index, _)| !removed.contains(index));
    kept.map(|(_, knot)| *knot).collect()
}

fn is_closed(curve: &NurbsCurve3D) -> bool {
    let (start, end) = curve.domain();
    vec3::dist(curve.eval(start), curve.eval(end)) <= CLOSED_CM
}

/// Largest distance in cm between the source and places of the rebuilt curve.
fn distance_from(source: &NurbsCurve3D, rebuilt: &NurbsCurve3D) -> f64 {
    let (start, end) = source.domain();
    let count = 8 * (source.control_points.len() + rebuilt.control_points.len());
    let places = (0..=count).map(|step| step as f64 / count as f64);
    let distances = places.map(|part| {
        closest_point_distance(source, rebuilt.eval(part), start + part * (end - start))
    });
    distances.fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "curve_refit_tests.rs"]
mod tests;
