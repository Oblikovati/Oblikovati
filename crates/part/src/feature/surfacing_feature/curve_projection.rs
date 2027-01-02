// SPDX-License-Identifier: GPL-2.0-only
//! The recipe of a curve that a feature projects on surfaces (#4405).
use super::{CurveEditRecipe, SurfacingFeatureDefinition};
use crate::{
    feature::work_axis::WorkAxisReference, kernel::curve_projection::ProjectionRule, vec3,
};
use serde::{Deserialize, Serialize};

/// What gives the direction of a projection.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectionVector {
    X,
    Y,
    Z,
    /// The direction that the view had when the user chose it. A later turn has no effect.
    View([f64; 3]),
    /// The axis in [`CurveProjection::picked`].
    Picked,
    /// The normals of the surfaces, thus no vector.
    Normal,
}

/// How a feature projects its source curve on its target.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveProjection {
    /// The result is a curve on the surfaces, not a free curve in space.
    pub on_surface: bool,
    pub vector: ProjectionVector,
    /// The selected axis. A principal direction keeps it, thus the user can go back to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picked: Option<WorkAxisReference>,
    /// The largest distances in cm along the vector and opposite to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<[f64; 2]>,
}

impl CurveProjection {
    /// The rule of the projection; `axis` gives the direction of the selected axis.
    pub(crate) fn rule(
        &self,
        axis: impl FnOnce(WorkAxisReference) -> Result<[f64; 3], String>,
    ) -> Result<ProjectionRule, String> {
        let direction = match self.vector {
            ProjectionVector::X => [1.0, 0.0, 0.0],
            ProjectionVector::Y => [0.0, 1.0, 0.0],
            ProjectionVector::Z => [0.0, 0.0, 1.0],
            ProjectionVector::View(direction) => direction,
            ProjectionVector::Picked => axis(self.picked.ok_or("projection: expected an axis")?)?,
            ProjectionVector::Normal => return Ok(ProjectionRule::Normal),
        };
        let unit = vec3::normalize(direction, crate::tolerances::SINGULARITY_TOL);
        Ok(ProjectionRule::Along {
            direction: unit.ok_or_else(|| {
                format!("projection direction {direction:?}: expected a length above zero")
            })?,
            reach: self.limits,
        })
    }
}

impl SurfacingFeatureDefinition {
    /// How this feature projects its curve, when it does.
    ///
    /// # Example
    /// ```ignore
    /// let vector = definition.curve_projection().map(|projection| projection.vector);
    /// ```
    pub fn curve_projection(&self) -> Option<&CurveProjection> {
        match self.curve_edit_recipe() {
            Some(CurveEditRecipe::ProjectOn { projection }) => Some(projection),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "curve_projection_tests.rs"]
mod tests;
