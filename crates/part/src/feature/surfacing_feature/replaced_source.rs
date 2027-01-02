// SPDX-License-Identifier: GPL-2.0-only
//! The body that a feature replaces with its first body.
use super::{SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation};
use crate::feature::FeatureId;

impl SurfacingFeatureDefinition {
    /// Return the referenced upstream feature `FeatureId` whose body this feature supersedes
    /// in place, or `None` when not an in-place edit or when no ID is bound yet.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn target_id(def: &SurfacingFeatureDefinition) {
    ///     let _ = def.in_place_target_feature_id();
    /// }
    /// ```ignore
    pub fn in_place_target_feature_id(&self) -> Option<FeatureId> {
        self.replaced_source()
            .and_then(SurfacingGeometryRef::bound_feature_id)
    }

    /// The reference to the body that the first body of this feature replaces.
    pub(crate) fn replaced_source(&self) -> Option<&SurfacingGeometryRef> {
        let is_edit = self.divides_or_joins() || self.operation().is_in_place_edit();
        if self.recipe.keeps_source || !is_edit {
            return None;
        }
        self.in_place_target_ref()
    }

    /// Return the referenced upstream feature name whose body this feature replaces in place,
    /// or `None` for creation operations and unreferenced standalone operations.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn target_name(def: &SurfacingFeatureDefinition) -> Option<&str> {
    ///     def.in_place_target_feature_name()
    /// }
    /// ```ignore
    pub fn in_place_target_feature_name(&self) -> Option<&str> {
        self.replaced_source()
            .and_then(SurfacingGeometryRef::body_feature_name)
    }

    fn in_place_target_ref(&self) -> Option<&SurfacingGeometryRef> {
        let refs = self.input_refs();
        let is_target = |r: &&SurfacingGeometryRef| {
            matches!(
                r,
                SurfacingGeometryRef::SurfaceBody { .. } | SurfacingGeometryRef::ModelEdge { .. }
            )
        };
        // An edited curve is the first one; the others, and a surface, only help the edit.
        if let SurfacingOperation::Curve3D { .. } | SurfacingOperation::CurvePieces { .. } =
            self.operation()
        {
            return refs.sketch_curve_refs.first().filter(is_target);
        }
        let body_faces = refs.body_refs.iter().chain(&refs.face_refs);
        if matches!(self.operation(), SurfacingOperation::AlignSurface { .. }) {
            return body_faces.filter(is_target).nth(1);
        }
        body_faces.chain(&refs.sketch_curve_refs).find(is_target)
    }
}
