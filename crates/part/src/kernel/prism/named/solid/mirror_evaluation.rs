// SPDX-License-Identifier: GPL-2.0-only
//! Real B-rep evaluation for Part Pattern Mirror (feature mirror & solid/surface mirror, #3918).
#[path = "mirror_helpers.rs"]
mod helpers;

use self::helpers::{
    build_reflected_draft, build_reflected_hole, find_reflected_blend_edges, mirror_failure,
    mirror_transform,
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
        let topo = if input.remove_original {
            solid.mirror_preserving_surface_topology(spec)
        } else if input.operation == MirrorSolidOperation::Join {
            solid.mirror_join_surface_topology(spec)
        } else {
            return self.mirror_new_surface(feature, solid, output_index, transform);
        };
        let topology = topo.map_err(|c| mirror_failure(feature, c))?;
        self.finalize_preserving_mirror(solid, topology)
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
        self.verify_and_return(solid, result)
    }

    pub(super) fn evaluate_named_mirror_feature(
        &mut self,
        f: FeatureId,
        b: &NamedSolid,
        input: ResolvedMirrorFeature<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        use ResolvedMirrorFeatureKind as K;
        let (p, m) = (input.plane, input.compute_method);
        match input.target {
            K::Emboss { source, emboss } => {
                self.evaluate_mirror_emboss(f, b, source, emboss, (p, m))
            }
            K::Surfacing { source } => self.evaluate_mirror_surfacing(f, b, source, p),
            other => self.evaluate_mirror_dressup(f, b, other, (p, m)),
        }
    }

    fn evaluate_mirror_dressup(
        &mut self,
        f: FeatureId,
        b: &NamedSolid,
        target: ResolvedMirrorFeatureKind<'_>,
        (p, m): (ResolvedMirrorPlane, MirrorComputeMethod),
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        use ResolvedMirrorFeatureKind as K;
        match target {
            K::Chamfer { source, chamfer } => {
                self.evaluate_mirror_chamfer(f, b, source, &chamfer, p, m)
            }
            K::Fillet { source, fillet } => {
                self.evaluate_mirror_fillet(f, b, source, &fillet, p, m)
            }
            K::Draft { source, draft } => self.evaluate_mirror_draft(f, b, source, &draft, p, m),
            K::Hole { face, hole } => self.evaluate_mirror_hole(f, b, face, &hole, p, m),
            _ => unreachable!(),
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
        (plane, method): (ResolvedMirrorPlane, MirrorComputeMethod),
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if method == MirrorComputeMethod::Adjust {
            return Err(mirror_failure(feature, ADJUST_FAILURE_MSG.into()));
        }
        let (parent, seed, op) =
            self.evaluate_emboss_seed(feature, body, source, emboss, ADJUST_FAILURE_MSG)?;
        let tool = self.mirror_emboss_tool(feature, source, &seed, plane)?;
        self.apply_boolean_pattern_tools(feature, body, &parent, vec![tool], op, "mirror emboss")
    }

    fn mirror_emboss_tool(
        &self,
        feature: FeatureId,
        source: FeatureId,
        seed: &NamedPrismSnapshot,
        plane: ResolvedMirrorPlane,
    ) -> Result<blend::extrusion_boolean::BooleanTool, PartFeatureFailure<EvaluationFailure>> {
        let fail = |cause: String| mirror_failure(feature, cause);
        let ids = [source.0, 1];
        let marker =
            SemanticReferenceName::new(self.document, feature.0, 4, "mirror", "occurrence", &ids)
                .and_then(|n| n.encode())
                .map_err(fail)?;
        let motion = crate::kernel::RigidMotion::Reflection {
            origin: plane.origin,
            normal: plane.normal,
        };
        seed.transformed_boolean_tool(self.history, self.document, motion, &marker)
            .map_err(fail)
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
        let edges = self.reflected_blend_edges(feature, body, source, plane, chamfer.distance)?;
        if !edges.is_empty() {
            return self.evaluate_named_chamfer_v2(feature, body, &edges, chamfer.clone());
        }
        self.mirror_empty_blend_fallback(feature, body, compute_method)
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
        let edges = self.reflected_blend_edges(feature, body, source, plane, fillet.radius)?;
        if !edges.is_empty() {
            return self.evaluate_named_fillet_v2(feature, body, &edges, fillet.clone());
        }
        self.mirror_empty_blend_fallback(feature, body, compute_method)
    }

    fn reflected_blend_edges(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        source: FeatureId,
        plane: ResolvedMirrorPlane,
        size: f64,
    ) -> Result<Vec<Vec<u8>>, PartFeatureFailure<EvaluationFailure>> {
        find_reflected_blend_edges(body, self.history, self.document, source, plane, size)
            .map_err(|cause| mirror_failure(feature, cause))
    }

    fn mirror_empty_blend_fallback(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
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

    fn evaluate_mirror_hole(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        face: &[u8],
        hole: &crate::feature::hole::ResolvedHole,
        plane: ResolvedMirrorPlane,
        compute_method: MirrorComputeMethod,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let reflected =
            build_reflected_hole(body, (self.history, self.document), face, hole, plane)
                .map_err(|cause| mirror_failure(feature, cause))?;
        if let Some((target_face, mirrored_hole)) = reflected {
            return self.evaluate_named_hole(feature, body, &target_face, mirrored_hole);
        }
        self.mirror_empty_blend_fallback(feature, body, compute_method)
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
