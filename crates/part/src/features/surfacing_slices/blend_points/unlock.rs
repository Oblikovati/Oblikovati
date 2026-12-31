// SPDX-License-Identifier: GPL-2.0-only
//! Blend Curve Planarize takes the lock off a flat curve: the source gets the flat shape, and the
//! feature that made it flat goes away (#4405).

use super::refused;
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation,
        },
    },
    surfacing::NurbsCurve3D,
    tolerances::CONFUSION_TOL,
    vec3::dist,
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

/// The changes that free a flat curve from its plane. Together they are one step for the user.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveUnlock {
    /// The source and its new arguments. `None` when the source is in the plane already.
    pub edit: Option<(u64, Value)>,
    /// The feature that must go away afterwards.
    pub removed: u64,
}

impl PartDocument {
    /// The changes that take the lock off the curve `feature`. `None` for a curve without a lock.
    ///
    /// # Example
    /// `let unlock = part.unlocked_curve(9)?;`
    pub fn unlocked_curve(&self, feature: u64) -> Result<Option<CurveUnlock>, DomainError> {
        let Some(flat) = self.surfacing(feature) else {
            return Ok(None);
        };
        if !matches!(
            flat.curve_edit_recipe(),
            Some(CurveEditRecipe::Planarize { .. })
        ) {
            return Ok(None);
        }
        let edit = self.flat_source(feature, flat);
        let edit = edit.map_err(|cause| refused(&cause))?;
        Ok(Some(CurveUnlock {
            edit,
            removed: feature,
        }))
    }

    fn surfacing(&self, feature: u64) -> Option<&SurfacingFeatureDefinition> {
        match self.features().get(FeatureId(feature)).ok()?.definition() {
            PartFeatureDefinition::Surfacing(surface) => Some(surface),
            _ => None,
        }
    }

    fn live_curve(
        &self,
        feature: u64,
        surface: &SurfacingFeatureDefinition,
    ) -> Result<(SurfacingCurveKind, NurbsCurve3D), String> {
        let snapshot = self.to_eval_snapshot();
        match surface.resolve_with_snapshot(&snapshot, Some(FeatureId(feature)))? {
            SurfacingOperation::Curve3D { kind, curve } => Ok((kind, curve)),
            _ => Err(format!("expected a curve, got the feature {feature}")),
        }
    }

    /// The source with the arguments that give it the shape of the flat curve.
    fn flat_source(
        &self,
        feature: u64,
        flat: &SurfacingFeatureDefinition,
    ) -> Result<Option<(u64, Value)>, String> {
        let source = source_of(flat)?;
        let made = self.surfacing(source);
        let made = made.ok_or_else(|| format!("expected a curve, got the feature {source}"))?;
        let (_, flat) = self.live_curve(feature, flat)?;
        let (kind, own) = self.live_curve(source, made)?;
        if is_same_shape(&own, &flat) {
            return Ok(None);
        }
        let args = self.flat_arguments((source, kind), &flat)?;
        Ok(Some((source, args)))
    }

    /// The step to a plane is a parallel projection. A curve of control vertices, and a natural
    /// spline with the same knots, keep their shape in such a projection.
    fn flat_arguments(
        &self,
        (source, kind): (u64, SurfacingCurveKind),
        flat: &NurbsCurve3D,
    ) -> Result<Value, String> {
        let points = self.blend_points(source);
        if let Some(points) = points.map_err(|cause| cause.to_string())? {
            return points.flattened(flat);
        }
        match kind {
            SurfacingCurveKind::CvCurve => Ok(json!({ "points": flat.control_points })),
            _ => Err(format!(
                "the source is a {kind:?} that other curves shape; expected a curve with own points"
            )),
        }
    }
}

fn source_of(flat: &SurfacingFeatureDefinition) -> Result<u64, String> {
    let refs = &flat.input_refs().sketch_curve_refs;
    let source = match refs.as_slice() {
        [source] => source.bound_feature_id(),
        _ => return Err(format!("expected one source curve, got {}", refs.len())),
    };
    let source = source.ok_or("expected a source that is a curve of the part, not a sketch")?;
    Ok(source.0)
}

impl super::BlendPoints {
    fn flattened(&self, flat: &NurbsCurve3D) -> Result<Value, String> {
        self.require_no_weights()?;
        self.require_natural()?;
        let points: Vec<_> = self.parameters.iter().map(|at| flat.eval(*at)).collect();
        let last = points.len() - 1;
        for (index, is_attached) in [0, last].into_iter().zip(self.is_attached) {
            let [own, new] = [self.points[index], points[index]];
            if is_attached && dist(own, new) > CONFUSION_TOL {
                return Err(format!(
                    "the attached end at {own:?} cm is not in the plane; detach it first"
                ));
            }
        }
        Ok(self.arguments(&points, Some(self.parameters.clone())))
    }
}

fn is_same_shape(a: &NurbsCurve3D, b: &NurbsCurve3D) -> bool {
    let (own, other) = (&a.control_points, &b.control_points);
    let mut pairs = own.iter().zip(other);
    own.len() == other.len()
        && a.knots == b.knots
        && pairs.all(|(a, b)| dist(*a, *b) <= CONFUSION_TOL)
}

#[cfg(test)]
#[path = "unlock_tests.rs"]
mod tests;
