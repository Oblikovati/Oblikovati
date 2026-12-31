// SPDX-License-Identifier: GPL-2.0-only
//! Detach: divide a curve or a surface at one parameter (#4405).
//!
//! The first piece is the first body of the feature. The second piece is an additional body with
//! its own role, thus both keep their keys when the parameter changes.
use super::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation,
    inputs_resolve::resolve_curve_ref_before, resolve_offset::surface_and_trim,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        align_rebuild::{detach_curve, detach_patch},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Where a feature divides its source.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DetachRecipe {
    /// The place in the parameter range of the source, from 0 to 1.
    pub at: f64,
    /// The place is in the V range of a surface, not in its U range.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_v: bool,
}

impl DetachRecipe {
    pub(crate) fn curves(self, source: &NurbsCurve3D) -> Result<Vec<SurfacingOperation>, String> {
        let pieces = detach_curve(source, self.at)?.into_iter();
        let kind = SurfacingCurveKind::CvCurve;
        let made = pieces.map(|curve| SurfacingOperation::Curve3D { kind, curve });
        Ok(made.collect())
    }

    /// A trim is a loop in the parameters of the whole surface, thus a trimmed surface is refused.
    pub(crate) fn patches(
        self,
        (source, trimmed): (&NurbsSurfacePatch, Option<&BrepBodyModel>),
    ) -> Result<Vec<SurfacingOperation>, String> {
        if trimmed.is_some() {
            return Err("detach of a trimmed surface: expected a surface without a trim".into());
        }
        let pieces = detach_patch(source, self.in_v, self.at)?.into_iter();
        let made = pieces.map(|base_surface| SurfacingOperation::CvSculpt {
            base_surface,
            offsets: Vec::new(),
            falloff: None,
            symmetry: None,
        });
        Ok(made.collect())
    }
}

impl SurfacingFeatureDefinition {
    /// Divide the source of this feature.
    ///
    /// # Example
    /// ```ignore
    /// let halves = definition.with_detach(DetachRecipe { at: 0.5, in_v: false });
    /// ```
    pub fn with_detach(self, detach: DetachRecipe) -> Self {
        let mut recipe = (*self.recipe).clone();
        recipe.detach = Some(detach);
        Self {
            recipe: Arc::new(recipe),
        }
    }

    /// Where this feature divides its source, when it does.
    ///
    /// # Example
    /// ```ignore
    /// let at = definition.detach().map(|detach| detach.at);
    /// ```
    pub fn detach(&self) -> Option<DetachRecipe> {
        self.recipe.detach
    }

    /// The pieces of the current source, before `self_id`. A closed source has only one.
    pub(super) fn detached_pieces(
        &self,
        detach: DetachRecipe,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<Vec<SurfacingOperation>, String> {
        let refs = self.input_refs();
        if let Some(curve) = refs.sketch_curve_refs.first() {
            return detach.curves(&resolve_curve_ref_before(snapshot, curve, self_id)?);
        }
        let surface = refs.body_refs.first();
        let surface = surface.ok_or("detach has no source: expected a curve or a surface")?;
        let (patch, trimmed) = surface_and_trim(snapshot, surface, self_id)?;
        detach.patches((&patch, trimmed.as_deref()))
    }
}
