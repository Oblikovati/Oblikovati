// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Freeform features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::{BodyLineageIndex, BodySlot},
    body_resolution::resolve_body_face,
};
use crate::{
    document::FreeformCageEdits,
    feature::{
        FeatureId,
        freeform::FreeformDefinition,
        surfacing_feature::{
            SubdEdgeCrease, SurfacingFeatureDefinition, SurfacingOperation, freeform_to_subd_cage,
        },
        work_axis::WorkAxisReferenceExt,
        work_plane::{WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_freeform(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &FreeformDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if !definition.is_finished() {
            return Ok(());
        }
        if let Some(edits) = active_freeform_edits(snapshot, feature) {
            return self.evaluate_edited_freeform(snapshot, backend, feature, definition, edits);
        }
        let resolved = self.resolve_freeform_input(backend, definition)?;
        let result = backend.evaluate_freeform(feature, resolved)?;
        self.register_single_body(feature, result)
    }

    fn resolve_freeform_input(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &FreeformDefinition,
    ) -> Result<
        crate::feature::freeform::ResolvedFreeform,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        let (bodies, lineage, datums) = (&self.bodies, &self.body_lineage, &self.datums);
        definition
            .resolve(
                |r| resolve_freeform_plane(datums, bodies, lineage, backend, r),
                |a| {
                    a.line(datums)
                        .map(|l| l.direction())
                        .map_err(|c| c.to_string())
                },
            )
            .map_err(PartFeatureFailure::BodyReference)
    }

    fn evaluate_edited_freeform(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &FreeformDefinition,
        edits: &FreeformCageEdits,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let op = build_edited_subd_op(snapshot, definition, edits)
            .map_err(PartFeatureFailure::BodyReference)?;
        let def = SurfacingFeatureDefinition::new(op).map_err(PartFeatureFailure::BodyReference)?;
        self.evaluate_surfacing_feature(snapshot, backend, feature, &def)
    }
}

fn active_freeform_edits(
    snapshot: &DocumentSnapshot,
    feature: FeatureId,
) -> Option<&FreeformCageEdits> {
    snapshot
        .freeform_cages
        .get(&feature.0)
        .filter(|e| e.has_edits())
}

fn build_edited_subd_op(
    snapshot: &DocumentSnapshot,
    definition: &FreeformDefinition,
    edits: &FreeformCageEdits,
) -> Result<SurfacingOperation, String> {
    let mut cage = freeform_to_subd_cage(snapshot, definition)?;
    apply_cage_offsets(&mut cage.vertices, edits);
    let edge_creases = edits
        .edge_creases
        .iter()
        .map(|(&[v0, v1], &sharpness)| SubdEdgeCrease { v0, v1, sharpness })
        .collect();
    Ok(SurfacingOperation::SubdSurface {
        vertices: cage.vertices,
        faces: cage.faces,
        subdiv_levels: edits.level.clamp(1, 3) as usize,
        edge_creases,
        vertex_creases: std::collections::BTreeMap::new(),
    })
}

fn apply_cage_offsets(vertices: &mut [[f64; 3]], edits: &FreeformCageEdits) {
    for (&idx, &delta) in &edits.vertex_offsets {
        if let Some(v) = vertices.get_mut(idx) {
            *v = [v[0] + delta[0], v[1] + delta[1], v[2] + delta[2]];
        }
    }
}

fn resolve_freeform_plane(
    datums: &crate::feature::work_plane::WorkPlaneEvaluation,
    bodies: &std::collections::BTreeMap<BodySlot, crate::kernel::NamedSolid>,
    lineage: &BodyLineageIndex,
    backend: &crate::kernel::PartKernelEvaluator<'_>,
    reference: &WorkPlaneReference,
) -> Result<SketchPlane, String> {
    match reference {
        WorkPlaneReference::Origin(origin) => Ok(crate::sketch::SketchPlane::from_origin(*origin)),
        WorkPlaneReference::Feature(id) => datums.plane(*id).map_err(|cause| cause.to_string()),
        WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
            resolve_body_face(bodies, lineage, backend, face).map_err(|cause| cause.to_string())
        }
    }
}
