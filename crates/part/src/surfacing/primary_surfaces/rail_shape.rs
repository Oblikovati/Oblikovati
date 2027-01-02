// SPDX-License-Identifier: GPL-2.0-only
//! How the generation curves of a rail surface move, turn, and change their size (#4405).

use super::rail_contacts::CONTACT_CM;
use crate::{
    surfacing::{align_rebuild::detach_curve_at, curves::NurbsCurve3D},
    tolerances::{CURVE_PARAM_KNOT_TOL, SOLVER_RELATIVE_TOL},
    vec3,
};
use serde::{Deserialize, Serialize};

/// How a generation curve changes when the distance between two rails changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RailTransformControl {
    /// All directions get the scale of the distance between the rails.
    #[default]
    Proportional,
    /// Only the direction from rail to rail gets the scale, thus the height stays.
    NonProportional,
    /// The curve keeps its size and turns about the first rail until it meets the second one. The
    /// part behind the second rail stays.
    RotateNoTrim,
    /// As [`Self::RotateNoTrim`], but the surface ends at the second rail.
    RotateAndTrim,
}

impl RailTransformControl {
    /// Whether the curve keeps its size.
    pub(super) fn turns(self) -> bool {
        matches!(self, Self::RotateNoTrim | Self::RotateAndTrim)
    }
}

/// The directions of a generation curve along one rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SweepMode {
    /// The curve turns with the tangent of the rail, and not about it.
    #[default]
    Natural,
    /// The curve turns only about the view direction, thus it stays upright for it.
    View,
    /// The curve does not turn.
    Parallel,
}

/// The place that one rail moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SweepPivot {
    /// The end of the curve that is on the rail.
    #[default]
    Closest,
    /// The place on the rail nearest to the curve, which keeps its distance.
    OffCurve,
    /// A given place on the curve, which goes to a given place on the rail.
    OnCurve,
}

/// The curve that stays in its place when the pivot of the other one goes to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FixedCurve {
    #[default]
    Rail,
    Generation,
}

/// The options of a surface with one rail. The parameters of the pivots go from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SingleRail {
    pub mode: SweepMode,
    pub view: [f64; 3],
    pub pivot: SweepPivot,
    pub fixed: FixedCurve,
    pub curve_pivot: f64,
    pub rail_pivot: f64,
    /// The turn about the rail from its start to its end.
    pub rotation_rad: f64,
    /// The size at the end of the rail for a size of 1 at its start.
    pub scale: f64,
}

impl Default for SingleRail {
    /// The view direction is the one in the documents of the reference product.
    fn default() -> Self {
        Self {
            mode: SweepMode::default(),
            view: [1.0, 0.0, 0.0],
            pivot: SweepPivot::default(),
            fixed: FixedCurve::default(),
            curve_pivot: 0.0,
            rail_pivot: 0.0,
            rotation_rad: 0.0,
            scale: 1.0,
        }
    }
}

/// The used part of each input curve, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveSegments {
    /// The part of each generation curve.
    pub generation: [f64; 2],
    pub first: [f64; 2],
    pub second: [f64; 2],
}

/// The options that a user gives to a rail surface.
///
/// # Example
/// ```ignore
/// let turned = RailShape { transform_control: RailTransformControl::RotateAndTrim, ..Default::default() };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RailShape {
    pub transform_control: RailTransformControl,
    pub single: SingleRail,
    pub segments: Option<CurveSegments>,
    /// The rails must have the form that a surface without weights has.
    pub without_rebuild: bool,
}

/// The curves of a rail surface: the generation curves, the first rail, and the second rail.
pub(super) type RailCurves = (Vec<NurbsCurve3D>, NurbsCurve3D, Option<NurbsCurve3D>);

impl RailShape {
    /// Whether the surface has no option.
    ///
    /// # Example
    /// `assert!(RailShape::default().is_plain());`
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// The used parts of the curves, in their places. The options that these curves cannot have
    /// are refused before a surface is made.
    pub(super) fn prepared(&self, curves: RailCurves) -> Result<RailCurves, String> {
        self.require_use(curves.0.len(), curves.2.is_some())?;
        self.single.require_limits()?;
        let (generations, first, second) = self.used(curves)?;
        if self.transform_control == RailTransformControl::RotateAndTrim {
            require_one_span(&generations[0])?;
        }
        if self.without_rebuild {
            [Some(&first), second.as_ref()]
                .into_iter()
                .flatten()
                .try_for_each(require_plain_rail)?;
        }
        let (generations, first) = match self.single.pivot {
            SweepPivot::OnCurve => self.single.joined(generations, first),
            SweepPivot::Closest | SweepPivot::OffCurve => (generations, first),
        };
        Ok((generations, first, second))
    }

    fn require_use(&self, count: usize, has_second: bool) -> Result<(), String> {
        let (control, single) = (self.transform_control, self.single);
        let needs_one = control.turns() || single.pivot == SweepPivot::OnCurve;
        if has_second && single != SingleRail::default() {
            return Err(format!("{single:?}: expected one rail, got two"));
        }
        if !has_second && control != RailTransformControl::default() {
            return Err(format!("{control:?}: expected two rails, got one"));
        }
        if needs_one && count != 1 {
            let pivot = single.pivot;
            return Err(format!(
                "{control:?} with pivot {pivot:?}: expected one generation curve, got {count}"
            ));
        }
        Ok(())
    }

    fn used(&self, (generations, first, second): RailCurves) -> Result<RailCurves, String> {
        let Some(parts) = self.segments else {
            return Ok((generations, first, second));
        };
        let generations = generations.iter().map(|it| part(it, parts.generation));
        Ok((
            generations.collect::<Result<_, _>>()?,
            part(&first, parts.first)?,
            second.map(|it| part(&it, parts.second)).transpose()?,
        ))
    }
}

impl SingleRail {
    fn require_limits(&self) -> Result<(), String> {
        let is_share = |at: f64| (0.0..=1.0).contains(&at);
        for (name, at) in [("curve", self.curve_pivot), ("rail", self.rail_pivot)] {
            if !is_share(at) {
                return Err(format!(
                    "pivot parameter of the {name} {at}: expected 0 to 1"
                ));
            }
        }
        let is_size = self.scale.is_finite() && self.scale > 0.0;
        match is_size && self.rotation_rad.is_finite() {
            true => Ok(()),
            false => Err(format!(
                "scale {} and rotation {} rad: expected a scale larger than zero and a number",
                self.scale, self.rotation_rad
            )),
        }
    }

    /// The one generation curve and the rail after the curve that is not fixed moved to the other.
    fn joined(
        &self,
        generations: Vec<NurbsCurve3D>,
        rail: NurbsCurve3D,
    ) -> (Vec<NurbsCurve3D>, NurbsCurve3D) {
        let at = |curve: &NurbsCurve3D, share: f64| {
            let (start, end) = curve.domain();
            curve.eval(start + (end - start) * share)
        };
        let step = vec3::sub(
            at(&rail, self.rail_pivot),
            at(&generations[0], self.curve_pivot),
        );
        match self.fixed {
            FixedCurve::Rail => (generations.iter().map(|it| moved(it, step)).collect(), rail),
            FixedCurve::Generation => (generations, moved(&rail, vec3::scale(step, -1.0))),
        }
    }
}

fn moved(curve: &NurbsCurve3D, step: [f64; 3]) -> NurbsCurve3D {
    let mut curve = curve.clone();
    for pole in &mut curve.control_points {
        *pole = vec3::add(*pole, step);
    }
    curve
}

/// The part of `curve` between two shares of its domain. Its shape is exact.
///
/// Example: `let first_half = part(&curve, [0.0, 0.5])?;`
pub(crate) fn part(curve: &NurbsCurve3D, [start, end]: [f64; 2]) -> Result<NurbsCurve3D, String> {
    let is_range = start >= 0.0 && end <= 1.0 && start + CURVE_PARAM_KNOT_TOL < end;
    if !is_range {
        return Err(format!(
            "used part {start} to {end} of a curve: expected a start before the end, from 0 to 1"
        ));
    }
    let mut kept = curve.normalized_domain();
    if end < 1.0 - CURVE_PARAM_KNOT_TOL {
        kept = detach_curve_at(&kept, end)?.0;
    }
    if start > CURVE_PARAM_KNOT_TOL {
        // The first part has a domain of its own.
        kept = detach_curve_at(&kept.normalized_domain(), start / end)?.1;
    }
    Ok(kept.normalized_domain())
}

fn require_plain_rail(rail: &NurbsCurve3D) -> Result<(), String> {
    let weights = rail.weights.as_deref().unwrap_or_default();
    let first = weights.first().copied().unwrap_or(1.0);
    let is_plain = |weight: &f64| (weight / first - 1.0).abs() <= SOLVER_RELATIVE_TOL;
    match weights.iter().all(is_plain) {
        true => Ok(()),
        false => Err(format!(
            "a rational rail curve needs Rebuild: the rail has the weights {weights:?}"
        )),
    }
}

/// A trimmed curve has other knots at each place of the rails, and a surface has the same knots
/// everywhere. Only a curve without inner knots does not change them.
fn require_one_span(curve: &NurbsCurve3D) -> Result<(), String> {
    let spans = curve.control_points.len() - curve.degree;
    match spans {
        1 => Ok(()),
        _ => Err(format!(
            "Rotate and trim with a generation curve of {spans} spans: expected 1 span; \
             Rotate no trim accepts this curve"
        )),
    }
}

/// Places on the curve where the search for its distance starts.
const STARTS: u32 = 64;
/// Halvings of a part of a curve: 2^-50 of it is the accuracy of its parameter.
const HALVINGS: usize = 50;

/// The curve, which starts at the origin, after the turn that puts its last place with `distance`
/// on the X axis. With `is_trimmed` it ends there.
pub(super) fn turned_to_distance(
    curve: &NurbsCurve3D,
    distance: f64,
    is_trimmed: bool,
) -> Result<NurbsCurve3D, String> {
    let at = last_at_distance(curve, distance)?;
    let place = curve.eval(at);
    let direction = vec3::scale(place, 1.0 / vec3::norm(place));
    let mut turned = match is_trimmed && at < 1.0 {
        true => detach_curve_at(curve, at)?.0,
        false => curve.clone(),
    };
    for pole in &mut turned.control_points {
        *pole = super::rail_frames::turned_with(*pole, direction, [1.0, 0.0, 0.0]);
    }
    Ok(turned)
}

/// The last parameter at `distance` from the origin. A curve that touches both rails can be shorter
/// by the limit for a contact.
fn last_at_distance(curve: &NurbsCurve3D, distance: f64) -> Result<f64, String> {
    let over = |at: f64| vec3::norm(curve.eval(at)) - distance;
    let end = over(1.0);
    if (-CONTACT_CM..=0.0).contains(&end) {
        return Ok(1.0);
    }
    let is_changed = |at: f64| (over(at) > 0.0) != (end > 0.0);
    let mut steps = (0..STARTS)
        .rev()
        .map(|step| f64::from(step) / f64::from(STARTS));
    match steps.find(|at| is_changed(*at)) {
        Some(at) => Ok(change_after(at, &is_changed)),
        None => Err(format!(
            "a generation curve that only turns cannot reach the second rail: the distance is \
             {distance:.4} cm and the end of the curve is {:.4} cm away",
            end + distance
        )),
    }
}

/// The place in the step after `low` where `is_changed` stops to be true.
fn change_after(mut low: f64, is_changed: &dyn Fn(f64) -> bool) -> f64 {
    let mut high = low + 1.0 / f64::from(STARTS);
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        match is_changed(middle) {
            true => low = middle,
            false => high = middle,
        }
    }
    0.5 * (low + high)
}

#[cfg(test)]
#[path = "rail_shape_tests.rs"]
mod tests;
