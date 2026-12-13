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
            MeshFeatureOptions, SurfacingGeometryRef, SurfacingInputRefs, SurfacingMeshKind,
            SurfacingOperation, patch_to_triangle_mesh,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, eval_length_expr, finalize_with_mesh_options,
            finalize_with_refs, locate_named_body_feature, parse_continuity_str,
            resolve_canonical_surface, resolve_last_n_surfaces, resolve_latest_surface_input,
            single_body_refs,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FreeformBlendSpec, SurfaceEdgeSide},
        mesh::TriangleMesh,
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::featureargs::{
    BridgeSurface, FillSurface, FitSurface, KIND_BRIDGE_SURFACE, KIND_FILL_SURFACE,
    KIND_FIT_SURFACE, KIND_SURFACE_OFFSET, SurfaceOffset,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

type QuadBoundaries = (NurbsCurve3D, NurbsCurve3D, NurbsCurve3D, NurbsCurve3D);

/// Parse `features.add` for canonical `fillSurface`.
pub(crate) fn wire_add_fill_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: FillSurface =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_FILL_SURFACE, e))?;
    let cont = parse_continuity_str(&args.continuity, "fillSurface.continuity")?;
    let n_sides = validate_fill_sides(args.sides)?;
    let surfaces = resolve_last_n_surfaces(doc, eval, n_sides, KIND_FILL_SURFACE)?;
    let op = build_n_sided_fill_op(&surfaces, cont)?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs(surfaces.into_iter().map(|s| s.geom_ref)),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_FILL_SURFACE, None, op, refs)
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

fn build_n_sided_fill_op(
    surfaces: &[ResolvedSurfaceInput],
    cont: ContinuityOrder,
) -> Result<SurfacingOperation, DomainError> {
    let center = patches_centroid(surfaces);
    let raw = surfaces
        .iter()
        .map(|s| facing_boundary_curve(&s.patch, center))
        .collect::<Result<Vec<_>, _>>()?;
    let closed = close_boundary_loop(&order_boundary_loop(raw, center))?;
    let (c0, c1, d0, d1) = loop_to_square_boundaries(closed)?;
    Ok(SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown: 0.0,
        boundary_continuity: Some(cont),
    })
}

fn patches_centroid(surfaces: &[ResolvedSurfaceInput]) -> [f64; 3] {
    let n = surfaces.len().max(1) as f64;
    let sum = surfaces.iter().fold([0.0; 3], |acc, s| {
        let p = s.patch.eval(0.5, 0.5);
        [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
    });
    [sum[0] / n, sum[1] / n, sum[2] / n]
}

fn facing_boundary_curve(
    patch: &NurbsSurfacePatch,
    center: [f64; 3],
) -> Result<NurbsCurve3D, DomainError> {
    let edges = patch_boundary_curves(patch)?;
    edges
        .into_iter()
        .min_by(|a, b| dist_sq(a.eval(0.5), center).total_cmp(&dist_sq(b.eval(0.5), center)))
        .ok_or_else(|| wire_err(KIND_FILL_SURFACE, "non-empty surface boundary"))
}

fn patch_boundary_curves(patch: &NurbsSurfacePatch) -> Result<[NurbsCurve3D; 4], DomainError> {
    let nu = patch.cv_grid.len();
    let nv = patch.cv_grid.first().map_or(0, Vec::len);
    let c0: Vec<_> = (0..nu).map(|i| patch.cv_grid[i][0]).collect();
    let c1: Vec<_> = (0..nu).map(|i| patch.cv_grid[i][nv - 1]).collect();
    let d0: Vec<_> = (0..nv).map(|j| patch.cv_grid[0][j]).collect();
    let d1: Vec<_> = (0..nv).map(|j| patch.cv_grid[nu - 1][j]).collect();
    Ok([
        nurbs_from_pts(c0)?,
        nurbs_from_pts(c1)?,
        nurbs_from_pts(d0)?,
        nurbs_from_pts(d1)?,
    ])
}

fn order_boundary_loop(curves: Vec<NurbsCurve3D>, center: [f64; 3]) -> Vec<NurbsCurve3D> {
    let (ax, ay) = dominant_plane_axes(&curves, center);
    let mut indexed: Vec<(f64, NurbsCurve3D)> = curves
        .into_iter()
        .map(|c| {
            let n = c.normalized_domain();
            let mid = n.eval(0.5);
            let ang = (mid[ay] - center[ay]).atan2(mid[ax] - center[ax]);
            (ang, orient_ccw(n, center, ax, ay))
        })
        .collect();
    indexed.sort_by(|a, b| a.0.total_cmp(&b.0));
    indexed.into_iter().map(|(_, c)| c).collect()
}

fn dominant_plane_axes(curves: &[NurbsCurve3D], center: [f64; 3]) -> (usize, usize) {
    let mut spread = [0.0_f64; 3];
    for c in curves {
        let mid = c.normalized_domain().eval(0.5);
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
        reverse_nurbs(&curve)
    } else {
        curve
    }
}

fn close_boundary_loop(curves: &[NurbsCurve3D]) -> Result<Vec<NurbsCurve3D>, DomainError> {
    let n = curves.len();
    (0..n)
        .map(|k| {
            let start = midpoint3(curves[(k + n - 1) % n].eval(1.0), curves[k].eval(0.0));
            let end = midpoint3(curves[k].eval(1.0), curves[(k + 1) % n].eval(0.0));
            blend_curve_endpoints(&curves[k], start, end)
        })
        .collect()
}

fn blend_curve_endpoints(
    curve: &NurbsCurve3D,
    target_start: [f64; 3],
    target_end: [f64; 3],
) -> Result<NurbsCurve3D, DomainError> {
    let ds = sub3(target_start, curve.eval(0.0));
    let de = sub3(target_end, curve.eval(1.0));
    let last = curve.control_points.len().saturating_sub(1).max(1) as f64;
    let pts = curve
        .control_points
        .iter()
        .enumerate()
        .map(|(i, &p)| shift_endpoint(p, ds, de, (i as f64) / last))
        .collect();
    nurbs_from_pts(pts)
}

fn shift_endpoint(p: [f64; 3], ds: [f64; 3], de: [f64; 3], t: f64) -> [f64; 3] {
    [
        p[0] + (1.0 - t) * ds[0] + t * de[0],
        p[1] + (1.0 - t) * ds[1] + t * de[1],
        p[2] + (1.0 - t) * ds[2] + t * de[2],
    ]
}

fn loop_to_square_boundaries(
    loop_curves: Vec<NurbsCurve3D>,
) -> Result<QuadBoundaries, DomainError> {
    match loop_curves.len() {
        3 => triangle_square_boundaries(loop_curves),
        4 => {
            let [e0, e1, e2, e3]: [NurbsCurve3D; 4] = loop_curves
                .try_into()
                .map_err(|_| wire_err(KIND_FILL_SURFACE, "exactly 4 loop curves"))?;
            Ok((e0, reverse_nurbs(&e2), reverse_nurbs(&e3), e1))
        }
        _ => partition_n_sided_loop(&loop_curves),
    }
}

fn triangle_square_boundaries(curves: Vec<NurbsCurve3D>) -> Result<QuadBoundaries, DomainError> {
    let [e0, e1, e2]: [NurbsCurve3D; 3] = curves
        .try_into()
        .map_err(|_| wire_err(KIND_FILL_SURFACE, "exactly 3 loop curves"))?;
    let apex = e1.eval(1.0);
    Ok((
        e0,
        nurbs_from_pts(vec![apex, apex])?,
        reverse_nurbs(&e2),
        e1,
    ))
}

fn partition_n_sided_loop(curves: &[NurbsCurve3D]) -> Result<QuadBoundaries, DomainError> {
    let n = curves.len();
    let (base, rem) = (n / 4, n % 4);
    let s0 = base + usize::from(rem > 0);
    let s1 = s0 + base + usize::from(rem > 1);
    let s2 = s1 + base + usize::from(rem > 2);
    let c0 = merge_boundary_chain(&curves[0..s0])?;
    let d1 = merge_boundary_chain(&curves[s0..s1])?;
    let c1 = reverse_nurbs(&merge_boundary_chain(&curves[s1..s2])?);
    let d0 = reverse_nurbs(&merge_boundary_chain(&curves[s2..n])?);
    Ok((c0, c1, d0, d1))
}

fn merge_boundary_chain(chain: &[NurbsCurve3D]) -> Result<NurbsCurve3D, DomainError> {
    if chain.len() == 1 {
        return Ok(chain[0].clone());
    }
    let mut pts = Vec::new();
    for (idx, curve) in chain.iter().enumerate() {
        for step in usize::from(idx > 0)..=3 {
            pts.push(curve.eval((step as f64) / 3.0));
        }
    }
    nurbs_from_pts(pts)
}

fn reverse_nurbs(curve: &NurbsCurve3D) -> NurbsCurve3D {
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

fn nurbs_from_pts(pts: Vec<[f64; 3]>) -> Result<NurbsCurve3D, DomainError> {
    let deg = 3.min(pts.len().saturating_sub(1)).max(1);
    NurbsCurve3D::from_cvs(deg, pts, None).map_err(|e| wire_err(KIND_FILL_SURFACE, e))
}

fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub3(a, b);
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

fn midpoint3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        0.5 * (a[0] + b[0]),
        0.5 * (a[1] + b[1]),
        0.5 * (a[2] + b[2]),
    ]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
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
    finalize_with_mesh_options(
        doc,
        KIND_FIT_SURFACE,
        None,
        op,
        single_body_refs(geom_ref),
        opts,
    )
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
    let mut pair = resolve_last_n_surfaces(doc, eval, 2, KIND_BRIDGE_SURFACE)?;
    let (b, a) = (pair.remove(1), pair.remove(0));
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    let op = SurfacingOperation::FreeformBlend {
        spec: Box::new(default_bridge_spec(a.patch, b.patch, cont_a, cont_b)),
    };
    finalize_with_refs(doc, KIND_BRIDGE_SURFACE, None, op, refs)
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
    let resolved = resolve_latest_surface_input(doc, eval, KIND_SURFACE_OFFSET)?;
    let op = SurfacingOperation::SurfaceOffset {
        base_surface: resolved.patch,
        distance,
    };
    let refs = single_body_refs(resolved.geom_ref);
    finalize_with_refs(doc, KIND_SURFACE_OFFSET, None, op, refs)
}
