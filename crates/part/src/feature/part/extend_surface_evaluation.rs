// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Extend features during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{
    FeatureId,
    extend_surface::{
        ExtendSurfaceDefinition, ExtendSurfaceExtent, ExtendSurfaceTermination,
        ResolvedExtendSurface, ResolvedExtendSurfaceExtent,
    },
    fillet::reference_identity,
    work_plane::WorkPlaneResolver,
};

type ExtendFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_extend_surface(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ExtendSurfaceDefinition,
    ) -> Result<(), ExtendFailure> {
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.target_body())?;
        let extent = self.resolve_extend_surface_extent(backend, definition)?;
        let target = self.require_body(slot, "extend surface target slot")?;
        let input = ResolvedExtendSurface {
            edges: definition.edges().to_vec(),
            edge_chain: definition.edge_chain(),
            extent,
            method: definition.method(),
        };
        let result = backend.evaluate_extend_surface(feature, target, input)?;
        self.verify_and_commit_replaced(backend, slot, feature, definition.target_body(), result)
    }

    fn resolve_extend_surface_extent(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &ExtendSurfaceDefinition,
    ) -> Result<ResolvedExtendSurfaceExtent, ExtendFailure> {
        use ExtendSurfaceTermination as T;
        match definition.extent() {
            ExtendSurfaceExtent::Distance(d) => Ok(ResolvedExtendSurfaceExtent::Distance(*d)),
            ExtendSurfaceExtent::To(T::OriginPlane(o)) => {
                Ok(ResolvedExtendSurfaceExtent::ToPlane(o.sketch_plane()))
            }
            ExtendSurfaceExtent::To(T::WorkPlane(id)) => self.resolve_extend_work_plane(*id),
            ExtendSurfaceExtent::To(T::Face { body, face }) => {
                self.resolve_extend_face_termination(backend, body, face)
            }
        }
    }

    fn resolve_extend_work_plane(
        &self,
        id: FeatureId,
    ) -> Result<ResolvedExtendSurfaceExtent, ExtendFailure> {
        let plane = self.datums.plane(id).map_err(|cause| {
            PartFeatureFailure::BodyReference(format!(
                "extend surface termination plane {id:?}: {cause}"
            ))
        })?;
        Ok(ResolvedExtendSurfaceExtent::ToPlane(plane))
    }

    fn resolve_extend_face_termination(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        body: &[u8],
        face: &[u8],
    ) -> Result<ResolvedExtendSurfaceExtent, ExtendFailure> {
        let (_, source) = reference_identity(body, 4, "extend surface termination body")
            .map_err(PartFeatureFailure::BodyReference)?;
        let slot = self.resolve_slot(backend, source, body)?;
        let term_body = self.require_body(slot, "extend surface termination slot")?;
        let plane = backend
            .resolve_planar_face(term_body, face)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(ResolvedExtendSurfaceExtent::ToPlane(plane))
    }
}
