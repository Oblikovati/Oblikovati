// SPDX-License-Identifier: GPL-2.0-only
//! Prefix-borrowing evaluator wrapper for candidate tail replays.
use super::{PartBlendKind, PartFeatureEvaluator, PartFeatureFailure};
use crate::feature::{
    FeatureId,
    sketch_prism::{PrismBoolean, ResolvedSketchPrism},
};

pub(super) enum PrefixBody<'a, Body> {
    Retained(&'a Body),
    Created(Body),
}
impl<Body> PrefixBody<'_, Body> {
    pub(super) fn get(&self) -> &Body {
        match self {
            Self::Retained(body) => body,
            Self::Created(body) => body,
        }
    }
}
pub(super) struct PrefixBackend<'backend, 'body, Backend>(
    pub(super) &'backend mut Backend,
    pub(super) std::marker::PhantomData<&'body ()>,
);

macro_rules! forward_body_eval {
    ($($method:ident: $input:ty),+ $(,)?) => {
        $(
            fn $method(
                &mut self,
                feature: FeatureId,
                body: &Self::Body,
                input: $input,
            ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
                self.0.$method(feature, body.get(), input).map(PrefixBody::Created)
            }
        )+
    };
}

impl<'a, Backend: PartFeatureEvaluator> PartFeatureEvaluator for PrefixBackend<'_, 'a, Backend>
where
    Backend::Body: 'a,
{
    type Body = PrefixBody<'a, Backend::Body>;
    type Failure = Backend::Failure;
    fn verify_body_reference(&self, body: &Self::Body, key: &[u8]) -> Result<(), String> {
        self.0.verify_body_reference(body.get(), key)
    }
    fn resolve_planar_face(
        &self,
        body: &Self::Body,
        key: &[u8],
    ) -> Result<crate::sketch::SketchPlane, String> {
        self.0.resolve_planar_face(body.get(), key)
    }
    fn resolve_topology_point(&self, body: &Self::Body, key: &[u8]) -> Result<[f64; 3], String> {
        self.0.resolve_topology_point(body.get(), key)
    }
    fn resolve_straight_edge(
        &self,
        body: &Self::Body,
        key: &[u8],
    ) -> Result<crate::feature::work_axis::WorkAxisLine, String> {
        self.0.resolve_straight_edge(body.get(), key)
    }
    fn resolve_torus_midplane(
        &self,
        body: &Self::Body,
        key: &[u8],
    ) -> Result<crate::sketch::SketchPlane, String> {
        self.0.resolve_torus_midplane(body.get(), key)
    }
    fn resolve_tangent_plane_through_point(
        &self,
        body: &Self::Body,
        face_key: &[u8],
        point: [f64; 3],
    ) -> Result<crate::sketch::SketchPlane, String> {
        self.0
            .resolve_tangent_plane_through_point(body.get(), face_key, point)
    }
    fn resolve_tangent_plane_through_line(
        &self,
        body: &Self::Body,
        face_key: &[u8],
        line: crate::feature::work_axis::WorkAxisLine,
    ) -> Result<crate::sketch::SketchPlane, String> {
        self.0
            .resolve_tangent_plane_through_line(body.get(), face_key, line)
    }
    fn resolve_tangent_plane_parallel(
        &self,
        body: &Self::Body,
        face_key: &[u8],
        plane: crate::sketch::SketchPlane,
    ) -> Result<crate::sketch::SketchPlane, String> {
        self.0
            .resolve_tangent_plane_parallel(body.get(), face_key, plane)
    }
    fn evaluate_blend(
        &mut self,
        kind: PartBlendKind,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_blend(kind, feature, body.get(), edges, distance)
            .map(PrefixBody::Created)
    }
    fn evaluate_fillet_v2(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        input: crate::feature::fillet_options::ResolvedFillet,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_fillet_v2(feature, body.get(), edges, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_chamfer_v2(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        input: crate::feature::chamfer_options::ResolvedChamfer,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_chamfer_v2(feature, body.get(), edges, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_move_body(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        motions: &[crate::feature::move_body::ResolvedBodyMotion],
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_move_body(feature, body.get(), motions)
            .map(PrefixBody::Created)
    }
    fn evaluate_hole(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        face: &[u8],
        input: crate::feature::hole::ResolvedHole,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_hole(feature, body.get(), face, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_slot(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        face: &[u8],
        input: crate::feature::slot::ResolvedSlot,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_slot(feature, body.get(), face, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_combine(
        &mut self,
        feature: FeatureId,
        base: &Self::Body,
        tools: &[&Self::Body],
        input: crate::feature::combine::ResolvedCombine,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = tools.iter().map(|tool| tool.get()).collect();
        self.0
            .evaluate_combine(feature, base.get(), &inner, input)
            .map(PrefixBody::Created)
    }
    forward_body_eval!(
        evaluate_draft: crate::feature::draft::ResolvedDraft,
        evaluate_thread: crate::feature::thread::ResolvedThread,
        evaluate_delete_face: crate::feature::delete_face::ResolvedDeleteFace,
        evaluate_thicken_offset: crate::feature::thicken_offset::ResolvedThickenOffset,
    );

    fn evaluate_replace_face(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        new_bodies: &[&Self::Body],
        input: crate::feature::replace_face::ResolvedReplaceFace,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = new_bodies.iter().map(|tool| tool.get()).collect();
        self.0
            .evaluate_replace_face(feature, body.get(), &inner, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_copy_object(
        &mut self,
        feature: FeatureId,
        sources: &[&Self::Body],
        target: Option<&Self::Body>,
        input: crate::feature::copy_object::ResolvedCopyObject,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = sources.iter().map(|body| body.get()).collect();
        self.0
            .evaluate_copy_object(feature, &inner, target.map(PrefixBody::get), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_stitch(
        &mut self,
        feature: FeatureId,
        surfaces: &[&Self::Body],
        input: crate::feature::stitch::ResolvedStitch,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = surfaces.iter().map(|body| body.get()).collect();
        self.0
            .evaluate_stitch(feature, &inner, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_direct_edit(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::direct_edit::ResolvedDirectEdit,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_direct_edit(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_split(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::split::ResolvedSplit,
    ) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_split(feature, body.get(), input)
            .map(|bodies| bodies.into_iter().map(PrefixBody::Created).collect())
    }
    forward_body_eval!(
        evaluate_mark: crate::feature::mark::ResolvedMark,
        evaluate_finish: crate::feature::finish::ResolvedFinish,
        evaluate_extend_surface: crate::feature::extend_surface::ResolvedExtendSurface,
        evaluate_ruled_surface: crate::feature::ruled_surface::ResolvedRuledSurface,
        evaluate_fit_mesh_face: crate::feature::fit_mesh_face::ResolvedFitMeshFace,
    );

    fn evaluate_surface_trim(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        tool_body: Option<&Self::Body>,
        input: crate::feature::surface_trim::ResolvedSurfaceTrim,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_surface_trim(feature, body.get(), tool_body.map(PrefixBody::get), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_shell(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        openings: &[Vec<u8>],
        input: crate::feature::shell::ResolvedShell,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_shell(feature, body.get(), openings, input)
            .map(PrefixBody::Created)
    }
    fn prism_through_all_span(
        &self,
        body: &Self::Body,
        plane: crate::sketch::SketchPlane,
        direction: crate::feature::sketch_prism::ThroughAllDirection,
    ) -> Result<(f64, f64), String> {
        self.0.prism_through_all_span(body.get(), plane, direction)
    }
    fn evaluate_prism_boolean(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: ResolvedSketchPrism<'_>,
        operation: crate::feature::sketch_prism::PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_prism_boolean(feature, body.get(), input, operation)
            .map(PrefixBody::Created)
    }
    fn evaluate_extrusion_pattern(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        sources: &[crate::feature::extrusion_pattern::PatternPrismSource<'_>],
        occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_extrusion_pattern(feature, body.get(), sources, occurrences)
            .map(PrefixBody::Created)
    }
    fn evaluate_mirror_solid(
        &mut self,
        feature: FeatureId,
        solid: &Self::Body,
        surfaces: &[&Self::Body],
        input: crate::feature::mirror::ResolvedMirrorSolid,
    ) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = surfaces.iter().map(|s| s.get()).collect();
        self.0
            .evaluate_mirror_solid(feature, solid.get(), &inner, input)
            .map(|bodies| bodies.into_iter().map(PrefixBody::Created).collect())
    }
    fn evaluate_mirror_feature(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::mirror::ResolvedMirrorFeature<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_mirror_feature(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_feature_pattern(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        sources: &[crate::feature::extrusion_pattern::PatternFeatureSource<'_>],
        occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
        boundary: Option<&crate::feature::extrusion_pattern::ResolvedPatternBoundary>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_feature_pattern(feature, body.get(), sources, occurrences, boundary)
            .map(PrefixBody::Created)
    }
    fn evaluate_circular_pattern_feature(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::circular_pattern::ResolvedCircularPatternFeature<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_circular_pattern_feature(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_loft(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_loft::ResolvedSketchLoft,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_loft(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_revolve(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_revolve(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_revolve_boolean(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
        operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_revolve_boolean(feature, body.get(), input, operation)
            .map(PrefixBody::Created)
    }
    fn evaluate_coil(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_coil(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_coil_boolean(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
        operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_coil_boolean(feature, body.get(), input, operation)
            .map(PrefixBody::Created)
    }
    fn evaluate_derived_part(
        &mut self,
        feature: FeatureId,
        input: crate::feature::derived_part::ResolvedDerivedPart,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_derived_part(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_imported_model(
        &mut self,
        feature: FeatureId,
        input: crate::feature::imported_model::ResolvedImportedModel,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_imported_model(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_unwrap(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::unwrap::ResolvedUnwrap<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_unwrap(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_emboss(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_emboss(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_rib(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_rib::ResolvedSketchRib<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_rib(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_decal(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_decal::ResolvedSketchDecal<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_decal(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_sketch_driven_pattern(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_driven_pattern::ResolvedSketchDrivenPattern<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_sketch_driven_pattern(feature, body.get(), input)
            .map(PrefixBody::Created)
    }
    fn evaluate_sweep(
        &mut self,
        feature: FeatureId,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_sweep(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_boundary_patch(
        &mut self,
        feature: FeatureId,
        input: crate::feature::boundary_patch::ResolvedBoundaryPatch<'_>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_boundary_patch(feature, input)
            .map(PrefixBody::Created)
    }
    fn evaluate_sweep_boolean(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
        operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_sweep_boolean(feature, body.get(), input, operation)
            .map(PrefixBody::Created)
    }
    fn evaluate_prism_outputs(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_prism_outputs(feature, input)
            .map(|bodies| bodies.into_iter().map(PrefixBody::Created).collect())
    }
    fn evaluate_prism(
        &mut self,
        feature: FeatureId,
        input: ResolvedSketchPrism<'_>,
    ) -> Result<Self::Body, Self::Failure> {
        self.0
            .evaluate_prism(feature, input)
            .map(PrefixBody::Created)
    }
}
