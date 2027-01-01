// SPDX-License-Identifier: GPL-2.0-only
//! Add Points: one more point after an end of a CV curve or of an edit point curve (#4405).
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
};
use serde_json::{Value, json};

/// The CVs of a curve, and their weights when it has some.
type Cvs = (Vec<[f64; 3]>, Option<Vec<f64>>);

const CLOSED: &str = "closed curves cannot be extended";
const NO_POINTS: &str = "Cannot add points to the active object.";

impl PartDocument {
    /// The start and the end of the curve `feature`, in cm, when it can take more points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.extendable_ends(7).is_err());
    /// ```
    pub fn extendable_ends(&self, feature: u64) -> Result<[[f64; 3]; 2], String> {
        let (surface, curve) = self.drawn_curve(feature)?;
        if curve.meets_itself() {
            return Err(CLOSED.into());
        }
        if cvs_of(surface).is_none() && !surface.goes_through_points() {
            return Err(NO_POINTS.into());
        }
        let (start, end) = curve.domain();
        Ok([curve.eval(start), curve.eval(end)])
    }

    /// The `features.edit` arguments for the curve `feature` with one more point at `at` (cm),
    /// before its start or after its end.
    ///
    /// # Example
    /// `let args = part.extended_curve(7, false, [8.0, 0.0, 0.0])?;`
    pub fn extended_curve(
        &self,
        feature: u64,
        at_start: bool,
        at: [f64; 3],
    ) -> Result<Value, String> {
        self.extendable_ends(feature)?;
        let blend = self.blend_points(feature);
        match blend.map_err(|cause| cause.to_string())? {
            Some(points) => {
                let last = points.points().len() - 1;
                points.with_point_after(if at_start { 0 } else { last }, at)
            }
            None => self.with_end_cv(feature, at_start, at),
        }
    }

    fn with_end_cv(&self, feature: u64, at_start: bool, at: [f64; 3]) -> Result<Value, String> {
        let (surface, _) = self.drawn_curve(feature)?;
        let (mut cvs, mut weights) = cvs_of(surface).ok_or(NO_POINTS)?;
        let index = if at_start { 0 } else { cvs.len() };
        cvs.insert(index, at);
        if let Some(weights) = &mut weights {
            weights.insert(index, 1.0);
        }
        // The old knots are for the old number of CVs.
        Ok(json!({ "points": cvs, "weights": weights, "knots": null }))
    }

    fn drawn_curve(
        &self,
        feature: u64,
    ) -> Result<(&SurfacingFeatureDefinition, NurbsCurve3D), String> {
        let id = FeatureId(feature);
        let found = self.features().get(id).map(|it| it.definition());
        let Ok(PartFeatureDefinition::Surfacing(surface)) = found else {
            return Err(NO_POINTS.into());
        };
        match surface.resolve_with_snapshot(&self.to_eval_snapshot(), Some(id))? {
            SurfacingOperation::Curve3D { curve, .. } => Ok((surface, curve)),
            _ => Err(NO_POINTS.into()),
        }
    }
}

/// The CVs and the weights that the user gave; an attached end has no free place for a point.
fn cvs_of(surface: &SurfacingFeatureDefinition) -> Option<Cvs> {
    match surface.curve_edit_recipe()? {
        CurveEditRecipe::Snapped {
            is_edit_point: false,
            base_points,
            weights,
            start_snap: None,
            end_snap: None,
            ..
        } => Some((base_points.clone(), weights.clone())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "curve_extension_tests.rs"]
mod tests;
