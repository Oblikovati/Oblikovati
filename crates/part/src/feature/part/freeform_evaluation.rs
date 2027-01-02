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
            FORM_TAG, ResolvedSurfacingFeature, SurfacingFeatureDefinition, SurfacingOperation,
            cage_operation, edited_cage, form_cage,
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
        let form = self.resolve_freeform_input(backend, definition)?;
        let edits = snapshot.freeform_cages.get(&feature.0);
        let surface = form_surface(&form, edits).map_err(PartFeatureFailure::BodyReference)?;
        let body = backend.evaluate_surfacing_feature(feature, surface)?;
        self.register_single_body(feature, body)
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

/// The surface of the form, with the name that the keys of its body have.
fn form_surface(
    form: &ResolvedFreeform,
    edits: Option<&FreeformCageEdits>,
) -> Result<ResolvedSurfacingFeature, String> {
    let op = subdivided_form(form, edits)?;
    let mut surface = SurfacingFeatureDefinition::new(op)?.resolve();
    surface.body_name = Some(FORM_TAG);
    Ok(surface)
}

/// The smooth surface of the form. The surface without a change of the cage follows the same rule as
/// the surface with one, thus the first change does not move the other parts of the body (#4405).
fn subdivided_form(
    form: &ResolvedFreeform,
    edits: Option<&FreeformCageEdits>,
) -> Result<SurfacingOperation, String> {
    let (cage, level) = edited_cage(form_cage(form)?, edits);
    Ok(cage_operation(cage, level))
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
