// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for canonical F04 fill, fit, bridge, and offset surfacing kinds
//! (`fillSurface`, `fitSurface`, `bridgeSurface`, `surfaceOffset`) deserializing canonical
//! `oblikovati_api::wire::featureargs::*` DTOs (#4251, #4258, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            MeshFeatureOptions, SquareBoundaryOptions, SurfacingEvalOptions, SurfacingGeometryRef,
            SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation, offset_operation,
            patch_to_triangle_mesh,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_boundary_patch::{BoundaryLoopEdge, loop_edges_to_square},
        wire_surfacing_refs::{
            AdjacentSurface, ResolvedSurfaceInput, collect_refs, eval_length_expr,
            finalize_with_eval_options, finalize_with_mesh_options, finalize_with_refs,
            live_sources, locate_named_body_feature, parse_continuity_str,
            resolve_canonical_surface, single_body_refs,
        },
        wire_surfacing_selected::selected_surfaces,
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FreeformBlendSpec, SurfaceEdgeSide, extract_edge_curve},
        mesh::TriangleMesh,
        primary_surfaces::{NurbsSurfacePatch, coons::COONS_CORNER_TOLERANCE},
        symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_api::wire::featureargs::{
    BridgeSurface, FillSurface, FitSurface, KIND_BRIDGE_SURFACE, KIND_FILL_SURFACE,
    KIND_FIT_SURFACE, KIND_SURFACE_OFFSET, SurfaceOffset,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `fillSurface`.
pub(crate) fn wire_add_fill_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FillSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FILL_SURFACE, e))?;
    let cont = parse_continuity_str(&args.continuity, "fillSurface.continuity")?;
    let n = validate_fill_sides(args.sides)?;
    let surfaces = selected_surfaces(doc, eval, p, n, KIND_FILL_SURFACE)?;
    let (op, b_opts) = build_n_sided_fill_op(&surfaces, cont)?;
    let refs = fill_surface_refs(surfaces);
    let opts = SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(b_opts),
    };
    finalize_with_eval_options(doc, KIND_FILL_SURFACE, op, refs, opts)
}

fn fill_surface_refs(surfaces: Vec<ResolvedSurfaceInput>) -> SurfacingInputRefs {
    SurfacingInputRefs {
        body_refs: collect_refs(surfaces.into_iter().map(|s| s.geom_ref)),
        ..Default::default()
    }
}

fn validate_fill_sides(sides: i64) -> Result<usize, DomainError> {
    if sides == 0 {
        return Ok(4);
    }
    if !(3..=8).contains(&sides) {
        return Err(wire_err(
            "fillSurface.sides",
            format!("0 (auto 4) or 3..=8, got {sides}"),
        ));
    }
    Ok(sides as usize)
}

const ALL_BOUNDARY_EDGES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::UMax,
    SurfaceBoundaryEdge::VMax,
    SurfaceBoundaryEdge::UMin,
];

fn points_centroid(pts: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    let (sum, count) = pts.fold(([0.0; 3], 0usize), |(a, n), p| {
        ([a[0] + p[0], a[1] + p[1], a[2] + p[2]], n + 1)
    });
    let d = count.max(1) as f64;
    [sum[0] / d, sum[1] / d, sum[2] / d]
}

fn build_n_sided_fill_op(
    surfaces: &[ResolvedSurfaceInput],
    cont: ContinuityOrder,
) -> Result<(SurfacingOperation, SquareBoundaryOptions), DomainError> {
    let center = points_centroid(surfaces.iter().map(|s| s.patch.eval(0.5, 0.5)));
    let raw = surfaces
        .iter()
        .map(|s| facing_boundary_edge(s, center, cont))
        .collect::<Result<Vec<_>, _>>()?;
    let ordered = order_boundary_loop(raw);
    let closed = close_loop_edges(ordered, KIND_FILL_SURFACE)?;
    loop_edges_to_square(closed, 0.0, Vec::new(), Vec::new(), KIND_FILL_SURFACE)
}

fn facing_boundary_edge(
    surf: &ResolvedSurfaceInput,
    center: [f64; 3],
    continuity: ContinuityOrder,
) -> Result<BoundaryLoopEdge, DomainError> {
    let (edge, curve) = closest_boundary_edge(&surf.patch, center)?;
    let adjacent = AdjacentSurface {
        patch: surf.patch.clone(),
        edge,
        geom_ref: surf.geom_ref.clone(),
    };
    Ok(BoundaryLoopEdge {
        curve,
        adjacent: Some(adjacent),
        continuity,
        tangent_scale: 1.0,
        geom_ref: None,
        master_param_range: None,
    })
}

fn closest_boundary_edge(
    patch: &NurbsSurfacePatch,
    center: [f64; 3],
) -> Result<(SurfaceBoundaryEdge, NurbsCurve3D), DomainError> {
    let mut best: Option<(f64, SurfaceBoundaryEdge, NurbsCurve3D)> = None;
    for side in ALL_BOUNDARY_EDGES {
        let curve = extract_patch_edge_curve(patch, side, KIND_FILL_SURFACE)?;
        let d2 = vec3::norm_sq(vec3::sub(curve.eval(0.5), center));
        if best.as_ref().is_none_or(|b| d2 < b.0) {
            best = Some((d2, side, curve));
        }
    }
    best.map(|(_, side, curve)| (side, curve))
        .ok_or_else(|| wire_err(KIND_FILL_SURFACE, "non-empty surface boundary"))
}

fn order_boundary_loop(edges: Vec<BoundaryLoopEdge>) -> Vec<BoundaryLoopEdge> {
    let center = points_centroid(edges.iter().map(|e| e.curve.normalized_domain().eval(0.5)));
    let (ax, ay) = dominant_plane_axes(&edges, center);
    let mut indexed: Vec<(f64, BoundaryLoopEdge)> = edges
        .into_iter()
        .map(|mut e| {
            let n = e.curve.normalized_domain();
            let mid = n.eval(0.5);
            let ang = (mid[ay] - center[ay]).atan2(mid[ax] - center[ax]);
            e.curve = orient_ccw(n, center, ax, ay);
            (ang, e)
        })
        .collect();
    indexed.sort_by(|a, b| a.0.total_cmp(&b.0));
    indexed.into_iter().map(|(_, e)| e).collect()
}

fn dominant_plane_axes(edges: &[BoundaryLoopEdge], center: [f64; 3]) -> (usize, usize) {
    let mut spread = [0.0_f64; 3];
    for e in edges {
        let mid = e.curve.normalized_domain().eval(0.5);
        for k in 0..3 {
            spread[k] += (mid[k] - center[k]).abs();
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| spread[b].total_cmp(&spread[a]));
    if order[0] < order[1] {
        (order[0], order[1])
    } else {
        (order[1], order[0])
    }
}

fn orient_ccw(curve: NurbsCurve3D, center: [f64; 3], ax: usize, ay: usize) -> NurbsCurve3D {
    let (p0, p1, mid) = (curve.eval(0.0), curve.eval(1.0), curve.eval(0.5));
    let cross =
        (mid[ax] - center[ax]) * (p1[ay] - p0[ay]) - (mid[ay] - center[ay]) * (p1[ax] - p0[ax]);
    if cross < 0.0 {
        reverse_nurbs_curve(&curve)
    } else {
        curve
    }
}

/// Extract the exact normalized boundary `NurbsCurve3D` for `edge` on `patch`.
pub(super) fn extract_patch_edge_curve(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    label: &str,
) -> Result<NurbsCurve3D, DomainError> {
    let side = crate::feature::surfacing_feature::to_edge_side(edge);
    extract_edge_curve(patch, side).map_err(|e| wire_err(label, e))
}

/// Reverse the parameterization of a `NurbsCurve3D` exactly.
pub(super) fn reverse_nurbs_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let mut control_points = curve.control_points.clone();
    control_points.reverse();
    let weights = curve
        .weights
        .as_ref()
        .map(|w| w.iter().rev().copied().collect());
    let (t0, t1) = curve.domain();
    let knots = curve.knots.iter().rev().map(|&k| t0 + t1 - k).collect();
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

/// Close small endpoint gaps along an ordered boundary loop without disturbing exact curves.
pub(super) fn close_loop_edges(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    let n = edges.len();
    if n < 3 {
        return Ok(edges);
    }
    let starts = loop_corner_midpoints(&edges);
    edges
        .into_iter()
        .enumerate()
        .map(|(k, e)| close_single_edge(e, starts[k], starts[(k + 1) % n], label))
        .collect()
}

fn close_single_edge(
    mut edge: BoundaryLoopEdge,
    start: [f64; 3],
    end: [f64; 3],
    label: &str,
) -> Result<BoundaryLoopEdge, DomainError> {
    let (curve, shifted) = blend_curve_endpoints(&edge.curve, start, end, label)?;
    edge.curve = curve;
    if shifted {
        if let Some(adj) = edge.adjacent.as_mut() {
            adj.geom_ref = None;
        }
        edge.geom_ref = None;
    }
    Ok(edge)
}

fn loop_corner_midpoints(edges: &[BoundaryLoopEdge]) -> Vec<[f64; 3]> {
    let n = edges.len();
    (0..n)
        .map(|k| {
            let prev_end = edges[(k + n - 1) % n].curve.eval(1.0);
            vec3::lerp(prev_end, edges[k].curve.eval(0.0), 0.5)
        })
        .collect()
}

fn blend_curve_endpoints(
    curve: &NurbsCurve3D,
    target_start: [f64; 3],
    target_end: [f64; 3],
    label: &str,
) -> Result<(NurbsCurve3D, bool), DomainError> {
    let ds = vec3::sub(target_start, curve.eval(0.0));
    let de = vec3::sub(target_end, curve.eval(1.0));
    if vec3::norm(ds) <= COONS_CORNER_TOLERANCE && vec3::norm(de) <= COONS_CORNER_TOLERANCE {
        return Ok((curve.clone(), false));
    }
    let pts = linear_shift_cvs(&curve.control_points, ds, de);
    let (w, k) = (curve.weights.clone(), curve.knots.clone());
    let blended =
        NurbsCurve3D::from_explicit(curve.degree, pts, w, k).map_err(|e| wire_err(label, e))?;
    Ok((blended, true))
}

fn linear_shift_cvs(cvs: &[[f64; 3]], ds: [f64; 3], de: [f64; 3]) -> Vec<[f64; 3]> {
    let last = cvs.len().saturating_sub(1).max(1) as f64;
    cvs.iter()
        .enumerate()
        .map(|(i, &p)| {
            let t = (i as f64) / last;
            vec3::add(p, vec3::add(vec3::scale(ds, 1.0 - t), vec3::scale(de, t)))
        })
        .collect()
}

/// Parse `features.add` for canonical `fitSurface`.
pub(crate) fn wire_add_fit_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FitSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FIT_SURFACE, e))?;
    let (deg, nu, nv) = validate_fit_dims(p, &args)?;
    let (mesh, geom_ref) = resolve_fit_cloud_mesh(doc, eval, args.cloud.trim(), nu, nv)?;
    let (op, opts) = fit_surface_mesh_op(mesh, deg, nu, nv);
    finalize_with_mesh_options(doc, KIND_FIT_SURFACE, op, single_body_refs(geom_ref), opts)
}

fn fit_surface_mesh_op(
    mesh: TriangleMesh,
    deg: u32,
    nu: usize,
    nv: usize,
) -> (SurfacingOperation, MeshFeatureOptions) {
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::FitNurbsFromMesh,
        mesh,
        iterations: deg,
        factor: f64::from(deg),
    };
    let opts = MeshFeatureOptions {
        solid: false,
        target_spans: Some([nu, nv]),
    };
    (op, opts)
}

fn validate_fit_dims(p: &Value, args: &FitSurface) -> Result<(u32, usize, usize), DomainError> {
    if args.cloud.trim().is_empty() {
        return Err(wire_err(
            "fitSurface.cloud",
            "non-empty existing mesh or surface feature name",
        ));
    }
    let deg = parse_fit_degree(p, args.degree)?;
    let nu = parse_fit_span(p, "nu", args.nu, deg, "fitSurface.nu")?;
    let nv = parse_fit_span(p, "nv", args.nv, deg, "fitSurface.nv")?;
    Ok((deg, nu, nv))
}

fn parse_fit_degree(p: &Value, raw: i64) -> Result<u32, DomainError> {
    if !p.get("degree").is_some_and(|v| !v.is_null()) {
        return Ok(3);
    }
    if !(1..=5).contains(&raw) {
        return Err(wire_err(
            "fitSurface.degree",
            format!("integer in 1..=5, got {raw}"),
        ));
    }
    Ok(raw as u32)
}

fn parse_fit_span(
    p: &Value,
    key: &str,
    raw: i64,
    deg: u32,
    label: &str,
) -> Result<usize, DomainError> {
    let min_ctrl = (deg as usize) + 1;
    if !p.get(key).is_some_and(|v| !v.is_null()) {
        return Ok(min_ctrl.max(4));
    }
    if raw < min_ctrl as i64 {
        return Err(wire_err(
            label,
            format!("integer >= degree + 1 ({min_ctrl}), got {raw}"),
        ));
    }
    Ok(raw as usize)
}

fn resolve_fit_cloud_mesh(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    cloud: &str,
    nu: usize,
    nv: usize,
) -> Result<(TriangleMesh, Option<SurfacingGeometryRef>), DomainError> {
    let (fid, fname, body_key) = locate_named_body_feature(doc, eval, cloud, "fitSurface.cloud")?;
    if let Some(mesh) = resolve_mesh_op_for_feature(doc, fid)? {
        return Ok((mesh, Some(surface_body_ref(fname, fid, body_key))));
    }
    let surf = resolve_canonical_surface(doc, eval, fid.0, "", "", "fitSurface.cloud")?;
    Ok((
        patch_to_triangle_mesh(&surf.patch, nu.max(6), nv.max(6)),
        surf.geom_ref,
    ))
}

fn surface_body_ref(
    feature: String,
    fid: FeatureId,
    reference_key: Option<String>,
) -> SurfacingGeometryRef {
    SurfacingGeometryRef::SurfaceBody {
        feature,
        feature_id: Some(fid),
        face_index: 0,
        reference_key,
    }
}

fn resolve_mesh_op_for_feature(
    doc: &PartDocument,
    fid: FeatureId,
) -> Result<Option<TriangleMesh>, DomainError> {
    let feat = doc
        .features()
        .get(fid)
        .map_err(|e| wire_err("fitSurface.cloud", e))?;
    let PartFeatureDefinition::Surfacing(s) = feat.definition() else {
        return Ok(None);
    };
    let op = s
        .resolve_with_snapshot(&doc.to_eval_snapshot(), Some(fid))
        .unwrap_or_else(|_| s.operation().clone());
    match op {
        SurfacingOperation::MeshSurface { mesh, .. } => Ok(Some(mesh)),
        _ => Ok(None),
    }
}

/// Parse `features.add` for canonical `bridgeSurface`.
pub(crate) fn wire_add_bridge_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: BridgeSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_BRIDGE_SURFACE, e))?;
    let cont_a = parse_continuity_str(&args.continuity_a, "bridgeSurface.continuityA")?;
    let cont_b = parse_continuity_str(&args.continuity_b, "bridgeSurface.continuityB")?;
    let mut pair = selected_surfaces(doc, eval, p, 2, KIND_BRIDGE_SURFACE)?;
    let (b, a) = (pair.remove(1), pair.remove(0));
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    let op = SurfacingOperation::FreeformBlend {
        spec: Box::new(default_bridge_spec(a.patch, b.patch, cont_a, cont_b)),
    };
    finalize_with_refs(doc, KIND_BRIDGE_SURFACE, op, refs)
}

fn default_bridge_spec(
    surface_a: NurbsSurfacePatch,
    surface_b: NurbsSurfacePatch,
    continuity_a: ContinuityOrder,
    continuity_b: ContinuityOrder,
) -> FreeformBlendSpec {
    FreeformBlendSpec {
        surface_a,
        edge_a: SurfaceEdgeSide::UMax,
        surface_b,
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a,
        continuity_b,
        scale_a: 1.0,
        scale_b: 1.0,
        crown: 0.0,
        flip_edge_b: false,
    }
}

/// Parse `features.add` for canonical `surfaceOffset` using `featureargs::SurfaceOffset`.
pub(crate) fn wire_add_surface_offset(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: SurfaceOffset =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_SURFACE_OFFSET, e))?;
    let distance = eval_length_expr(doc, &args.distance, "surfaceOffset.distance")?;
    let source = selected_surfaces(doc, eval, p, 1, KIND_SURFACE_OFFSET)?
        .remove(0)
        .geom_ref;
    let source = source.ok_or_else(|| wire_err(KIND_SURFACE_OFFSET, "a referenced surface"))?;
    let (snap, before) = (live_sources(doc, eval)?, doc.first_rolled_back());
    let op = offset_operation(&snap, &source, before, distance);
    let op = op.map_err(|e| wire_err(KIND_SURFACE_OFFSET, e))?;
    finalize_with_refs(doc, KIND_SURFACE_OFFSET, op, single_body_refs(Some(source)))
}

#[cfg(test)]
#[path = "surface_offset_tests.rs"]
mod offset_tests;
