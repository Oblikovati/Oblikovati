// SPDX-License-Identifier: GPL-2.0-only
//! Blend Curve Edit: the attached ends of a blend curve, with the place on the other curve and the
//! length of the tangent, and the arguments that a drag of one of them gives (#4405).

use super::{nearest_parameter, refused, stations_between};
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation,
            resolve_curve_ref_before,
        },
    },
    surfacing::{
        NurbsCurve3D,
        blend_curve::{BlendBetweenCurvesOptions, CurveEnd},
        blend_curve_attach::closest_curve_endpoints,
    },
    tolerances::CONFUSION_TOL,
    vec3::{add, dist, dot, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The shortest tangent (cm): 0.01 mm. A shorter one could turn around.
pub const LEAST_TANGENT_CM: f64 = 1e-3;
/// The square of the sine between the view line and a tangent. Below it, a small move of the
/// pointer is a very large length.
const LEAST_SLOPE: f64 = 1.0e-3; // tol:angular

/// One attached end of a blend curve.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendHandle {
    feature: u64,
    is_start: bool,
    parent: NurbsCurve3D,
    at: [f64; 3],
    /// The direction and the length (cm) from the end to the next control point.
    tangent: Option<([f64; 3], f64)>,
    /// The scale of the attachment for a tangent of 1 cm.
    scale_per_cm: f64,
    /// The Flip that keeps the direction when the attachment gets a parameter.
    flip: bool,
}

/// A new place of an attached end, and the arguments that move the end there.
#[derive(Clone, Debug, PartialEq)]
pub struct SlidEnd {
    pub at: [f64; 3],
    pub args: Value,
}

impl PartDocument {
    /// The attached ends of the blend curves among the features `shown`.
    ///
    /// # Example
    /// `let ends = part.blend_handles(&[7].into())?;`
    pub fn blend_handles(&self, shown: &BTreeSet<u64>) -> Result<Vec<BlendHandle>, DomainError> {
        let mut handles = Vec::new();
        for feature in shown {
            let found = self.features().get(FeatureId(*feature));
            let Ok(PartFeatureDefinition::Surfacing(blend)) = found.map(|it| it.definition())
            else {
                continue;
            };
            if let Some(CurveEditRecipe::Blend { options }) = blend.curve_edit_recipe() {
                let ends = self.ends_of(*feature, blend, options);
                handles.extend(ends.map_err(|cause| refused(&cause))?);
            }
        }
        Ok(handles)
    }

    fn ends_of(
        &self,
        feature: u64,
        blend: &SurfacingFeatureDefinition,
        options: &BlendBetweenCurvesOptions,
    ) -> Result<[BlendHandle; 2], String> {
        let (snapshot, id) = (self.to_eval_snapshot(), Some(FeatureId(feature)));
        let SurfacingOperation::Curve3D { curve, .. } =
            blend.resolve_with_snapshot(&snapshot, id)?
        else {
            return Err(format!("expected a blend curve, got the feature {feature}"));
        };
        let parents = parents_of(blend, |at| resolve_curve_ref_before(&snapshot, at, id))?;
        let flips = flips_at_parameter(&parents, options);
        let [first, second] = parents;
        let ends = [(true, first, flips[0]), (false, second, flips[1])];
        Ok(ends.map(|(is_start, parent, flip)| {
            BlendHandle::of(feature, &curve, (is_start, parent, flip))
        }))
    }
}

/// The two curves that the blend is attached to.
fn parents_of(
    blend: &SurfacingFeatureDefinition,
    read: impl Fn(&SurfacingGeometryRef) -> Result<NurbsCurve3D, String>,
) -> Result<[NurbsCurve3D; 2], String> {
    let refs = &blend.input_refs().sketch_curve_refs;
    match refs.as_slice() {
        [a, b] => Ok([read(a)?, read(b)?]),
        _ => Err(format!("expected two curves of a blend, got {refs:?}")),
    }
}

/// An attachment to an end takes the direction out of the curve, or into it. An attachment to a
/// parameter takes the direction of the curve.
fn flips_at_parameter(
    [a, b]: &[NurbsCurve3D; 2],
    options: &BlendBetweenCurvesOptions,
) -> [bool; 2] {
    let near = closest_curve_endpoints(a, b);
    let is_against = [
        options.param_a.is_none() && options.end_a.unwrap_or(near.0) == CurveEnd::Start,
        options.param_b.is_none() && options.end_b.unwrap_or(near.1) == CurveEnd::End,
    ];
    [
        options.flip_start ^ is_against[0],
        options.flip_end ^ is_against[1],
    ]
}

/// The point at an end, and the next one.
fn first_points(points: &[[f64; 3]], is_start: bool) -> [[f64; 3]; 2] {
    let last = points.len() - 1;
    match is_start {
        true => [points[0], points[1]],
        false => [points[last], points[last - 1]],
    }
}

impl BlendHandle {
    fn of(
        feature: u64,
        blend: &NurbsCurve3D,
        (is_start, parent, flip): (bool, NurbsCurve3D, bool),
    ) -> Self {
        let points = &blend.control_points;
        let chord = dist(points[0], points[points.len() - 1]);
        let [at, next] = first_points(points, is_start);
        let direction = normalize(sub(next, at), CONFUSION_TOL);
        Self {
            feature,
            is_start,
            parent,
            at,
            tangent: direction.map(|direction| (direction, dist(at, next))),
            scale_per_cm: blend.degree as f64 / chord,
            flip,
        }
    }

    /// The feature of the blend curve. Example: `let feature = handle.feature();`
    pub fn feature(&self) -> u64 {
        self.feature
    }

    /// True for the end on curve A. Example: `let first = handle.is_start();`
    pub fn is_start(&self) -> bool {
        self.is_start
    }

    /// The place of the attached end (cm). Example: `let place = handle.at();`
    pub fn at(&self) -> [f64; 3] {
        self.at
    }

    /// The direction and the length (cm) of the tangent. A G0 end of a straight curve also has one.
    ///
    /// # Example
    /// `let length = handle.tangent().map(|(_, length)| length);`
    pub fn tangent(&self) -> Option<([f64; 3], f64)> {
        self.tangent
    }

    /// The end at the place of the other curve that is nearest to the `line` of the view.
    ///
    /// # Example
    /// `let slid = handle.slid([eye, view]);`
    pub fn slid(&self, [origin, direction]: [[f64; 3]; 2]) -> SlidEnd {
        let distance = |at: f64| super::distance_to_line(self.parent.eval(at), origin, direction);
        let (first, last) = self.parent.domain();
        let mut breaks = self.parent.knots.clone();
        breaks.retain(|knot| (first..=last).contains(knot));
        breaks.dedup();
        let at = nearest_parameter(&stations_between(&breaks), &distance);
        let [place, parameter, flip] = match self.is_start {
            true => ["atA", "tA", "flipA"],
            false => ["atB", "tB", "flipB"],
        };
        let unit = ((at - first) / (last - first)).clamp(0.0, 1.0);
        SlidEnd {
            at: self.parent.eval(at),
            args: json!({ place: "param", parameter: unit, flip: self.flip }),
        }
    }

    /// How far (cm) the `line` of the view is along the tangent. `None` when the view looks along
    /// the tangent.
    ///
    /// # Example
    /// `let start = handle.along([eye, view]);`
    pub fn along(&self, [origin, view]: [[f64; 3]; 2]) -> Option<f64> {
        let (direction, _) = self.tangent?;
        let view = normalize(view, CONFUSION_TOL)?;
        let cosine = dot(direction, view);
        let slope = 1.0 - cosine * cosine;
        let between = sub(origin, self.at);
        let place = dot(between, direction) - dot(between, view) * cosine;
        (slope > LEAST_SLOPE).then_some(place / slope)
    }

    /// The nearest length (cm) that a tangent can have, and its arguments. The direction stays.
    ///
    /// # Example
    /// `let (length, args) = handle.lengthened(-2.0);`
    pub fn lengthened(&self, length: f64) -> (f64, Value) {
        let length = length.max(LEAST_TANGENT_CM);
        let key = if self.is_start { "scaleA" } else { "scaleB" };
        let scale = length * self.scale_per_cm;
        (length, json!({ key: scale.to_string() }))
    }

    /// The end of a tangent with this length (cm). Example: `let tip = handle.tip(2.0);`
    pub fn tip(&self, length: f64) -> [f64; 3] {
        self.tangent.map_or(self.at, |(direction, _)| {
            add(self.at, scale(direction, length))
        })
    }
}

#[cfg(test)]
#[path = "handles_tests.rs"]
mod tests;
