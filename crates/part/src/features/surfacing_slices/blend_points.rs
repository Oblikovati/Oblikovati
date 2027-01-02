// SPDX-License-Identifier: GPL-2.0-only
//! The points of a curve that goes through its points, and the changes of this list (#4405). Each
//! change gives the arguments for `features.edit`.

use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, CurveSnapRecipe, SurfacingFeatureDefinition, SurfacingOperation,
        },
    },
    surfacing::{
        ContinuityOrder, KnotSpacing, NurbsCurve3D, curves_options::edit_point_parameters,
    },
    tolerances::CONFUSION_TOL,
    vec3::{dist, dot, norm, scale, sub},
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};
use std::collections::BTreeSet;

mod attachment;
mod handles;
mod hidden;
mod master;
mod pick_items;
mod shown_curves;
mod unlock;
pub use shown_curves::BlendCurves;
/// The number of parts of one span in which the search for the nearest place starts.
const PARTS: usize = 32;
/// Each step makes the search interval 0.618 times as long, thus 60 steps use all bits of a number.
const STEPS: usize = 60;
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A curve must keep two points.
const FEWEST: usize = 2;

/// The points of one curve, with the parameter that the curve has at each of them.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendPoints {
    points: Vec<[f64; 3]>,
    parameters: Vec<f64>,
    curve: NurbsCurve3D,
    /// The definition has the parameters. Without them, the spacing gives them.
    is_explicit: bool,
    is_weighted: bool,
    /// The start and the end that another curve holds.
    is_attached: [bool; 2],
    /// The curve is a natural spline with a knot at each point. Only such a curve keeps its shape
    /// with one more point.
    is_natural: bool,
}

/// A place on a curve and its distance to the line of a view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePlace {
    pub at: [f64; 3],
    pub distance: f64,
    parameter: f64,
}

impl PartDocument {
    /// The points of the curve `feature`. `None` when the feature is not a curve through points.
    ///
    /// # Example
    /// `part.blend_points(7)?.map(|curve| curve.points().len())`
    pub fn blend_points(&self, feature: u64) -> Result<Option<BlendPoints>, DomainError> {
        let id = FeatureId(feature);
        let found = self.features().get(id).map(|it| it.definition());
        let Ok(PartFeatureDefinition::Surfacing(surface)) = found else {
            return Ok(None);
        };
        if !surface.goes_through_points() {
            return Ok(None);
        }
        let live = surface.resolve_with_snapshot(&self.to_eval_snapshot(), Some(id));
        let read = live.and_then(|live| BlendPoints::read(surface, live));
        read.map(Some).map_err(|cause| refused(&cause))
    }

    /// The curves through points among the features `shown`.
    ///
    /// # Example
    /// `let curves = part.blend_curves(&[7, 9].into())?;`
    pub fn blend_curves(&self, shown: &BTreeSet<u64>) -> Result<BlendCurves, DomainError> {
        let mut curves = Vec::new();
        for feature in shown {
            let points = self.blend_points(*feature)?;
            curves.extend(points.map(|points| (*feature, points)));
        }
        Ok(BlendCurves(curves))
    }
}

impl SurfacingFeatureDefinition {
    /// Whether the user gave the points of the curve, and not its CVs.
    pub(super) fn goes_through_points(&self) -> bool {
        matches!(
            self.curve_edit_recipe(),
            Some(CurveEditRecipe::Snapped {
                is_edit_point: true,
                ..
            })
        )
    }
}

fn refused(cause: &str) -> DomainError {
    crate::features::wire_helpers::wire_err("blend points", cause)
}

impl BlendPoints {
    fn read(
        surface: &SurfacingFeatureDefinition,
        live: SurfacingOperation,
    ) -> Result<Self, String> {
        let own = surface.curve_edit_recipe().and_then(own_points);
        let (Some(own), SurfacingOperation::Curve3D { curve, .. }) = (own, live) else {
            return Err(format!("expected a curve through points, got {surface:?}"));
        };
        let points = live_points(own.points, &curve, own.ends);
        let [is_explicit, is_weighted] = own.has_knots_and_weights;
        Ok(Self {
            parameters: parameters_of(&curve, (&points, own.spacing), is_explicit)?,
            is_natural: is_natural(&curve, points.len(), own.ends),
            points,
            is_explicit,
            is_weighted,
            is_attached: own.ends.map(|snap| snap.is_some()),
            curve,
        })
    }

    /// The points in the order of the curve (cm).
    ///
    /// # Example
    /// `let first = curve.points()[0];`
    pub fn points(&self) -> &[[f64; 3]] {
        &self.points
    }

    /// The place on the curve that is nearest to the line from `origin` along `direction`.
    ///
    /// # Example
    /// `let place = curve.nearest_to_line([5.0, 0.0, 9.0], [0.0, 0.0, -1.0]);`
    pub fn nearest_to_line(&self, origin: [f64; 3], direction: [f64; 3]) -> CurvePlace {
        let distance = |at: f64| distance_to_line(self.curve.eval(at), origin, direction);
        let parameter = nearest_parameter(&self.stations(), &distance);
        CurvePlace {
            at: self.curve.eval(parameter),
            distance: distance(parameter),
            parameter,
        }
    }

    /// The parameters where the search for the nearest place starts.
    fn stations(&self) -> Vec<f64> {
        stations_between(&self.parameters)
    }

    /// The arguments with one more point at `place`. The shape stays the same.
    ///
    /// # Example
    /// `let args = curve.with_point_on_curve(&place)?;`
    pub fn with_point_on_curve(&self, place: &CurvePlace) -> Result<Value, String> {
        self.require_no_weights()?;
        self.require_natural()?;
        let is_same = |it: &[f64; 3]| dist(*it, place.at) <= CONFUSION_TOL;
        if self.points.iter().any(is_same) {
            let at = place.at;
            return Err(format!("the curve has a blend point at {at:?} cm already"));
        }
        let index = self.parameters.partition_point(|at| *at < place.parameter);
        let (mut points, mut parameters) = (self.points.clone(), self.parameters.clone());
        points.insert(index, place.at);
        parameters.insert(index, place.parameter);
        Ok(self.arguments(&points, Some(parameters)))
    }

    /// The arguments with one more point at `at`, after the end point `end` of the curve.
    ///
    /// # Example
    /// `let args = curve.with_point_after(3, [14.0, 0.0, 0.0])?;`
    pub fn with_point_after(&self, end: usize, at: [f64; 3]) -> Result<Value, String> {
        self.require_no_weights()?;
        self.require_end(end)?;
        let step = self.parameter_step(dist(self.points[end], at))?;
        let last = self.points.len() - 1;
        let (index, parameter) = match end {
            0 => (0, self.parameters[0] - step),
            _ => (last + 1, self.parameters[last] + step),
        };
        let (mut points, mut parameters) = (self.points.clone(), self.parameters.clone());
        points.insert(index, at);
        parameters.insert(index, parameter);
        self.changed(&points, parameters)
    }

    /// A free end of the curve.
    fn require_end(&self, index: usize) -> Result<(), String> {
        let last = self.points.len() - 1;
        if ![0, last].contains(&index) {
            return Err(format!(
                "expected the blend point 0 or {last} at an end, got {index}"
            ));
        }
        self.require_free_end(index == 0)
    }

    /// The range of the parameter for a new span of this length, as in the spans of today.
    fn parameter_step(&self, length: f64) -> Result<f64, String> {
        if length <= CONFUSION_TOL {
            return Err("expected a place away from the end of the curve".into());
        }
        let chords: f64 = self.points.windows(2).map(|it| dist(it[0], it[1])).sum();
        let (low, high) = self.curve.domain();
        Ok((high - low) * length / chords)
    }

    /// The arguments without the points `removed`.
    ///
    /// # Example
    /// `let args = curve.without(&[1])?;`
    pub fn without(&self, removed: &[usize]) -> Result<Value, String> {
        self.require_no_weights()?;
        let last = self.points.len() - 1;
        let kept = (0..=last).filter(|index| !removed.contains(index));
        let kept: Vec<usize> = kept.collect();
        let count = kept.len();
        if count < FEWEST {
            return Err(format!(
                "a blend curve must keep {FEWEST} blend points, got {count}"
            ));
        }
        for end in [0, last].into_iter().filter(|end| removed.contains(end)) {
            self.require_free_end(end == 0)?;
        }
        let points: Vec<_> = kept.iter().map(|index| self.points[*index]).collect();
        let parameters = kept.iter().map(|index| self.parameters[*index]);
        self.changed(&points, parameters.collect())
    }

    fn require_natural(&self) -> Result<(), String> {
        let degree = self.curve.degree;
        match self.is_natural {
            true => Ok(()),
            false => Err(format!(
                "a new point keeps the shape only of a curve of degree 1 or 3 with free directions \
                 at its ends and no own knots; this curve has the degree {degree}"
            )),
        }
    }

    fn require_no_weights(&self) -> Result<(), String> {
        match self.is_weighted {
            true => Err("expected a curve without weights: each weight belongs to a vertex".into()),
            false => Ok(()),
        }
    }

    fn require_free_end(&self, is_start: bool) -> Result<(), String> {
        let name = if is_start { "start" } else { "end" };
        match self.is_attached[usize::from(!is_start)] {
            true => Err(format!(
                "the {name} of the curve is attached; detach it first"
            )),
            false => Ok(()),
        }
    }

    /// Without own parameters, the spacing of the curve also gives them after the change.
    fn changed(&self, points: &[[f64; 3]], parameters: Vec<f64>) -> Result<Value, String> {
        if self.is_explicit && !self.is_natural {
            return Err("expected a curve without own knots, or with a knot at each point".into());
        }
        Ok(self.arguments(points, self.is_explicit.then_some(parameters)))
    }

    fn arguments(&self, points: &[[f64; 3]], parameters: Option<Vec<f64>>) -> Value {
        let knots = parameters.map(|own| self.knots(&own));
        json!({ "points": points, "knots": knots })
    }

    /// The knots with one at each point, in the domain that the curve has now.
    fn knots(&self, parameters: &[f64]) -> Vec<f64> {
        let [first, last] = [parameters[0], parameters[parameters.len() - 1]];
        let (low, high) = self.curve.domain();
        let is_same = first == low && last == high;
        let own = |at: f64| match is_same {
            true => at,
            false => low + (at - first) / (last - first) * (high - low),
        };
        let inner = &parameters[1..parameters.len() - 1];
        let ends = self.curve.degree + 1;
        let mut knots = vec![low; ends];
        knots.extend(inner.iter().map(|at| own(*at)));
        knots.extend(std::iter::repeat_n(high, ends));
        knots
    }
}

/// What the definition of the curve gives.
struct OwnPoints<'a> {
    points: &'a [[f64; 3]],
    spacing: KnotSpacing,
    has_knots_and_weights: [bool; 2],
    ends: [Option<CurveSnapRecipe>; 2],
}

fn own_points(recipe: &CurveEditRecipe) -> Option<OwnPoints<'_>> {
    let CurveEditRecipe::Snapped {
        base_points,
        weights,
        knots,
        spacing,
        start_snap,
        end_snap,
        ..
    } = recipe
    else {
        return None;
    };
    Some(OwnPoints {
        points: base_points,
        spacing: *spacing,
        has_knots_and_weights: [knots.is_some(), weights.is_some()],
        ends: [*start_snap, *end_snap],
    })
}

/// The points of the definition, with the attached ends where the other curve holds them now. A
/// free point keeps its exact numbers, thus many changes do not move it.
fn live_points(
    own: &[[f64; 3]],
    curve: &NurbsCurve3D,
    ends: [Option<CurveSnapRecipe>; 2],
) -> Vec<[f64; 3]> {
    let mut points = own.to_vec();
    let (first, last) = curve.domain();
    let places = [(0, first), (points.len() - 1, last)];
    for ((index, at), snap) in places.into_iter().zip(ends) {
        if snap.is_some() {
            points[index] = curve.eval(at);
        }
    }
    points
}

fn has_knot_at_each(curve: &NurbsCurve3D, points: usize) -> bool {
    curve.control_points.len() + 1 == points + curve.degree
}

fn parameters_of(
    curve: &NurbsCurve3D,
    (points, spacing): (&[[f64; 3]], KnotSpacing),
    is_explicit: bool,
) -> Result<Vec<f64>, String> {
    if is_explicit && has_knot_at_each(curve, points.len()) {
        let ends = curve.degree..=curve.control_points.len();
        return Ok(curve.knots[ends].to_vec());
    }
    edit_point_parameters(points, spacing)
}

/// No attachment gives a direction, and the solver of this degree has no other condition.
fn is_natural(curve: &NurbsCurve3D, points: usize, ends: [Option<CurveSnapRecipe>; 2]) -> bool {
    let is_position = |snap: CurveSnapRecipe| snap.continuity == ContinuityOrder::G0Position;
    has_knot_at_each(curve, points)
        && matches!(curve.degree, 1 | 3)
        && ends.into_iter().flatten().all(is_position)
}

fn distance_to_line(point: [f64; 3], origin: [f64; 3], direction: [f64; 3]) -> f64 {
    let from = sub(point, origin);
    norm(sub(
        from,
        scale(direction, dot(from, direction) / dot(direction, direction)),
    ))
}

/// Places in each span between two of the parameters `breaks`.
fn stations_between(breaks: &[f64]) -> Vec<f64> {
    let inner = breaks.windows(2).flat_map(|span| {
        let step = (span[1] - span[0]) / PARTS as f64;
        (0..PARTS).map(move |part| span[0] + step * part as f64)
    });
    inner.chain(breaks.last().copied()).collect()
}

/// The best station, or a better place between its two neighbours.
fn nearest_parameter(stations: &[f64], distance: &impl Fn(f64) -> f64) -> f64 {
    let distances: Vec<f64> = stations.iter().map(|at| distance(*at)).collect();
    let order = |a: &usize, b: &usize| distances[*a].total_cmp(&distances[*b]);
    let nearest = (0..stations.len()).min_by(order).unwrap_or_default();
    let low = stations[nearest.saturating_sub(1)];
    let high = stations[(nearest + 1).min(stations.len() - 1)];
    let refined = least(distance, [low, high]);
    match distance(refined) < distances[nearest] {
        true => refined,
        false => stations[nearest],
    }
}

/// The place of the least value between two places, by a golden section search.
fn least(value: &impl Fn(f64) -> f64, [mut low, mut high]: [f64; 2]) -> f64 {
    for _ in 0..STEPS {
        let part = (high - low) * GOLDEN;
        let [left, right] = [high - part, low + part];
        match value(left) < value(right) {
            true => high = right,
            false => low = left,
        }
    }
    (low + high) / 2.0
}

#[cfg(test)]
#[path = "blend_points_tests.rs"]
mod tests;
