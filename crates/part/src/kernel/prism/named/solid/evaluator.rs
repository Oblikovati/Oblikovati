// SPDX-License-Identifier: GPL-2.0-only
//! Bind ordered Part replay to the certified solid adapter.
use super::*;
use crate::kernel::{EvaluationEntity, EvaluationFailureKind, EvaluationPhase};
use crate::{
    feature::{
        part::{
            PartBlendKind, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureProgramError,
        },
        sketch_prism::PrismBoolean,
        work_axis::WorkAxisLine,
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
};

macro_rules! delegate_named_body_eval {
    (@create $($method:ident($input:ty) => $target:ident;)+) => {
        $(
            fn $method(
                &mut self,
                feature: FeatureId,
                input: $input,
            ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
                self.$target(feature, input)
            }
        )+
    };
    ($($method:ident($input:ty) => $target:ident;)+) => {
        $(
            fn $method(
                &mut self,
                feature: FeatureId,
                body: &NamedSolid,
                input: $input,
            ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
                self.$target(feature, body, input)
            }
        )+
    };
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Replay a private candidate, recomputing sketches that depend on Part datums.
    /// Example: `evaluator.evaluate_private_candidate(candidate)?`.
    pub fn evaluate_private_candidate<S: crate::eval_source::PartEvalSource + ?Sized>(
        &mut self,
        candidate: &S,
    ) -> Result<PartFeatureEvaluation<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        let candidate = candidate.to_part_eval_snapshot();
        if candidate.sketches.requires_part_dependency_recompute() {
            candidate
                .recompute_part_with_sketches(self, Default::default())
                .map(|(part, _)| part)
        } else {
            candidate.evaluate_part_features(self)
        }
    }
}

impl PartFeatureEvaluator for CertifiedNamedSolidEvaluator<'_> {
    type Body = NamedSolid;
    type Failure = EvaluationFailure;
    fn verify_body_reference(&self, body: &NamedSolid, key: &[u8]) -> Result<(), String> {
        match body {
            NamedSolid::Prism(body) => self.diagnostic.verify_body_reference(body, key),
            NamedSolid::Derived(body) => body
                .contains(self.history, self.document, key, 4)
                .map(|_| ()),
        }
    }
    fn resolve_planar_face(&self, body: &NamedSolid, key: &[u8]) -> Result<SketchPlane, String> {
        match body {
            NamedSolid::Prism(body) => self.diagnostic.resolve_planar_face(body, key),
            NamedSolid::Derived(body) => body.face_plane(self.history, self.document, key),
        }
    }
    fn resolve_frame_origin(&self, body: &NamedSolid, key: &[u8]) -> Result<[f64; 3], String> {
        body.frame_origin(self.history, self.document, key)
    }
    fn resolve_topology_point(&self, body: &NamedSolid, key: &[u8]) -> Result<[f64; 3], String> {
        body.resolve_topology_point(self.history, self.document, key)
    }
    fn resolve_straight_edge(&self, body: &NamedSolid, key: &[u8]) -> Result<WorkAxisLine, String> {
        body.resolve_straight_edge(self.history, self.document, key)
    }
    fn resolve_torus_midplane(&self, body: &NamedSolid, key: &[u8]) -> Result<SketchPlane, String> {
        body.resolve_torus_midplane(self.history, self.document, key)
    }
    fn resolve_tangent_plane_through_point(
        &self,
        body: &NamedSolid,
        k: &[u8],
        p: [f64; 3],
    ) -> Result<SketchPlane, String> {
        body.resolve_tangent_plane_through_point(self.history, self.document, k, p)
    }
    fn resolve_tangent_plane_through_line(
        &self,
        body: &NamedSolid,
        k: &[u8],
        l: WorkAxisLine,
    ) -> Result<SketchPlane, String> {
        body.resolve_tangent_plane_through_line(self.history, self.document, k, l)
    }
    fn resolve_tangent_plane_parallel(
        &self,
        body: &NamedSolid,
        k: &[u8],
        p: SketchPlane,
    ) -> Result<SketchPlane, String> {
        body.resolve_tangent_plane_parallel(self.history, self.document, k, p)
    }
    fn evaluate_loft(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_loft::ResolvedSketchLoft,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_loft(feature, input)
    }
    fn evaluate_revolve(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_revolve(feature, input)
    }
    fn evaluate_revolve_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
        operation: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let NamedSolid::Derived(tool) = self.evaluate_revolve(feature, input)? else {
            return Err(PartFeatureFailure::Unsupported(
                "revolve Boolean: expected a named Revolve tool".into(),
            ));
        };
        self.apply_derived_tool_boolean(feature, body, &tool, operation, "revolve")
    }
    fn evaluate_coil(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(prism) = &self.prism else {
            return Err(PartFeatureFailure::Unsupported(
                "coil: expected an explicit model resolution policy".into(),
            ));
        };
        let sketch_id = input.sketch.sketch.id().0;
        let policy = prism.resolution_policy();
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let candidate = crate::kernel::coil::build_coil(input, policy).map_err(failure)?;
        let topology = BlendNamedTopology::from_coil(
            self.history,
            self.document,
            feature,
            sketch_id,
            candidate,
        )
        .map_err(|cause| {
            failure(EvaluationPhase::Naming.refused(
                EvaluationFailureKind::InvalidReference,
                EvaluationEntity::Body,
                format!("coil topology: {cause}"),
            ))
        })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }
    fn evaluate_coil_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
        operation: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let NamedSolid::Derived(tool) = self.evaluate_coil(feature, input)? else {
            return Err(PartFeatureFailure::Unsupported(
                "coil Boolean: expected a named Coil tool".into(),
            ));
        };
        self.apply_derived_tool_boolean(feature, body, &tool, operation, "coil")
    }
    fn evaluate_sweep(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let Some(prism) = &self.prism else {
            return Err(PartFeatureFailure::Unsupported(
                "sweep: expected an explicit model resolution policy".into(),
            ));
        };
        let sources = [input.profile.sketch.id().0, input.path.sketch_id().0];
        let policy = prism.resolution_policy();
        let failure =
            |error: EvaluationFailure| PartFeatureFailure::Kernel(error.for_feature(feature));
        let topology = if input.surface {
            let candidate = crate::kernel::sweep::build_surface_sweep(input, policy).map_err(failure)?;
            BlendNamedTopology::from_surface_sweep(
                self.history,
                self.document,
                feature,
                sources,
                candidate,
            )
        } else {
            let candidate = crate::kernel::sweep::build_sweep(input, policy).map_err(failure)?;
            BlendNamedTopology::from_sweep(self.history, self.document, feature, sources, candidate)
        }
        .map_err(|cause| {
            PartFeatureFailure::Kernel(
                crate::kernel::EvaluationPhase::Naming
                    .refused(
                        crate::kernel::EvaluationFailureKind::InvalidReference,
                        crate::kernel::EvaluationEntity::Body,
                        format!("sweep topology: {cause}"),
                    )
                    .for_feature(feature),
            )
        })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }
    fn evaluate_sweep_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
        operation: crate::feature::sketch_prism::PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let NamedSolid::Derived(tool) = self.evaluate_sweep(feature, input)? else {
            return Err(PartFeatureFailure::Unsupported(
                "sweep Boolean: expected a named Sweep tool".into(),
            ));
        };
        self.evaluate_named_sweep_boolean(feature, body, &tool, operation)
    }
    fn evaluate_prism_outputs(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        if input.symmetric && input.taper_radians != 0.0 {
            return self.evaluate_symmetric_tapered_prism_outputs(feature, input);
        }
        let Some(prism) = &self.prism else {
            return Err(PartFeatureFailure::Unsupported(
                "extrusion outputs: expected an explicit model resolution policy".into(),
            ));
        };
        prism
            .evaluate_prism_outputs(feature, input)
            .map(|bodies| {
                bodies
                    .into_iter()
                    .map(|body| NamedSolid::Prism(Box::new(body)))
                    .collect()
            })
            .map_err(PartFeatureFailure::Kernel)
    }
    fn evaluate_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<NamedSolid, EvaluationFailure> {
        if input.symmetric && input.taper_radians != 0.0 {
            return self.evaluate_symmetric_tapered_prism(feature, input);
        }
        let body = match &mut self.prism {
            Some(prism) => prism.evaluate_prism(feature, input),
            None => self.diagnostic.evaluate_prism(feature, input),
        }?;
        Ok(NamedSolid::Prism(Box::new(body)))
    }
    fn prism_through_all_span(
        &self,
        body: &NamedSolid,
        plane: crate::sketch::SketchPlane,
        direction: crate::feature::sketch_prism::ThroughAllDirection,
    ) -> Result<(f64, f64), String> {
        self.named_prism_through_all_span(body, plane, direction)
    }
    fn verify_face_reference(&self, body: &NamedSolid, key: &[u8]) -> Result<(), String> {
        body.named_face_shape(self.history, self.document, key)
            .map(|_| ())
    }
    fn evaluate_prism_to_surface(
        &mut self,
        feature: FeatureId,
        target: Option<(
            &NamedSolid,
            crate::feature::sketch_prism::PrismBoolean,
        )>,
        input: ResolvedSketchPrism<'_>,
        bounds: crate::feature::sketch_prism::SurfaceExtrudeBounds<'_, NamedSolid>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_prism_to_surface(feature, target, input, bounds)
    }
    fn evaluate_prism_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchPrism<'_>,
        kind: crate::feature::sketch_prism::PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_prism_boolean(feature, body, input, kind)
    }
    delegate_named_body_eval!(evaluate_wrapped_cylinder_prism(crate::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>) => evaluate_named_wrapped_cylinder;);
    fn evaluate_extrusion_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[crate::feature::extrusion_pattern::PatternPrismSource<'_>],
        occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_extrusion_pattern(feature, body, sources, occurrences)
    }
    fn evaluate_mirror_solid(
        &mut self,
        feature: FeatureId,
        solid: &NamedSolid,
        surfaces: &[&NamedSolid],
        input: crate::feature::mirror::ResolvedMirrorSolid,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_mirror_solid(feature, solid, surfaces, input)
    }
    fn evaluate_feature_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[crate::feature::extrusion_pattern::PatternFeatureSource<'_>],
        occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
        boundary: Option<&crate::feature::extrusion_pattern::ResolvedPatternBoundary>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_feature_pattern(feature, body, sources, occurrences, boundary)
    }
    fn evaluate_blend(
        &mut self,
        kind: PartBlendKind,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_blend(kind, feature, body, edges, distance)
    }
    fn evaluate_fillet_v2(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        input: crate::feature::fillet_options::ResolvedFillet,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_fillet_v2(feature, body, edges, input)
    }
    fn evaluate_chamfer_v2(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        edges: &[Vec<u8>],
        input: crate::feature::chamfer_options::ResolvedChamfer,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_chamfer_v2(feature, body, edges, input)
    }
    fn evaluate_hole(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        face: &[u8],
        input: crate::feature::hole::ResolvedHole,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_hole(feature, body, face, input)
    }
    fn evaluate_slot(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        face: &[u8],
        input: crate::feature::slot::ResolvedSlot,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_slot(feature, body, face, input)
    }
    fn evaluate_combine(
        &mut self,
        feature: FeatureId,
        base: &NamedSolid,
        tools: &[&NamedSolid],
        input: crate::feature::combine::ResolvedCombine,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_combine(feature, base, tools, input)
    }
    fn evaluate_copy_object(
        &mut self,
        feature: FeatureId,
        sources: &[&NamedSolid],
        target: Option<&NamedSolid>,
        input: crate::feature::copy_object::ResolvedCopyObject,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_copy_object(feature, sources, target, input)
    }
    fn evaluate_replace_face(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        new_bodies: &[&NamedSolid],
        input: crate::feature::replace_face::ResolvedReplaceFace,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_replace_face(feature, body, new_bodies, input)
    }
    delegate_named_body_eval! {
        evaluate_move_body(&[crate::feature::move_body::ResolvedBodyMotion]) => evaluate_named_move_body;
        evaluate_draft(crate::feature::draft::ResolvedDraft) => evaluate_named_draft;
        evaluate_thread(crate::feature::thread::ResolvedThread) => evaluate_named_thread;
        evaluate_delete_face(crate::feature::delete_face::ResolvedDeleteFace) => evaluate_named_delete_face;
        evaluate_mirror_feature(crate::feature::mirror::ResolvedMirrorFeature<'_>) => evaluate_named_mirror_feature;
        evaluate_circular_pattern_feature(crate::feature::circular_pattern::ResolvedCircularPatternFeature<'_>) => evaluate_named_circular_pattern_feature;
        evaluate_thicken_offset(crate::feature::thicken_offset::ResolvedThickenOffset) => evaluate_named_thicken_offset;
        evaluate_direct_edit(crate::feature::direct_edit::ResolvedDirectEdit) => evaluate_named_direct_edit;
        evaluate_mark(crate::feature::mark::ResolvedMark) => evaluate_named_mark;
        evaluate_finish(crate::feature::finish::ResolvedFinish) => evaluate_named_finish;
        evaluate_imate(crate::feature::imate::ResolvedIMate) => evaluate_named_imate;
        evaluate_extend_surface(crate::feature::extend_surface::ResolvedExtendSurface) => evaluate_named_extend_surface;
        evaluate_ruled_surface(crate::feature::ruled_surface::ResolvedRuledSurface) => evaluate_named_ruled_surface;
        evaluate_fit_mesh_face(crate::feature::fit_mesh_face::ResolvedFitMeshFace) => evaluate_named_fit_mesh_face;
        evaluate_sketch_driven_pattern(crate::feature::sketch_driven_pattern::ResolvedSketchDrivenPattern<'_>) => evaluate_named_sketch_driven_pattern;
        evaluate_bend_part(crate::feature::bend_part::ResolvedBendPart) => evaluate_named_bend_part;
        evaluate_repair_bodies(crate::feature::repair_bodies::ResolvedRepairBodies) => evaluate_named_repair_bodies;
        evaluate_unwrap(crate::feature::unwrap::ResolvedUnwrap<'_>) => evaluate_named_unwrap;
        evaluate_emboss(crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>) => evaluate_named_emboss;
        evaluate_rib(crate::feature::sketch_rib::ResolvedSketchRib<'_>) => evaluate_named_rib;
        evaluate_decal(crate::feature::sketch_decal::ResolvedSketchDecal<'_>) => evaluate_named_decal;
    }
    delegate_named_body_eval! {
        @create
        evaluate_derived_part(crate::feature::derived_part::ResolvedDerivedPart) => evaluate_named_derived_part;
        evaluate_imported_model(crate::feature::imported_model::ResolvedImportedModel) => evaluate_named_imported_model;
        evaluate_boundary_patch(crate::feature::boundary_patch::ResolvedBoundaryPatch<'_>) => evaluate_named_boundary_patch;
        evaluate_freeform(crate::feature::freeform::ResolvedFreeform) => evaluate_named_freeform;
        evaluate_non_parametric_base(crate::feature::non_parametric_base::ResolvedNonParametricBase) => evaluate_named_non_parametric_base;
        evaluate_surfacing_feature(crate::feature::surfacing_feature::ResolvedSurfacingFeature) => evaluate_named_surfacing_feature;
    }
    fn evaluate_stitch(
        &mut self,
        feature: FeatureId,
        surfaces: &[&NamedSolid],
        input: crate::feature::stitch::ResolvedStitch,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_stitch(feature, surfaces, input)
    }
    fn evaluate_split(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: crate::feature::split::ResolvedSplit,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_split(feature, body, input)
    }
    fn evaluate_surface_trim(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        tool_body: Option<&NamedSolid>,
        input: crate::feature::surface_trim::ResolvedSurfaceTrim,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_surface_trim(feature, body, tool_body, input)
    }
    fn evaluate_sculpt(
        &mut self,
        feature: FeatureId,
        target: Option<&NamedSolid>,
        surfaces: &[&NamedSolid],
        input: crate::feature::sculpt::ResolvedSculpt,
    ) -> Result<Option<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_sculpt(feature, target, surfaces, input)
    }
    fn evaluate_shell(&mut self, f: FeatureId, b: &NamedSolid, openings: &[Vec<u8>], i: crate::feature::shell::ResolvedShell) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_shell(f, b, openings, i)
    }
    fn body_bounding_diagonal(&self, body: &NamedSolid) -> Result<f64, String> {
        self.named_body_bounding_diagonal(body)
    }
    fn body_face_count(&self, body: &NamedSolid) -> usize {
        body.face_reference_keys(self.history, self.document).map_or(0, |keys| keys.len())
    }
    fn evaluate_simplify_envelope(&mut self, f: FeatureId, b: &[&NamedSolid], o: u32, t: crate::feature::simplify::SimplifyEnvelopeType) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.evaluate_named_simplify_envelope(f, b, o, t)
    }
}
