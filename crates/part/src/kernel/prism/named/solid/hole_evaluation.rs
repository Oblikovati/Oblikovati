// SPDX-License-Identifier: GPL-2.0-only
//! Construct a named Hole cut during ordered part replay (#4093).
use super::*;
use crate::feature::hole::{HoleTerminationSurface, ResolvedHole};
use martensite_tkmath::bnd::BoundingBox3;
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;

type DocCtx<'a> = (&'a DocumentEditHistory, DocumentGuid);

impl NamedSolid {
    /// Read measured body tolerances when available; example: `body.achieved_tolerance()` after Hole.
    pub fn achieved_tolerance(&self) -> Option<PrismAchievedTolerance> {
        match self {
            Self::Prism(body) => body
                .certification
                .as_ref()
                .map(|value| value.achieved_tolerance),
            Self::Derived(body) => body.achieved_tolerance(),
        }
    }

    /// Build display triangles for the Hole cut volume (including flipped-direction & Extend Start previews).
    pub fn hole_preview_triangles(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face: &[u8],
        input: &ResolvedHole,
        options: crate::kernel::PrismMeshOptions,
    ) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
        let res = solid_resolution(self)
            .ok_or("hole preview: expected the source body's certified resolution")?;
        let shape = self.native_shape(history, document)?;
        let bounds = analytic_bounds(shape, "hole preview")?;
        let axis = oriented_hole_axis(self, (history, document), face, (input, res))?;
        let depth = preview_hole_depth((history, document), self, shape, bounds, axis, input);
        let req = make_hole_request(FeatureId(1), face, axis, depth, input);
        let tool = blend::build_hole_tool(document, &req, Some(res))?;
        let tris = crate::kernel::prism::mesh::body_face_display_triangles(&tool.shape, options)?;
        Ok(tris.into_iter().flatten().collect())
    }
}

type HoleAxisDepth = ([[f64; 3]; 2], (f64, bool));

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_hole(
        &mut self,
        f: FeatureId,
        body: &NamedSolid,
        face: &[u8],
        input: ResolvedHole,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        let res = solid_resolution(body).ok_or_else(missing_hole_resolution)?;
        let shape = body
            .native_shape(h, d)
            .map_err(PartFeatureFailure::BodyReference)?;
        let (axis, depth) = self.resolve_hole_geometry(f, body, (shape, face), (&input, res))?;
        let req = make_hole_request(f, face, axis, depth, &input);
        let cand = hole_candidate(body, h, d, &req).map_err(|m| hole_failure(f, m))?;
        let named = cand
            .name_topology(h, d, f)
            .map_err(|m| hole_failure(f, m))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn resolve_hole_geometry(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        (shape, face): (&Shape, &[u8]),
        (input, res): (&ResolvedHole, PrismResolution),
    ) -> Result<HoleAxisDepth, PartFeatureFailure<EvaluationFailure>> {
        let fail = |msg| hole_failure(feature, msg);
        let ctx = (self.history, self.document);
        let bounds = analytic_bounds(shape, "hole").map_err(fail)?;
        let axis = oriented_hole_axis(body, ctx, face, (input, res)).map_err(fail)?;
        let depth = resolved_hole_depth(ctx, body, shape, bounds, axis, input).map_err(fail)?;
        Ok((axis, depth))
    }
}

pub(super) fn solid_resolution(body: &NamedSolid) -> Option<PrismResolution> {
    match body {
        NamedSolid::Prism(body) => body.certification.as_ref().map(|value| value.resolution),
        NamedSolid::Derived(body) => body.resolution(),
    }
}

fn oriented_hole_axis(
    body: &NamedSolid,
    (history, document): DocCtx<'_>,
    face: &[u8],
    (input, resolution): (&ResolvedHole, PrismResolution),
) -> Result<[[f64; 3]; 2], String> {
    let mut axis = body.hole_axis(history, document, face, input.position, resolution)?;
    if input.direction_flipped {
        axis[1] = axis[1].map(|c| -c);
    }
    Ok(axis)
}

fn preview_hole_depth(
    ctx: DocCtx<'_>,
    body: &NamedSolid,
    shape: &Shape,
    bounds: [f64; 6],
    axis: [[f64; 3]; 2],
    input: &ResolvedHole,
) -> (f64, bool) {
    let mut inward = axis;
    if input.direction_flipped {
        inward[1] = inward[1].map(|c| -c);
    }
    let fallback = through_depth(bounds, inward).unwrap_or(input.diameter * 2.0);
    resolved_hole_depth(ctx, body, shape, bounds, axis, input).unwrap_or((fallback, false))
}

fn resolved_hole_depth(
    (h, d): DocCtx<'_>,
    body: &NamedSolid,
    shape: &Shape,
    bounds: [f64; 6],
    axis: [[f64; 3]; 2],
    input: &ResolvedHole,
) -> Result<(f64, bool), String> {
    match (input.depth, input.termination_surface.as_ref()) {
        (Some(depth), _) => Ok((depth, true)),
        (None, Some(surf)) => {
            let depth = surface_depth(h, d, body, shape, axis, surf, input.termination_work_plane)?;
            Ok((depth, false))
        }
        (None, None) => Ok((through_depth(bounds, axis)?, false)),
    }
}

fn make_hole_request<'a>(
    feature: FeatureId,
    face: &'a [u8],
    axis: [[f64; 3]; 2],
    (depth, finite_depth): (f64, bool),
    input: &ResolvedHole,
) -> blend::HoleRequest<'a> {
    blend::HoleRequest {
        feature,
        face,
        axis,
        diameter: input.diameter,
        depth,
        seat: input.seat,
        drill_point: input.drill_point,
        extend_start: input.extend_start,
        finite_depth,
    }
}

fn hole_candidate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &blend::HoleRequest<'_>,
) -> Result<blend::BlendCandidate, String> {
    match body {
        NamedSolid::Prism(body) => body.hole_candidate(history, document, request),
        NamedSolid::Derived(body) => body.hole_candidate(history, document, request),
    }
}

fn missing_hole_resolution() -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Unsupported("hole: expected the source body's certified resolution".into())
}

fn hole_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}

pub(super) fn analytic_bounds(shape: &Shape, operation: &str) -> Result<[f64; 6], String> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false)
        .map_err(|error| format!("{operation} body bounds: expected analytic bounds: {error}"))?;
    let result = bounds
        .get()
        .map_err(|error| format!("{operation} body bounds: expected finite limits: {error}"))?;
    if result.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "{operation} body bounds {result:?}: expected finite limits"
        ));
    }
    Ok(result)
}

pub(super) fn through_depth(bounds: [f64; 6], axis: [[f64; 3]; 2]) -> Result<f64, String> {
    let [origin, direction] = axis;
    let depth: f64 = (0..3)
        .map(|i| {
            let ext = if direction[i] >= 0. {
                bounds[i + 3]
            } else {
                bounds[i]
            };
            (ext - origin[i]) * direction[i]
        })
        .sum();
    if !depth.is_finite() || depth <= 0. {
        return Err(format!(
            "hole through depth {depth}: expected positive finite span"
        ));
    }
    Ok(depth)
}

pub(super) fn surface_depth(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    body: &NamedSolid,
    shape: &Shape,
    axis: [[f64; 3]; 2],
    surface: &HoleTerminationSurface,
    work_plane_frame: Option<([f64; 3], [f64; 3])>,
) -> Result<f64, String> {
    let plane =
        termination_plane_frame((history, document), body, shape, surface, work_plane_frame)?;
    ray_plane_depth(axis, plane)
}

fn ray_plane_depth(
    axis: [[f64; 3]; 2],
    (origin, normal): ([f64; 3], [f64; 3]),
) -> Result<f64, String> {
    let denom: f64 = axis[1].into_iter().zip(normal).map(|(a, b)| a * b).sum();
    if denom.abs() <= crate::tolerances::DIRECTION_TOL {
        return Err("hole terminating surface: expected a plane intersecting the hole axis".into());
    }
    let numer: f64 = (0..3).map(|i| (origin[i] - axis[0][i]) * normal[i]).sum();
    let depth = numer / denom;
    if !depth.is_finite() || depth <= crate::tolerances::DIRECTION_TOL {
        return Err(format!(
            "hole terminating surface depth {depth}: expected a surface ahead of the placement face"
        ));
    }
    Ok(depth)
}

fn termination_plane_frame(
    (history, document): DocCtx<'_>,
    body: &NamedSolid,
    shape: &Shape,
    surface: &HoleTerminationSurface,
    work_plane_frame: Option<([f64; 3], [f64; 3])>,
) -> Result<([f64; 3], [f64; 3]), String> {
    match surface {
        HoleTerminationSurface::OriginPlane(plane) => Ok(plane.frame()),
        HoleTerminationSurface::WorkPlane(id) => work_plane_frame.ok_or_else(|| {
            format!("hole terminating work plane {id:?}: expected a resolved work plane frame")
        }),
        HoleTerminationSurface::Face(face_key) => {
            let target = body.native_face(history, document, face_key)?;
            let frame = super::super::face_topology::planar_shape_frame(shape, target)?;
            Ok((frame.recipe().origin, frame.normal()))
        }
    }
}
