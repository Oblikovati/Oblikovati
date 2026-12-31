// SPDX-License-Identifier: GPL-2.0-only
//! Attach: one curve or one surface takes the place of two (#4405).
use super::{
    SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation,
    inputs_resolve::resolve_curve_ref_before, resolve_offset::surface_and_trim,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        align_rebuild::{AttachRecipe, attach_curves, attach_patches},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use std::sync::Arc;

impl AttachRecipe {
    pub(crate) fn joined_curves(
        self,
        [first, second]: [&NurbsCurve3D; 2],
    ) -> Result<SurfacingOperation, String> {
        Ok(SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CvCurve,
            curve: attach_curves(first, second, self)?,
        })
    }

    /// A trim is a loop in the parameters of one source, thus a trimmed surface is refused.
    pub(crate) fn joined_patches(
        self,
        sources: &[(NurbsSurfacePatch, Option<Box<BrepBodyModel>>); 2],
    ) -> Result<SurfacingOperation, String> {
        let [(first, first_trim), (second, second_trim)] = sources;
        if first_trim.is_some() || second_trim.is_some() {
            return Err("attach of a trimmed surface: untrim first".into());
        }
        Ok(SurfacingOperation::CvSculpt {
            base_surface: attach_patches(first, second, self)?,
            offsets: Vec::new(),
            falloff: None,
            symmetry: None,
        })
    }
}

impl SurfacingFeatureDefinition {
    /// Join the two sources of this feature.
    ///
    /// # Example
    /// ```ignore
    /// let one = definition.with_attach(AttachRecipe { position: 0.01, blend_bias: None, insert_spans: false });
    /// ```
    pub fn with_attach(self, attach: AttachRecipe) -> Self {
        let mut recipe = (*self.recipe).clone();
        recipe.attach = Some(attach);
        Self {
            recipe: Arc::new(recipe),
        }
    }

    /// How this feature joins its two sources, when it does.
    ///
    /// # Example
    /// ```ignore
    /// let position = definition.attach().map(|attach| attach.position);
    /// ```
    pub fn attach(&self) -> Option<AttachRecipe> {
        self.recipe.attach
    }

    /// Whether the feature is an edit for each kind of its operation.
    pub(super) fn divides_or_joins(&self) -> bool {
        self.detach().is_some() || self.attach().is_some()
    }

    /// The second body whose place the first body of this feature takes.
    pub(super) fn second_replaced_source(&self) -> Option<&SurfacingGeometryRef> {
        if self.recipe.keeps_source || self.attach().is_none() {
            return None;
        }
        let refs = self.input_refs();
        refs.body_refs.iter().chain(&refs.sketch_curve_refs).nth(1)
    }

    /// Join the current sources, before `self_id`.
    pub(super) fn attached_sources(
        &self,
        attach: AttachRecipe,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let refs = self.input_refs();
        if let [first, second] = refs.sketch_curve_refs.as_slice() {
            let read = |curve| resolve_curve_ref_before(snapshot, curve, self_id);
            return attach.joined_curves([&read(first)?, &read(second)?]);
        }
        let [first, second] = refs.body_refs.as_slice() else {
            return Err("attach: expected two curves or two surfaces as sources".into());
        };
        let read = |surface| surface_and_trim(snapshot, surface, self_id);
        attach.joined_patches(&[read(first)?, read(second)?])
    }
}
