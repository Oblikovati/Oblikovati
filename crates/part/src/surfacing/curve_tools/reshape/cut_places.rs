// SPDX-License-Identifier: GPL-2.0-only
//! Where Curve Section and the break tools cut a curve (#4405).
use crate::{
    surfacing::{
        align_rebuild::sample_curve_params_at_arc_fractions,
        curve_tools::{division::SAME_PLACE_CM, inflections, places_between, settled_places},
        curves::NurbsCurve3D,
    },
    vec3,
};
use serde::{Deserialize, Serialize};

/// Parts of each span in the search for the crossings with a plane.
const PARTS: usize = 24;
const LENGTH_PARTS: usize = 128;
/// Halvings of a part, which then is at the limit of the numbers.
const HALVINGS: usize = 52;

/// The rule for the cuts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CutPlaces {
    /// Where the curve crosses the other curves, and also itself.
    Crossings { with_itself: bool },
    /// Where the curve goes through the plane of the feature.
    Plane {},
    /// Where the curvature changes its side.
    Inflections {},
    /// Fractions of the parameter range.
    Fractions { fractions: Vec<f64> },
    /// This number of cuts, which make equal parts of the parameter range.
    Even { count: usize },
    /// Each `distance` in cm along the curve from its start, `repeat` times.
    Distance { distance: f64, repeat: usize },
}

/// What cuts the curve: the other curves, and a plane as its origin and normal.
pub(crate) struct Cutters<'a> {
    pub(crate) curves: &'a [NurbsCurve3D],
    pub(crate) plane: Option<([f64; 3], [f64; 3])>,
}

impl CutPlaces {
    /// The parameters of the cuts in rising order. No cut is an error, because the result would be
    /// the source without a change.
    pub(super) fn find(
        &self,
        curve: &NurbsCurve3D,
        cutters: &Cutters<'_>,
    ) -> Result<Vec<f64>, String> {
        let found = self.found(curve, cutters)?;
        let places = settled_places(curve, found);
        if places.is_empty() {
            return Err(self.no_places().into());
        }
        Ok(places)
    }

    fn found(&self, curve: &NurbsCurve3D, cutters: &Cutters<'_>) -> Result<Vec<f64>, String> {
        Ok(match self {
            Self::Crossings { with_itself } => places_between(curve, cutters.curves, *with_itself),
            Self::Plane {} => {
                let plane = cutters.plane;
                plane_places(
                    curve,
                    plane.ok_or("section: expected a plane or cutting curves")?,
                )
            }
            Self::Inflections {} => inflections(curve),
            _ => self.given(curve)?,
        })
    }

    fn no_places(&self) -> &'static str {
        match self {
            Self::Crossings { .. } => "no intersections: expected a place where the curves cross",
            Self::Plane {} => "no intersections: expected a curve through the plane",
            Self::Inflections {} => "no inflections found: expected one or more",
            _ => "no cuts: expected one parameter or more",
        }
    }

    fn given(&self, curve: &NurbsCurve3D) -> Result<Vec<f64>, String> {
        let fractions = match self {
            Self::Fractions { fractions } => fractions.clone(),
            Self::Even { count } => {
                let part = |cut: usize| cut as f64 / (count + 1) as f64;
                (1..=*count).map(part).collect()
            }
            Self::Distance { distance, repeat } => return at_distances(curve, *distance, *repeat),
            _ => Vec::new(),
        };
        let (start, end) = curve.domain();
        let inside = |fraction: f64| match fraction > 0.0 && fraction < 1.0 {
            true => Ok(start + fraction * (end - start)),
            false => Err(format!(
                "parameter {fraction}: expected a value between 0 and 1"
            )),
        };
        fractions.into_iter().map(inside).collect()
    }
}

fn at_distances(curve: &NurbsCurve3D, distance: f64, repeat: usize) -> Result<Vec<f64>, String> {
    let length = curve.arc_length(LENGTH_PARTS);
    let last = distance * repeat as f64;
    if !(distance > 0.0 && last > 0.0 && last < length) {
        return Err(format!(
            "Distance must be between 0 and the curve length: got {repeat} times {distance} cm, \
             expected less than {length} cm"
        ));
    }
    let fractions: Vec<f64> = (1..=repeat)
        .map(|cut| distance * cut as f64 / length)
        .collect();
    Ok(sample_curve_params_at_arc_fractions(curve, &fractions))
}

/// A curve that stays in the plane for some length has no cut there.
fn plane_places(curve: &NurbsCurve3D, (origin, normal): ([f64; 3], [f64; 3])) -> Vec<f64> {
    let height = |at: f64| vec3::dot(vec3::sub(curve.eval(at), origin), normal);
    let mut steps: Vec<f64> = Vec::new();
    for ends in curve.knots.windows(2).filter(|ends| ends[1] > ends[0]) {
        let part = |index| ends[0] + (ends[1] - ends[0]) * index as f64 / PARTS as f64;
        steps.extend((0..PARTS).map(part));
    }
    steps.push(curve.domain().1);
    let crossed = steps
        .windows(2)
        .filter_map(|ends| crossing_in(&height, [ends[0], ends[1]]));
    let touched = steps
        .windows(3)
        .filter_map(|ends| touch_in(&height, [ends[0], ends[1], ends[2]]));
    crossed.chain(touched).collect()
}

fn crossing_in(height: &impl Fn(f64) -> f64, [mut low, mut high]: [f64; 2]) -> Option<f64> {
    let side = height(low);
    if side * height(high) >= 0.0 {
        return None;
    }
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        if height(middle) * side > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(0.5 * (low + high))
}

/// The place between the first and the last step where the curve only touches the plane, or goes
/// through it exactly at the middle step.
fn touch_in(height: &impl Fn(f64) -> f64, [low, middle, high]: [f64; 3]) -> Option<f64> {
    let gap = |at: f64| height(at).abs();
    let is_away = gap(low) > SAME_PLACE_CM && gap(high) > SAME_PLACE_CM;
    if !is_away || gap(middle) > gap(low) || gap(middle) > gap(high) {
        return None;
    }
    let (mut from, mut to) = (low, high);
    for _ in 0..HALVINGS {
        let third = (to - from) / 3.0;
        if gap(from + third) < gap(to - third) {
            to -= third;
        } else {
            from += third;
        }
    }
    let at = 0.5 * (from + to);
    (gap(at) <= SAME_PLACE_CM).then_some(at)
}

#[cfg(test)]
#[path = "cut_places_tests.rs"]
mod tests;
