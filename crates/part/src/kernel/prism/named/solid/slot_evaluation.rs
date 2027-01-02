// SPDX-License-Identifier: GPL-2.0-only
//! Construct a named Slot cut during ordered part replay and render red cut previews.
use super::hole_evaluation::{analytic_bounds, surface_depth, through_depth};
use super::*;
use crate::feature::slot::ResolvedSlot;

type DocCtx<'a> = (&'a DocumentEditHistory, DocumentGuid);

impl NamedSolid {
    /// Build display triangles for the Slot cut volume (red Cut preview rendering).
    pub fn slot_preview_triangles(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face: &[u8],
        input: &ResolvedSlot,
        options: crate::kernel::PrismMeshOptions,
    ) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
        let res = solid_resolution(self)
            .ok_or("slot preview: expected the source body's certified resolution")?;
        let shape = self.native_shape(history, document)?;
        let bounds = analytic_bounds(shape, "slot preview")?;
        let axis = oriented_slot_axis(self, (history, document), face, (input, res))?;
        let depth = preview_slot_depth((history, document), self, shape, bounds, axis, input);
        let req = make_slot_request(FeatureId(1), face, axis, depth, input);
        let tools = blend::build_slot_tools(document, &req, Some(res))?;
        collect_slot_tool_triangles(tools, options)
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_slot(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        face: &[u8],
        input: ResolvedSlot,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let res = solid_resolution(body).ok_or_else(missing_slot_resolution)?;
        let shape = body
            .native_shape(h, d)
            .map_err(PartFeatureFailure::BodyReference)?;
        let (axis, depth) = self.resolve_slot_geometry(f, body, (shape, face), (&input, res))?;
        let req = make_slot_request(f, face, axis, depth, &input);
        let cand = slot_candidate(body, h, d, &req).map_err(|m| slot_failure(f, m))?;
        let named = cand
            .name_topology(h, d, f)
            .map_err(|m| slot_failure(f, m))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn resolve_slot_geometry(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        (shape, face): (&Shape, &[u8]),
        (input, res): (&ResolvedSlot, PrismResolution),
    ) -> Result<([[f64; 3]; 2], f64), PartFeatureFailure<EvaluationFailure>> {
        let fail = |msg| slot_failure(f, msg);
        let ctx = (self.history, self.document);
        let bounds = analytic_bounds(shape, "slot").map_err(fail)?;
        let axis = oriented_slot_axis(body, ctx, face, (input, res)).map_err(fail)?;
        let depth = resolved_slot_depth(ctx, body, shape, bounds, axis, input).map_err(fail)?;
        Ok((axis, depth))
    }
}

fn solid_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(body) => body.certification.as_ref().map(|value| value.resolution),
        NamedSolid::Derived(body) => body.resolution(),
    }
}

fn oriented_slot_axis(
    body: &NamedSolid,
    (history, document): DocCtx<'_>,
    face: &[u8],
    (input, resolution): (&ResolvedSlot, PrismResolution),
) -> Result<[[f64; 3]; 2], String> {
    let mut axis = body.hole_axis(history, document, face, input.position, resolution)?;
    if input.direction_flipped {
        axis[1] = axis[1].map(|c| -c);
    }
    Ok(axis)
}

fn preview_slot_depth(
    ctx: DocCtx<'_>,
    body: &NamedSolid,
    shape: &Shape,
    bounds: [f64; 6],
    axis: [[f64; 3]; 2],
    input: &ResolvedSlot,
) -> f64 {
    let mut inward = axis;
    if input.direction_flipped {
        inward[1] = inward[1].map(|c| -c);
    }
    let fallback = through_depth(bounds, inward).unwrap_or(input.width * 2.0);
    resolved_slot_depth(ctx, body, shape, bounds, axis, input).unwrap_or(fallback)
}

fn resolved_slot_depth(
    (h, d): DocCtx<'_>,
    body: &NamedSolid,
    shape: &Shape,
    bounds: [f64; 6],
    axis: [[f64; 3]; 2],
    input: &ResolvedSlot,
) -> Result<f64, String> {
    match (input.depth, input.termination_surface.as_ref()) {
        (Some(depth), _) => Ok(depth),
        (None, Some(surf)) => {
            surface_depth(h, d, body, shape, axis, surf, input.termination_work_plane)
        }
        (None, None) => through_depth(bounds, axis),
    }
}

fn make_slot_request<'a>(
    feature: FeatureId,
    face: &'a [u8],
    axis: [[f64; 3]; 2],
    depth: f64,
    input: &ResolvedSlot,
) -> blend::SlotRequest<'a> {
    blend::SlotRequest {
        feature,
        face,
        axis,
        shape: input.shape,
        length: input.length,
        width: input.width,
        rotation_deg: input.rotation_deg,
        depth,
        seat: input.seat,
        extend_start: input.extend_start,
    }
}

fn slot_candidate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &blend::SlotRequest<'_>,
) -> Result<blend::BlendCandidate, String> {
    match body {
        NamedSolid::Prism(body) => body.slot_candidate(history, document, request),
        NamedSolid::Derived(body) => body.slot_candidate(history, document, request),
    }
}

fn collect_slot_tool_triangles(
    tools: Vec<blend::extrusion_boolean::BooleanTool>,
    options: crate::kernel::PrismMeshOptions,
) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
    let mut triangles = Vec::new();
    for tool in tools {
        triangles.extend(
            crate::kernel::prism::mesh::body_face_display_triangles(&tool.shape, options)?
                .into_iter()
                .flatten(),
        );
    }
    Ok(triangles)
}

fn missing_slot_resolution() -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Unsupported("slot: expected the source body's certified resolution".into())
}

fn slot_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
