// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Mirror (feature mirror & solid/surface mirror, #3918).
#[path = "mirror_helpers.rs"]
mod helpers;

use self::helpers::{
    build_reflected_draft, find_reflected_blend_edges, mirror_failure, mirror_transform,
};
use super::*;
use crate::{
    feature::{
        FeatureId,
        mirror::{
            MirrorComputeMethod, MirrorSolidOperation, ResolvedMirrorFeature,
            ResolvedMirrorFeatureKind, ResolvedMirrorPlane, ResolvedMirrorSolid,
        },
    },
    identity::SemanticReferenceName,
};

const ADJUST_FAILURE_MSG: &str =
    "Edit Mirror Pattern Failure: one or more feature occurrences failed to execute.";

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_mirror_solid(
        &mut self,
        feature: FeatureId,
        solids: &[&NamedSolid],
        surfaces: &[&NamedSolid],
        input: ResolvedMirrorSolid,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        require_mirror_targets(feature, solids)?;
        let transform = mirror_transform(input.plane).map_err(|e| mirror_failure(feature, e))?;
        let mut outputs = self.mirror_primary_bodies(feature, solids, transform, input)?;
        let offset = mirror_surface_offset(solids);
        outputs.extend(self.mirror_included_surfaces(feature, surfaces, offset, transform)?);
        Ok(outputs)
    }

    fn mirror_primary_bodies(
        &mut self,
        feature: FeatureId,
        solids: &[&NamedSolid],
        transform: martensite_tkmath::gp::Transform3,
        input: ResolvedMirrorSolid,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let mut outputs = Vec::with_capacity(solids.len());
        for (idx, solid) in solids.iter().enumerate() {
            let ordinal = (idx + 1) as u64;
            outputs.push(self.mirror_primary_body(feature, solid, ordinal, transform, input)?);
        }
        Ok(outputs)
    }

    fn mirror_primary_body(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
        input: ResolvedMirrorSolid,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if solid.is_surface() {
            return self.mirror_primary_surface(feature, solid, output_index, transform, input);
        }
        if input.remove_original {
            return self.mirror_replace_solid(feature, solid, input.plane);
        }
        if input.operation == MirrorSolidOperation::Join {
            return self.mirror_join_solid(feature, solid, output_index, transform);
        }
        self.mirror_new_solid(feature, solid, output_index, transform)
    }

    fn mirror_spec(
        &self,
        feature: FeatureId,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
    ) -> MirrorTopologySpec<'_> {
        MirrorTopologySpec {
            history: self.history,
            document: self.document,
            feature,
            output_index,
            transform,
        }
    }

    fn mirror_primary_surface(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
        input: ResolvedMirrorSolid,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let spec = self.mirror_spec(feature, output_index, transform);
        if input.remove_original {
            let topology = solid
                .mirror_preserving_surface_topology(spec)
                .map_err(|cause| mirror_failure(feature, cause))?;
            return self.finalize_preserving_mirror(solid, topology);
        }
        if input.operation == MirrorSolidOperation::Join {
            let topology = solid
                .mirror_join_surface_topology(spec)
                .map_err(|cause| mirror_failure(feature, cause))?;
            return self.finalize_preserving_mirror(solid, topology);
        }
        self.mirror_new_surface(feature, solid, output_index, transform)
    }

    fn mirror_new_surface(
        &self,
        feature: FeatureId,
        solid: &NamedSolid,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let spec = self.mirror_spec(feature, output_index, transform);
        let topology = solid
            .mirror_new_surface_topology(spec)
            .map_err(|cause| mirror_failure(feature, cause))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn mirror_replace_solid(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        plane: ResolvedMirrorPlane,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let motion = crate::kernel::RigidMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        };
        let candidate = solid
            .rigid_candidate(self.history, self.document, &[motion])
            .map_err(|cause| mirror_failure(feature, cause))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.finalize_preserving_mirror(solid, named)
    }

    fn mirror_join_solid(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let spec = self.mirror_spec(feature, output_index, transform);
        let topology = solid
            .mirror_join_topology(spec)
            .map_err(|cause| mirror_failure(feature, cause))?;
        self.finalize_preserving_mirror(solid, topology)
    }

    fn mirror_new_solid(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        output_index: u64,
        transform: martensite_tkmath::gp::Transform3,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let spec = self.mirror_spec(feature, output_index, transform);
        let topology = solid
            .mirror_new_solid_topology(spec)
            .map_err(|cause| mirror_failure(feature, cause))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn mirror_included_surfaces(
        &mut self,
        feature: FeatureId,
        surfaces: &[&NamedSolid],
        offset: u64,
        transform: martensite_tkmath::gp::Transform3,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let mut outputs = Vec::with_capacity(surfaces.len());
        for (idx, surface) in surfaces.iter().enumerate() {
            let named =
                self.mirror_new_surface(feature, surface, offset + idx as u64, transform)?;
            outputs.push(named);
        }
        Ok(outputs)
    }

    fn finalize_preserving_mirror(
        &self,
        solid: &NamedSolid,
        topology: BlendNamedTopology,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let result = NamedSolid::Derived(Box::new(topology));
        self.verify_result_lineage(solid, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }

    pub(super) fn evaluate_named_mirror_feature(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedMirrorFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        use ResolvedMirrorFeatureKind as K;
        let (p, m) = (input.plane, input.compute_method);
        match input.target {
            K::Emboss { source, emboss } => {
                self.evaluate_mirror_emboss(feature, body, source, emboss, p, m)
            }
            K::Chamfer {
                source, chamfer, ..
            } => self.evaluate_mirror_chamfer(feature, body, source, &chamfer, p, m),
            K::Fillet { source, fillet, .. } => {
                self.evaluate_mirror_fillet(feature, body, source, &fillet, p, m)
            }
            K::Draft { source, draft } => {
                self.evaluate_mirror_draft(feature, body, source, &draft, p, m)
            }
            K::Surfacing { source } => self.evaluate_mirror_surfacing(feature, body, source, p),
        }
    }

    fn evaluate_mirror_surfacing(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        plane: ResolvedMirrorPlane,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let transform = mirror_transform(plane).map_err(|cause| mirror_failure(feature, cause))?;
        self.mirror_new_surface(feature, body, source.0, transform)
    }

    fn evaluate_mirror_emboss(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        emboss: crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
        plane: ResolvedMirrorPlane,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| mirror_failure(feature, cause);
        if compute_method == MirrorComputeMethod::Adjust {
            return Err(failure(ADJUST_FAILURE_MSG.into()));
        }
        let (body_parent, seed, operation) =
            self.evaluate_emboss_seed(feature, body, source, emboss, ADJUST_FAILURE_MSG)?;
        let marker = SemanticReferenceName::new(
            self.document,
            feature.0,
            4,
            "mirror",
            "occurrence",
            &[source.0, 1],
        )
        .and_then(|name| name.encode())
        .map_err(failure)?;
        let tool = seed
            .transformed_boolean_tool(
                self.history,
                self.document,
                crate::kernel::RigidMotion::Reflection {
                    origin: plane.origin,
                    normal: plane.normal,
                },
                &marker,
            )
            .map_err(failure)?;
        self.apply_boolean_pattern_tools(
            feature,
            body,
            &body_parent,
            vec![tool],
            operation,
            "mirror emboss",
        )
    }

    fn evaluate_mirror_chamfer(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        chamfer: &crate::feature::chamfer_options::ResolvedChamfer,
        plane: ResolvedMirrorPlane,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let mirrored_edges = find_reflected_blend_edges(
            body,
            self.history,
            self.document,
            source,
            plane,
            chamfer.distance,
        )
        .map_err(|cause| mirror_failure(feature, cause))?;
        if !mirrored_edges.is_empty() {
            return self.evaluate_named_chamfer_v2(feature, body, &mirrored_edges, chamfer.clone());
        }
        if compute_method == MirrorComputeMethod::Adjust {
            return Err(mirror_failure(feature, ADJUST_FAILURE_MSG.into()));
        }
        self.preserve_body_identity(feature, body)
    }

    fn evaluate_mirror_fillet(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        fillet: &crate::feature::fillet_options::ResolvedFillet,
        plane: ResolvedMirrorPlane,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let mirrored_edges = find_reflected_blend_edges(
            body,
            self.history,
            self.document,
            source,
            plane,
            fillet.radius,
        )
        .map_err(|cause| mirror_failure(feature, cause))?;
        if !mirrored_edges.is_empty() {
            return self.evaluate_named_fillet_v2(feature, body, &mirrored_edges, fillet.clone());
        }
        if compute_method == MirrorComputeMethod::Adjust {
            return Err(mirror_failure(feature, ADJUST_FAILURE_MSG.into()));
        }
        self.preserve_body_identity(feature, body)
    }

    fn evaluate_mirror_draft(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        draft: &crate::feature::draft::ResolvedDraft,
        plane: ResolvedMirrorPlane,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let reflected =
            build_reflected_draft(body, self.history, self.document, source, draft, plane)
                .map_err(|cause| mirror_failure(feature, cause))?;
        if let Some(mirrored_draft) = reflected {
            return self.evaluate_named_draft(feature, body, mirrored_draft);
        }
        if compute_method == MirrorComputeMethod::Adjust {
            return Err(mirror_failure(feature, ADJUST_FAILURE_MSG.into()));
        }
        self.preserve_body_identity(feature, body)
    }
}

fn require_mirror_targets(
    feature: FeatureId,
    solids: &[&NamedSolid],
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    if solids.is_empty() {
        return Err(mirror_failure(
            feature,
            "solid mirror: expected at least one target body".into(),
        ));
    }
    Ok(())
}

fn mirror_surface_offset(solids: &[&NamedSolid]) -> u64 {
    if solids.iter().any(|s| s.is_surface()) {
        (solids.len() + 1) as u64
    } else {
        1
    }
}
