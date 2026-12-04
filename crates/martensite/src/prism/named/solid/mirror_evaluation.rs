// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Mirror (feature mirror & solid/surface mirror, #3918).
#[path = "mirror_helpers.rs"]
mod helpers;

use self::helpers::{
    body_resolution, build_reflected_draft, find_reflected_blend_edges, fuse_shapes,
    mirror_failure, mirror_transform, reflect_solid_shape, reflect_surface_shell,
};
use super::*;
use oblikovati_model::{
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
        solid: &NamedSolid,
        surfaces: &[&NamedSolid],
        input: ResolvedMirrorSolid,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let failure = |cause: String| mirror_failure(feature, cause);
        let transform = mirror_transform(input.plane).map_err(failure)?;
        let resolution = body_resolution(solid);
        let source_shape = solid
            .native_shape(self.history, self.document)
            .map_err(failure)?;

        let primary_output = if solid.is_surface() {
            let reflected_shell =
                reflect_surface_shell(source_shape, transform).map_err(failure)?;
            if input.remove_original {
                let primary_body = solid
                    .body_reference_key(self.history, self.document)
                    .map_err(PartFeatureFailure::BodyReference)?
                    .to_vec();
                let deleted = solid
                    .prior_non_body_keys(self.history, self.document, &primary_body)
                    .map_err(failure)?;
                let topology = BlendNamedTopology::from_trimmed_shell_preserving_body(
                    self.history,
                    self.document,
                    feature,
                    primary_body,
                    deleted,
                    reflected_shell,
                    resolution,
                )
                .map_err(failure)?;
                let result = NamedSolid::Derived(Box::new(topology));
                self.verify_result_lineage(solid, &result)
                    .map_err(PartFeatureFailure::BodyReference)?;
                result
            } else {
                let topology = BlendNamedTopology::from_mirror_shell(
                    self.history,
                    self.document,
                    feature,
                    1,
                    reflected_shell,
                    resolution,
                )
                .map_err(failure)?;
                NamedSolid::Derived(Box::new(topology))
            }
        } else {
            let reflected_solid = reflect_solid_shape(source_shape, transform).map_err(failure)?;
            if input.remove_original {
                let candidate = solid
                    .rigid_candidate(
                        self.history,
                        self.document,
                        &[crate::RigidMotion::Reflection {
                            origin: input.plane.origin,
                            normal: input.plane.normal,
                        }],
                    )
                    .map_err(failure)?;
                let named = candidate
                    .name_topology(self.history, self.document, feature)
                    .map_err(PartFeatureFailure::BodyReference)?;
                let result = NamedSolid::Derived(Box::new(named));
                self.verify_result_lineage(solid, &result)
                    .map_err(PartFeatureFailure::BodyReference)?;
                result
            } else if input.operation == MirrorSolidOperation::Join {
                let fused = fuse_shapes(source_shape, &reflected_solid).map_err(failure)?;
                let primary_body = solid
                    .body_reference_key(self.history, self.document)
                    .map_err(PartFeatureFailure::BodyReference)?
                    .to_vec();
                let deleted = solid
                    .prior_non_body_keys(self.history, self.document, &primary_body)
                    .map_err(failure)?;
                let topology = BlendNamedTopology::from_derived_preserving_body(
                    self.history,
                    self.document,
                    feature,
                    primary_body,
                    deleted,
                    fused,
                    resolution,
                )
                .map_err(failure)?;
                let result = NamedSolid::Derived(Box::new(topology));
                self.verify_result_lineage(solid, &result)
                    .map_err(PartFeatureFailure::BodyReference)?;
                result
            } else {
                let topology = BlendNamedTopology::from_mirror_solid(
                    self.history,
                    self.document,
                    feature,
                    1,
                    reflected_solid,
                    resolution,
                )
                .map_err(failure)?;
                NamedSolid::Derived(Box::new(topology))
            }
        };

        let mut outputs = Vec::with_capacity(1 + surfaces.len());
        outputs.push(primary_output);
        let surface_id_offset = if solid.is_surface() { 2 } else { 1 };
        for (idx, surface) in surfaces.iter().enumerate() {
            let surf_shape = surface
                .native_shape(self.history, self.document)
                .map_err(failure)?;
            let reflected_shell = reflect_surface_shell(surf_shape, transform).map_err(failure)?;
            let surf_topology = BlendNamedTopology::from_mirror_shell(
                self.history,
                self.document,
                feature,
                (idx + surface_id_offset) as u64,
                reflected_shell,
                body_resolution(surface),
            )
            .map_err(failure)?;
            outputs.push(NamedSolid::Derived(Box::new(surf_topology)));
        }
        Ok(outputs)
    }

    pub(super) fn evaluate_named_mirror_feature(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedMirrorFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        match input.target {
            ResolvedMirrorFeatureKind::Emboss { source, emboss } => self.evaluate_mirror_emboss(
                feature,
                body,
                source,
                emboss,
                input.plane,
                input.compute_method,
            ),
            ResolvedMirrorFeatureKind::Chamfer {
                source, chamfer, ..
            } => self.evaluate_mirror_chamfer(
                feature,
                body,
                source,
                &chamfer,
                input.plane,
                input.compute_method,
            ),
            ResolvedMirrorFeatureKind::Fillet { source, fillet, .. } => self
                .evaluate_mirror_fillet(
                    feature,
                    body,
                    source,
                    &fillet,
                    input.plane,
                    input.compute_method,
                ),
            ResolvedMirrorFeatureKind::Draft { source, draft } => self.evaluate_mirror_draft(
                feature,
                body,
                source,
                &draft,
                input.plane,
                input.compute_method,
            ),
            ResolvedMirrorFeatureKind::Surfacing { source } => {
                let failure = |cause: String| mirror_failure(feature, cause);
                let transform = mirror_transform(input.plane).map_err(failure)?;
                let source_shape = body
                    .native_shape(self.history, self.document)
                    .map_err(failure)?;
                let reflected_shell =
                    reflect_surface_shell(source_shape, transform).map_err(failure)?;
                let topology = BlendNamedTopology::from_mirror_shell(
                    self.history,
                    self.document,
                    feature,
                    source.0,
                    reflected_shell,
                    body_resolution(body),
                )
                .map_err(failure)?;
                Ok(NamedSolid::Derived(Box::new(topology)))
            }
        }
    }

    fn evaluate_mirror_emboss(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        emboss: oblikovati_model::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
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
                crate::RigidMotion::Reflection {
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
        chamfer: &oblikovati_model::feature::chamfer_options::ResolvedChamfer,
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
        fillet: &oblikovati_model::feature::fillet_options::ResolvedFillet,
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
        draft: &oblikovati_model::feature::draft::ResolvedDraft,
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
