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
        freeform::{FreeformDefinition, ResolvedFreeform},
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingOperation, cage_operation, form_cage,
        },
        work_axis::WorkAxisReferenceExt,
        work_plane::{WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
    surfacing::subd::{SubdCage, canonical_edge},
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
        let form = self.resolve_freeform_input(backend, definition)?;
        let edits = snapshot.freeform_cages.get(&feature.0);
        let op = subdivided_form(&form, edits).map_err(PartFeatureFailure::BodyReference)?;
        let surface = SurfacingFeatureDefinition::new(op);
        let surface = surface.map_err(PartFeatureFailure::BodyReference)?;
        self.evaluate_surfacing_feature(snapshot, backend, feature, &surface)
    }

    fn resolve_freeform_input(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &FreeformDefinition,
    ) -> Result<ResolvedFreeform, PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
}

/// The smooth surface of the form. The surface without a change of the cage follows the same rule as
/// the surface with one, thus the first change does not move the other parts of the body (#4405).
fn subdivided_form(
    form: &ResolvedFreeform,
    edits: Option<&FreeformCageEdits>,
) -> Result<SurfacingOperation, String> {
    let mut cage = form_cage(form)?;
    if let Some(edits) = edits {
        apply_cage_offsets(&mut cage.vertices, edits);
        let creases = edits.edge_creases.iter();
        let creases = creases.map(|(&[a, b], &sharpness)| (canonical_edge(a, b), sharpness));
        cage.edge_creases.extend(creases);
    }
    let level = form_level(&cage, edits);
    Ok(cage_operation(cage, level))
}

/// How often the cage is divided before each of its faces becomes a patch. Beside a corner where
/// other than four faces meet, a patch is only near the surface, and the first division makes that
/// area smaller. Without such a corner it would only make four faces from each one.
fn form_level(cage: &SubdCage, edits: Option<&FreeformCageEdits>) -> usize {
    match edits.map_or(1, |edits| edits.level.clamp(1, 3)) {
        1 if cage.has_exact_patches() => 0,
        level => level as usize,
    }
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

#[cfg(test)]
#[path = "freeform_evaluation_tests.rs"]
mod tests;
