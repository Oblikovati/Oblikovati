// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Surface Trim features during ordered Part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{
        FeatureId,
        hole::HoleOriginPlane,
        surface_trim::{
            ResolvedSurfaceTrim, ResolvedSurfaceTrimTool, SurfaceTrimDefinition, SurfaceTrimTool,
        },
        work_plane::WorkPlaneResolver,
    },
    sketch::SketchPlane,
};

type TrimFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_surface_trim(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfaceTrimDefinition,
    ) -> Result<(), TrimFailure> {
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.target_body())?;
        let (tool, tool_slot) = self.resolve_trim_tool(backend, definition)?;
        let target = self.require_body(slot, "surface trim target slot")?;
        let tool_body = self.require_opt_body(tool_slot, "surface trim tool slot")?;
        let input = ResolvedSurfaceTrim {
            tool,
            remove_side: definition.remove_side(),
        };
        let result = backend.evaluate_surface_trim(feature, target, tool_body, input)?;
        self.verify_and_commit_replaced(backend, slot, feature, definition.target_body(), result)
    }

    fn resolve_trim_tool(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &SurfaceTrimDefinition,
    ) -> Result<(ResolvedSurfaceTrimTool, Option<BodySlot>), TrimFailure> {
        match definition.tool() {
            SurfaceTrimTool::OriginPlane(origin) => {
                Ok((ResolvedSurfaceTrimTool::Plane(origin_plane(*origin)), None))
            }
            SurfaceTrimTool::WorkPlane(id) => self.resolve_trim_work_plane(*id),
            SurfaceTrimTool::SurfaceFace { body, face } => {
                self.resolve_trim_face_tool(backend, definition, body, face)
            }
        }
    }

    fn resolve_trim_work_plane(
        &self,
        id: FeatureId,
    ) -> Result<(ResolvedSurfaceTrimTool, Option<BodySlot>), TrimFailure> {
        let plane = self.datums.plane(id).map_err(|cause| {
            PartFeatureFailure::SurfaceTrimInput(format!("surface trim work plane {id:?}: {cause}"))
        })?;
        Ok((ResolvedSurfaceTrimTool::Plane(plane), None))
    }

    fn resolve_trim_face_tool(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &SurfaceTrimDefinition,
        body: &[u8],
        face: &[u8],
    ) -> Result<(ResolvedSurfaceTrimTool, Option<BodySlot>), TrimFailure> {
        let source = definition.tool_body_source().ok_or_else(|| {
            PartFeatureFailure::SurfaceTrimInput(
                "surface trim tool face: expected a tool body source".into(),
            )
        })?;
        let slot = self.resolve_slot(backend, source, body)?;
        let tool = ResolvedSurfaceTrimTool::SurfaceFace {
            face_key: face.to_vec(),
        };
        Ok((tool, Some(slot)))
    }
}

fn origin_plane(plane: HoleOriginPlane) -> SketchPlane {
    match plane {
        HoleOriginPlane::Xy => SketchPlane::xy(),
        HoleOriginPlane::Xz => SketchPlane::xz(),
        HoleOriginPlane::Yz => SketchPlane::yz(),
    }
}
