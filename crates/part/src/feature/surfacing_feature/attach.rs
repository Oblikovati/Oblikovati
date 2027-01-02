// SPDX-License-Identifier: GPL-2.0-only
//! Attach: one curve or one surface takes the place of two (#4405).
use super::{
    CageEdit, CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition,
    SurfacingGeometryRef, SurfacingMeshKind, SurfacingOperation,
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
        self.with_change(|recipe| recipe.attach = Some(attach))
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

    /// The other bodies whose place the first body of this feature also takes.
    pub(super) fn other_replaced_sources(&self) -> &[SurfacingGeometryRef] {
        let refs = self.input_refs();
        let sources = match self.curve_edit_recipe() {
            _ if self.recipe.keeps_source => return &[],
            _ if self.attach().is_some() && refs.body_refs.is_empty() => &refs.sketch_curve_refs,
            Some(CurveEditRecipe::CageEdit {
                edit: CageEdit::Tool { .. },
            }) => &refs.body_refs,
            _ if self.attach().is_some() || self.merges_meshes() => &refs.body_refs,
            _ => return &[],
        };
        sources.get(1..).unwrap_or_default()
    }

    fn merges_meshes(&self) -> bool {
        use SurfacingMeshKind::{MeshBridge, MeshMerge};
        let SurfacingOperation::MeshSurface { kind, .. } = self.operation() else {
            return false;
        };
        matches!(kind, MeshMerge | MeshBridge)
    }

    /// Whether one body takes the place of several.
    pub(crate) fn joins_sources(&self) -> bool {
        self.attach().is_some() || !self.other_replaced_sources().is_empty()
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
