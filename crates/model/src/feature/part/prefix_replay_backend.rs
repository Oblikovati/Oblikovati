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
    (@create $($method:ident: $input:ty),+ $(,)?) => {
        $(
            fn $method(
                &mut self,
                feature: FeatureId,
                input: $input,
            ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
                self.0.$method(feature, input).map(PrefixBody::Created)
            }
        )+
    };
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
    fn body_face_count(&self, body: &Self::Body) -> usize {
        self.0.body_face_count(body.get())
    }
    fn body_facet_count(&self, body: &Self::Body) -> usize {
        self.0.body_facet_count(body.get())
    }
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
        evaluate_direct_edit: crate::feature::direct_edit::ResolvedDirectEdit,
        evaluate_mark: crate::feature::mark::ResolvedMark,
        evaluate_finish: crate::feature::finish::ResolvedFinish,
        evaluate_imate: crate::feature::imate::ResolvedIMate,
        evaluate_extend_surface: crate::feature::extend_surface::ResolvedExtendSurface,
        evaluate_repair_bodies: crate::feature::repair_bodies::ResolvedRepairBodies,
        evaluate_ruled_surface: crate::feature::ruled_surface::ResolvedRuledSurface,
        evaluate_fit_mesh_face: crate::feature::fit_mesh_face::ResolvedFitMeshFace,
        evaluate_bend_part: crate::feature::bend_part::ResolvedBendPart,
        evaluate_mirror_feature: crate::feature::mirror::ResolvedMirrorFeature<'_>,
        evaluate_circular_pattern_feature:
            crate::feature::circular_pattern::ResolvedCircularPatternFeature<'_>,
        evaluate_unwrap: crate::feature::unwrap::ResolvedUnwrap<'_>,
        evaluate_emboss: crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>,
        evaluate_rib: crate::feature::sketch_rib::ResolvedSketchRib<'_>,
        evaluate_decal: crate::feature::sketch_decal::ResolvedSketchDecal<'_>,
        evaluate_sketch_driven_pattern:
            crate::feature::sketch_driven_pattern::ResolvedSketchDrivenPattern<'_>,
    );
    forward_body_eval!(@create
        evaluate_loft: crate::feature::sketch_loft::ResolvedSketchLoft,
        evaluate_revolve: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
        evaluate_coil: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
        evaluate_derived_part: crate::feature::derived_part::ResolvedDerivedPart,
        evaluate_imported_model: crate::feature::imported_model::ResolvedImportedModel,
        evaluate_non_parametric_base: crate::feature::non_parametric_base::ResolvedNonParametricBase,
        evaluate_surfacing_feature: crate::feature::surfacing_feature::ResolvedSurfacingFeature,
        evaluate_sweep: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
        evaluate_boundary_patch: crate::feature::boundary_patch::ResolvedBoundaryPatch<'_>,
    );

    fn evaluate_freeform(
        &mut self,
        feature: FeatureId,
        input: crate::feature::freeform::ResolvedFreeform,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.0
            .evaluate_freeform(feature, input)
            .map(PrefixBody::Created)
    }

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
    fn evaluate_sculpt(
        &mut self,
        feature: FeatureId,
        target: Option<&Self::Body>,
        surfaces: &[&Self::Body],
        input: crate::feature::sculpt::ResolvedSculpt,
    ) -> Result<Option<Self::Body>, PartFeatureFailure<Self::Failure>> {
        let refs: Vec<&Backend::Body> = surfaces.iter().map(|s| s.get()).collect();
        self.0
            .evaluate_sculpt(feature, target.map(PrefixBody::get), &refs, input)
            .map(|opt| opt.map(PrefixBody::Created))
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
    fn verify_face_reference(&self, body: &Self::Body, key: &[u8]) -> Result<(), String> {
        self.0.verify_face_reference(body.get(), key)
    }
    fn evaluate_prism_to_surface(
        &mut self,
        feature: FeatureId,
        target: Option<(&Self::Body, crate::feature::sketch_prism::PrismBoolean)>,
        input: ResolvedSketchPrism<'_>,
        bounds: crate::feature::sketch_prism::SurfaceExtrudeBounds<'_, Self::Body>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        use crate::feature::sketch_prism::{SurfaceExtrudeBound, SurfaceExtrudeBounds};
        fn map_bound<'a, Body>(
            bound: SurfaceExtrudeBound<'a, PrefixBody<'_, Body>>,
        ) -> SurfaceExtrudeBound<'a, Body> {
            match bound {
                SurfaceExtrudeBound::Face(body, key) => SurfaceExtrudeBound::Face(body.get(), key),
                SurfaceExtrudeBound::OffsetFace {
                    body,
                    key,
                    translation,
                    offset,
                    reverse_offset,
                } => SurfaceExtrudeBound::OffsetFace {
                    body: body.get(),
                    key,
                    translation,
                    offset,
                    reverse_offset,
                },
                SurfaceExtrudeBound::Plane(origin, normal) => {
                    SurfaceExtrudeBound::Plane(origin, normal)
                }
                SurfaceExtrudeBound::UpToNext(body) => SurfaceExtrudeBound::UpToNext(body.get()),
                SurfaceExtrudeBound::UpToBody(body) => SurfaceExtrudeBound::UpToBody(body.get()),
                SurfaceExtrudeBound::ThroughAll(body) => {
                    SurfaceExtrudeBound::ThroughAll(body.get())
                }
            }
        }
        let mapped = SurfaceExtrudeBounds {
            from: bounds.from.map(map_bound),
            to: bounds.to.map(map_bound),
            direction: bounds.direction,
            directional: bounds.directional,
        };
        self.0
            .evaluate_prism_to_surface(
                feature,
                target.map(|(body, op)| (body.get(), op)),
                input,
                mapped,
            )
            .map(PrefixBody::Created)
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
    forward_body_eval!(evaluate_wrapped_cylinder_prism: crate::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>);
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
    fn body_bounding_diagonal(&self, body: &Self::Body) -> Result<f64, String> {
        self.0.body_bounding_diagonal(body.get())
    }
    fn evaluate_simplify_envelope(
        &mut self,
        feature: FeatureId,
        bodies: &[&Self::Body],
        output_index: u32,
        envelope_type: crate::feature::simplify::SimplifyEnvelopeType,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        let inner: Vec<_> = bodies.iter().map(|body| body.get()).collect();
        self.0
            .evaluate_simplify_envelope(feature, &inner, output_index, envelope_type)
            .map(PrefixBody::Created)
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
