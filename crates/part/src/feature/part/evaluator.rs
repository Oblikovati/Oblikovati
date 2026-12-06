// SPDX-License-Identifier: GPL-2.0-only
//! Injected ordered part feature evaluation boundary.
use super::{PartBlendKind, PartFeatureFailure};
use crate::{
    feature::{
        FeatureId,
        sketch_prism::{PrismBoolean, ResolvedSketchPrism, SurfaceExtrudeBounds},
    },
    sketch::SketchPlane,
};
macro_rules! unsupported_body_eval {
    ($($(#[$meta:meta])* $method:ident($input:ty) => $msg:expr;)+) => {$(
        $(#[$meta])*
        fn $method(&mut self, _: FeatureId, _: &Self::Body, _: $input) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
            Err(PartFeatureFailure::Unsupported($msg.into()))
        }
    )+};
    (@create $($(#[$meta:meta])* $method:ident($input:ty) => $msg:expr;)+) => {$(
        $(#[$meta])*
        fn $method(&mut self, _: FeatureId, _: $input) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
            Err(PartFeatureFailure::Unsupported($msg.into()))
        }
    )+};
}

/// The model resolves current source inputs; the injected adapter owns kernel construction and validation.
pub trait PartFeatureEvaluator {
    type Body;
    type Failure;
    /// Construct a named shell or report a named decline; example: `backend.evaluate_shell(id, body, faces, input)`.
    fn evaluate_shell(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _faces: &[Vec<u8>],
        _input: crate::feature::shell::ResolvedShell,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "shell: expected an available named-face evaluator".into(),
        ))
    }
    /// Verify the complete body name before a body-set edit; example: `backend.verify_body_reference(body, key)?`.
    fn verify_body_reference(&self, body: &Self::Body, key: &[u8]) -> Result<(), String>;
    /// Resolve a current named planar face; example: `backend.resolve_planar_face(body, key)?`.
    fn resolve_planar_face(&self, body: &Self::Body, key: &[u8]) -> Result<SketchPlane, String>;
    /// Resolve a named vertex or circular edge center; example: `backend.resolve_frame_origin(body, key)?`.
    fn resolve_frame_origin(&self, _body: &Self::Body, key: &[u8]) -> Result<[f64; 3], String> {
        Err(format!(
            "frame origin {key:?}: expected an exact named vertex or circular-edge resolver"
        ))
    }
    /// Resolve a named B-rep vertex (kind 3) to exact model coordinates.
    fn resolve_topology_point(&self, _body: &Self::Body, key: &[u8]) -> Result<[f64; 3], String> {
        Err(format!(
            "vertex key {key:?}: expected an exact named vertex resolver"
        ))
    }
    /// Resolve a named straight B-rep edge (kind 2) to an analytic axis line.
    fn resolve_straight_edge(
        &self,
        _body: &Self::Body,
        key: &[u8],
    ) -> Result<crate::feature::work_axis::WorkAxisLine, String> {
        Err(format!(
            "edge key {key:?}: expected an exact straight-edge resolver"
        ))
    }
    /// Resolve a toroidal face (kind 1) to its analytic midplane.
    fn resolve_torus_midplane(
        &self,
        _body: &Self::Body,
        key: &[u8],
    ) -> Result<SketchPlane, String> {
        Err(format!(
            "torus face key {key:?}: expected an exact torus-midplane resolver"
        ))
    }
    /// Resolve a tangent plane to a curved face passing through a point.
    fn resolve_tangent_plane_through_point(
        &self,
        _body: &Self::Body,
        face_key: &[u8],
        _point: [f64; 3],
    ) -> Result<crate::sketch::SketchPlane, String> {
        Err(format!(
            "tangent face key {face_key:?}: expected an exact tangent-through-point resolver"
        ))
    }
    /// Resolve a tangent plane to a curved face passing through a straight line.
    fn resolve_tangent_plane_through_line(
        &self,
        _body: &Self::Body,
        face_key: &[u8],
        _line: crate::feature::work_axis::WorkAxisLine,
    ) -> Result<crate::sketch::SketchPlane, String> {
        Err(format!(
            "tangent face key {face_key:?}: expected an exact tangent-through-line resolver"
        ))
    }
    /// Resolve a tangent plane to a curved face parallel to a reference plane.
    fn resolve_tangent_plane_parallel(
        &self,
        _body: &Self::Body,
        face_key: &[u8],
        _plane: crate::sketch::SketchPlane,
    ) -> Result<crate::sketch::SketchPlane, String> {
        Err(format!(
            "tangent face key {face_key:?}: expected an exact tangent-parallel resolver"
        ))
    }
    /// Construct and validate one blend or return a named decline.
    /// Example: `backend.evaluate_blend(kind, feature, body, edges, distance)`.
    fn evaluate_blend(
        &mut self,
        kind: PartBlendKind,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        distance: f64,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>>;
    /// Construct and validate an extended v2 Fillet; defaults to `evaluate_blend` for constant radii.
    fn evaluate_fillet_v2(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        input: crate::feature::fillet_options::ResolvedFillet,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.evaluate_blend(PartBlendKind::Fillet, feature, body, edges, input.radius)
    }
    /// Construct and validate an extended v2 Chamfer; defaults to `evaluate_blend` for equal distance.
    fn evaluate_chamfer_v2(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        edges: &[Vec<u8>],
        input: crate::feature::chamfer_options::ResolvedChamfer,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        self.evaluate_blend(PartBlendKind::Chamfer, feature, body, edges, input.distance)
    }
    /// Transform a named body; example: `backend.evaluate_move_body(id, body, &motions)`.
    fn evaluate_move_body(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _motions: &[crate::feature::move_body::ResolvedBodyMotion],
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "move body: expected a named rigid-motion evaluator".into(),
        ))
    }
    /// Construct a named straight bore; example: `backend.evaluate_hole(id, body, face, input)`.
    fn evaluate_hole(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _face: &[u8],
        _input: crate::feature::hole::ResolvedHole,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "hole: expected an available named-face evaluator".into(),
        ))
    }
    /// Construct a named machined slot cut; example: `backend.evaluate_slot(id, body, face, input)`.
    fn evaluate_slot(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _face: &[u8],
        _input: crate::feature::slot::ResolvedSlot,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "slot: expected an available named-face evaluator".into(),
        ))
    }
    /// Combine a base solid with one or more tool solids; example: `backend.evaluate_combine(id, base, &tools, input)`.
    fn evaluate_combine(
        &mut self,
        _feature: FeatureId,
        _base: &Self::Body,
        _tools: &[&Self::Body],
        _input: crate::feature::combine::ResolvedCombine,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "combine: expected an available solid Boolean evaluator".into(),
        ))
    }
    /// Replace selected faces on a solid with replacement surfaces/faces; example: `backend.evaluate_replace_face(id, body, &new_bodies, input)`.
    fn evaluate_replace_face(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _new_bodies: &[&Self::Body],
        _input: crate::feature::replace_face::ResolvedReplaceFace,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "replace face: expected an available face-replacement evaluator".into(),
        ))
    }
    unsupported_body_eval! {
        /// Construct a named face draft; example: `backend.evaluate_draft(id, body, input)`.
        evaluate_draft(crate::feature::draft::ResolvedDraft) =>
            "draft: expected an available named-face evaluator";
        /// Apply a cosmetic/specification thread to a cylindrical or conical face.
        evaluate_thread(crate::feature::thread::ResolvedThread) =>
            "thread: expected an available cylindrical/conical face evaluator";
        /// Remove selected faces with optional healing; example: `backend.evaluate_delete_face(id, body, input)`.
        evaluate_delete_face(crate::feature::delete_face::ResolvedDeleteFace) =>
            "delete face: expected an available named-face evaluator";
        /// Thicken selected faces into a solid or offset them into a surface shell.
        evaluate_thicken_offset(crate::feature::thicken_offset::ResolvedThickenOffset) =>
            "thicken/offset: expected an available face thicken/offset evaluator";
        /// Apply Direct Edit transformations; example: `backend.evaluate_direct_edit(id, body, input)`.
        evaluate_direct_edit(crate::feature::direct_edit::ResolvedDirectEdit) =>
            "direct edit: expected an available direct-edit evaluator";
        /// Imprint or project sketch mark geometry sets onto a solid body.
        evaluate_mark(crate::feature::mark::ResolvedMark) =>
            "mark: expected an available named solid mark evaluator";
        /// Apply a surface finish assignment to selected faces; example: `backend.evaluate_finish(id, body, input)`.
        evaluate_finish(crate::feature::finish::ResolvedFinish) =>
            "finish: expected an available named-face evaluator";
        /// Verify and attach a Part Author iMate to a selected face; example: `backend.evaluate_imate(id, body, input)`.
        evaluate_imate(crate::feature::imate::ResolvedIMate) =>
            "iMate: expected an available named-face evaluator";
        /// Extend selected boundary edges of an open surface body; example: `backend.evaluate_extend_surface(id, body, input)`.
        evaluate_extend_surface(crate::feature::extend_surface::ResolvedExtendSurface) =>
            "extend surface: expected an available surface extension evaluator";
        /// Build a ruled surface shell from selected boundary edges; example: `backend.evaluate_ruled_surface(id, body, input)`.
        evaluate_ruled_surface(crate::feature::ruled_surface::ResolvedRuledSurface) =>
            "ruled surface: expected an available named-edge ruled-surface evaluator";
        /// Bend a solid body along a sketch bend line; example: `backend.evaluate_bend_part(id, body, input)`.
        evaluate_bend_part(crate::feature::bend_part::ResolvedBendPart) =>
            "bend part: expected an available B-rep solid bend evaluator";
    }
    /// Sew two or more selected surface bodies into a stitched surface shell or solid.
    fn evaluate_stitch(
        &mut self,
        _feature: FeatureId,
        _surfaces: &[&Self::Body],
        _input: crate::feature::stitch::ResolvedStitch,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "stitch: expected an available surface sewing evaluator".into(),
        ))
    }
    /// Split faces of a solid or split a solid body; example: `backend.evaluate_split(id, body, input)`.
    fn evaluate_split(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _input: crate::feature::split::ResolvedSplit,
    ) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "split: expected an available B-rep split evaluator".into(),
        ))
    }
    /// Trim an open surface body against a cutting plane or surface face.
    fn evaluate_surface_trim(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _tool_body: Option<&Self::Body>,
        _input: crate::feature::surface_trim::ResolvedSurfaceTrim,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "surface trim: expected an available B-rep surface trim evaluator".into(),
        ))
    }
    /// Sculpt a target solid (or create a new solid) bounded by selected surface bodies.
    fn evaluate_sculpt(
        &mut self,
        _feature: FeatureId,
        _target: Option<&Self::Body>,
        _surfaces: &[&Self::Body],
        _input: crate::feature::sculpt::ResolvedSculpt,
    ) -> Result<Option<Self::Body>, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "sculpt: expected an available B-rep sculpt evaluator".into(),
        ))
    }
    unsupported_body_eval! {
        @create
        /// Construct a named surface body from boundary sketch curves and optional guide rails.
        evaluate_boundary_patch(crate::feature::boundary_patch::ResolvedBoundaryPatch<'_>) => "boundary patch: expected an available surface patch evaluator";
    }
    unsupported_body_eval! {
        /// Replay ordered Repair Bodies operations on a base body; example: `backend.evaluate_repair_bodies(id, body, input)`.
        evaluate_repair_bodies(crate::feature::repair_bodies::ResolvedRepairBodies) => "repair bodies: expected an available repair bodies evaluator";
    }
    /// Resolve the sweep from a sketch plane to the current target body's bounds.
    /// Example: `backend.prism_through_all_span(body, plane, direction)?`.
    fn prism_through_all_span(
        &self,
        _body: &Self::Body,
        _plane: crate::sketch::SketchPlane,
        _direction: crate::feature::sketch_prism::ThroughAllDirection,
    ) -> Result<(f64, f64), String> {
        Err("extrude Through All: expected an analytic body bounds evaluator".into())
    }
    /// Replace a named target. Example: `backend.evaluate_prism_boolean(id, body, input, operation)`.
    fn evaluate_prism_boolean(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _input: ResolvedSketchPrism<'_>,
        operation: crate::feature::sketch_prism::PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(format!(
            "extrude {operation}: expected a named Boolean evaluator"
        )))
    }
    /// Apply the resolved extrusion tools at each grid occurrence.
    /// Example: `backend.evaluate_extrusion_pattern(id, body, &sources, &occurrences)`.
    fn evaluate_extrusion_pattern(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _sources: &[crate::feature::extrusion_pattern::PatternPrismSource<'_>],
        _occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "rectangular pattern: expected a named tool replay backend".into(),
        ))
    }
    /// Mirror a solid body (plus optional surface bodies) across a plane.
    fn evaluate_mirror_solid(
        &mut self,
        _feature: FeatureId,
        _solid: &Self::Body,
        _surfaces: &[&Self::Body],
        _input: crate::feature::mirror::ResolvedMirrorSolid,
    ) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "mirror solid: expected an available B-rep mirror evaluator".into(),
        ))
    }
    unsupported_body_eval! {
        evaluate_wrapped_cylinder_prism(crate::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>) => "wrapped cylinder extrusion: expected a cylindrical wrapped-profile evaluator";
        /// Mirror an individual feature (Emboss, Chamfer, Fillet, etc.) on a target body.
        evaluate_mirror_feature(crate::feature::mirror::ResolvedMirrorFeature<'_>) => "mirror feature: expected an available B-rep feature mirror evaluator";
        /// Circular-pattern an individual feature (Emboss, Chamfer, Fillet, etc.) on a target body.
        evaluate_circular_pattern_feature(crate::feature::circular_pattern::ResolvedCircularPatternFeature<'_>) => "circular pattern feature: expected an available B-rep circular pattern evaluator";
    }
    /// Apply generalized feature or solid pattern tools with optional boundary filtering.
    fn evaluate_feature_pattern(
        &mut self,
        feature: FeatureId,
        body: &Self::Body,
        sources: &[crate::feature::extrusion_pattern::PatternFeatureSource<'_>],
        occurrences: &[crate::feature::extrusion_pattern::ExtrusionPatternOccurrence],
        boundary: Option<&crate::feature::extrusion_pattern::ResolvedPatternBoundary>,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        super::extrusion_pattern::fallback_feature_pattern(
            self,
            feature,
            body,
            sources,
            occurrences,
            boundary,
        )
    }
    unsupported_body_eval! { @create
        /// Construct a named solid from solved Loft sections. Example: `backend.evaluate_loft(feature, sections)?`.
        evaluate_loft(crate::feature::sketch_loft::ResolvedSketchLoft) => "loft: expected an available section evaluator";
        /// Construct a named solid from a solved Revolve profile and axis. Example: `backend.evaluate_revolve(feature, input)?`.
        evaluate_revolve(crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>) => "revolve: expected an available revolution evaluator";
        /// Construct a named solid from a solved Coil profile and axis. Example: `backend.evaluate_coil(feature, input)?`.
        evaluate_coil(crate::feature::sketch_coil::ResolvedSketchCoil<'_>) => "coil: expected an available coil evaluator";
    }
    /// Replace a named body with a Revolve Boolean result. Example: `backend.evaluate_revolve_boolean(feature, body, input, op)?`.
    fn evaluate_revolve_boolean(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _input: crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
        operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(format!(
            "revolve {operation}: expected a named Boolean evaluator"
        )))
    }
    /// Replace a named body with a Coil Boolean result. Example: `backend.evaluate_coil_boolean(feature, body, input, op)?`.
    fn evaluate_coil_boolean(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _input: crate::feature::sketch_coil::ResolvedSketchCoil<'_>,
        operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(format!(
            "coil {operation}: expected a named Boolean evaluator"
        )))
    }
    /// Construct a named derived solid from an external source part.
    fn evaluate_derived_part(
        &mut self,
        _feature: FeatureId,
        _input: crate::feature::derived_part::ResolvedDerivedPart,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "derive: expected an available derived-part evaluator".into(),
        ))
    }
    /// Copy selected bodies into a surface, composite, or joined surface body.
    fn evaluate_copy_object(
        &mut self,
        _feature: FeatureId,
        _sources: &[&Self::Body],
        _target: Option<&Self::Body>,
        _input: crate::feature::copy_object::ResolvedCopyObject,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "copy object: expected an available copy-object evaluator".into(),
        ))
    }
    /// Measure the 3D bounding-box diagonal of a body in cm for Part Simplify.
    fn body_bounding_diagonal(&self, _body: &Self::Body) -> Result<f64, String> {
        Err("simplify bounds: expected an analytic bounding-box evaluator".into())
    }
    /// Construct a bounding box or cylinder envelope B-rep solid for Part Simplify.
    fn evaluate_simplify_envelope(
        &mut self,
        _feature: FeatureId,
        _bodies: &[&Self::Body],
        _output_index: u32,
        _envelope_type: crate::feature::simplify::SimplifyEnvelopeType,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "simplify envelope: expected an available evaluator".into(),
        ))
    }
    unsupported_body_eval! {
        @create
        evaluate_freeform(crate::feature::freeform::ResolvedFreeform) => "freeform: expected an available freeform evaluator";
        evaluate_non_parametric_base(crate::feature::non_parametric_base::ResolvedNonParametricBase) => "nonParametricBaseFeature: expected an available evaluator";
        evaluate_surfacing_feature(crate::feature::surfacing_feature::ResolvedSurfacingFeature) => "surfacing: expected an available surfacing evaluator";
        /// Construct a named imported body from an external STL or STEP file.
        evaluate_imported_model(crate::feature::imported_model::ResolvedImportedModel) => "import: expected an available imported-model evaluator";
        /// Construct a named solid from a solved profile and path. Example: `backend.evaluate_sweep(feature, input)?`.
        evaluate_sweep(crate::feature::sketch_sweep::ResolvedSketchSweep<'_>) => "sweep: expected an available named sweep evaluator";
    }
    unsupported_body_eval! {
        /// Construct a fitted surface body from selected facets of an imported mesh body.
        evaluate_fit_mesh_face(crate::feature::fit_mesh_face::ResolvedFitMeshFace) => "fit mesh face: expected an available fit-mesh-face evaluator";
        /// Unfold one or more selected solid faces into a planar surface body.
        evaluate_unwrap(crate::feature::unwrap::ResolvedUnwrap<'_>) => "unwrap: expected an available unwrap evaluator";
        /// Apply a solved Emboss (raise, engrave, or level-to-plane) to a target body.
        evaluate_emboss(crate::feature::sketch_emboss::ResolvedSketchEmboss<'_>) => "emboss: expected an available emboss evaluator";
        /// Apply a solved Rib (open profile web/rib) to a target body.
        evaluate_rib(crate::feature::sketch_rib::ResolvedSketchRib<'_>) => "rib: expected an available rib evaluator";
        /// Apply a solved Decal (sketch image on a target face) to a target body.
        evaluate_decal(crate::feature::sketch_decal::ResolvedSketchDecal<'_>) => "decal: expected an available decal evaluator";
        /// Apply a Sketch Driven Pattern of features at resolved sketch points.
        evaluate_sketch_driven_pattern(crate::feature::sketch_driven_pattern::ResolvedSketchDrivenPattern<'_>) => "sketch driven pattern: expected an available evaluator";
    }
    /// Combine a solved Sweep with a live target. Example: `backend.evaluate_sweep_boolean(feature, body, input, operation)?`.
    fn evaluate_sweep_boolean(
        &mut self,
        _feature: FeatureId,
        _body: &Self::Body,
        _input: crate::feature::sketch_sweep::ResolvedSketchSweep<'_>,
        _operation: PrismBoolean,
    ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported(
            "sweep: expected an available named Boolean evaluator".into(),
        ))
    }
    /// Construct all solid outputs in authored order, including the primary result.
    /// Example: `backend.evaluate_prism_outputs(feature, input)?`.
    fn evaluate_prism_outputs(&mut self, _: FeatureId, _: ResolvedSketchPrism<'_>) -> Result<Vec<Self::Body>, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported("extrude: expected an available multiple-output evaluator".into()))
    }
    /// Verify that a named face exists on `body` (planar or curved).
    fn verify_face_reference(&self, _: &Self::Body, _: &[u8]) -> Result<(), String> {
        Err("face reference verification: expected a named face evaluator".into())
    }
    /// Extrude a sketch profile up to or between non-planar/non-parallel surface(s) (#4224).
    fn evaluate_prism_to_surface(&mut self, _: FeatureId, _: Option<(&Self::Body, PrismBoolean)>, _: ResolvedSketchPrism<'_>, _: SurfaceExtrudeBounds<'_, Self::Body>) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
        Err(PartFeatureFailure::Unsupported("extrude to surface".into()))
    }
    /// Count B-rep faces on an evaluated body for runtime perf telemetry (default `0`).
    fn body_face_count(&self, _body: &Self::Body) -> usize { 0 }
    /// Count tessellated triangles/facets on an evaluated body if already tessellated (default `0`).
    fn body_facet_count(&self, _body: &Self::Body) -> usize { 0 }
    /// Construct an isolated result from checked inputs; example: `backend.evaluate_prism(feature.id(), input)?`.
    fn evaluate_prism(&mut self, feature: FeatureId, input: ResolvedSketchPrism<'_>) -> Result<Self::Body, Self::Failure>;
}
