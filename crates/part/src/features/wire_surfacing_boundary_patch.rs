// SPDX-License-Identifier: GPL-2.0-only
//! Multi-edge `boundaryPatch` wire resolution and `Square` loop partitioning (#4251).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SquareBoundaryConstraint, SquareBoundaryOptions, SurfacingEvalOptions,
            SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_fill::{close_loop_edges, reverse_nurbs_curve},
        wire_surfacing_refs::{
            collect_refs, eval_length_expr_or, finalize_with_eval_options, finalize_with_refs,
            resolve_curve_input, resolve_edge_curve_and_surface,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D, align_rebuild::detach_curve_at,
        primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
    },
    vec3,
};
use oblikovati_api::wire::featureargs::{BoundaryPatch, KIND_BOUNDARY_PATCH, SurfacingEntityRef};
use oblikovati_foundation::DomainError;

type QuadBoundaries = (NurbsCurve3D, NurbsCurve3D, NurbsCurve3D, NurbsCurve3D);
type EdgeRefList = Vec<Option<SurfacingGeometryRef>>;

/// One resolved boundary curve in an N-sided loop with optional adjacent master surface edge.
pub(super) struct BoundaryLoopEdge {
    pub(super) curve: NurbsCurve3D,
    pub(super) adjacent: Option<(NurbsSurfacePatch, SurfaceBoundaryEdge)>,
    pub(super) continuity: ContinuityOrder,
    pub(super) tangent_scale: f64,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
    pub(super) reversed: bool,
}

/// Resolve multi-edge `boundaryPatch.edgeLoopRefs`, continuity options, crown, and guide rails.
pub(super) fn build_edge_loop_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &BoundaryPatch,
    edge_refs: &[String],
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let default_cont = parse_boundary_continuity(&args.condition, "boundaryPatch.condition")?;
    let conts = resolve_per_edge_conts(
        args.boundary_continuities.as_deref(),
        edge_refs.len(),
        default_cont,
    )?;
    let crown = eval_length_expr_or(doc, &args.crown, 0.0, "boundaryPatch.crown")?;
    let weight = parse_tangent_weight(args.tangent_weight)?;
    let edges = resolve_loop_edges(doc, eval, edge_refs, &conts, weight)?;
    let (rails, rail_refs) = resolve_guide_rails(doc, eval, args.guide_rail_refs.as_deref())?;
    finalize_edge_loop_patch(doc, edges, crown, rails, rail_refs)
}

fn finalize_edge_loop_patch(
    doc: &PartDocument,
    edges: Vec<BoundaryLoopEdge>,
    crown: f64,
    guide_rails: Vec<NurbsCurve3D>,
    rail_refs: EdgeRefList,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if is_single_planar_g0(&edges, crown, &guide_rails) {
        let refs = SurfacingInputRefs {
            sketch_curve_refs: collect_refs([edges[0].geom_ref.clone()]),
            ..Default::default()
        };
        let op = SurfacingOperation::SetPlanar {
            boundary: edges[0].curve.clone(),
            planarity_tol: crate::tolerances::PLANARITY_SEW_TOL,
        };
        return finalize_with_refs(doc, KIND_BOUNDARY_PATCH, None, op, refs);
    }
    let ordered = if edges.len() == 1 {
        split_closed_curve_into_quad(&edges[0])?
    } else {
        close_loop_edges(chain_edges_head_to_tail(edges), KIND_BOUNDARY_PATCH)?
    };
    let refs = build_square_input_refs(&ordered, rail_refs);
    let (op, b_opts) = loop_edges_to_square(ordered, crown, guide_rails, KIND_BOUNDARY_PATCH)?;
    let eval_opts = SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(b_opts),
    };
    finalize_with_eval_options(doc, KIND_BOUNDARY_PATCH, None, op, refs, eval_opts)
}

fn build_square_input_refs(
    ordered: &[BoundaryLoopEdge],
    rail_refs: EdgeRefList,
) -> SurfacingInputRefs {
    let direct_4 = ordered.len() == 4
        && !ordered[0].reversed
        && ordered[2].reversed
        && ordered[3].reversed
        && !ordered[1].reversed;
    if direct_4 {
        let mut curves = collect_refs([
            ordered[0].geom_ref.clone(),
            ordered[2].geom_ref.clone(),
            ordered[3].geom_ref.clone(),
            ordered[1].geom_ref.clone(),
        ]);
        if curves.len() == 4 {
            curves.extend(collect_refs(rail_refs));
            return SurfacingInputRefs {
                sketch_curve_refs: curves,
                ..Default::default()
            };
        }
    }
    let mut all = collect_refs(ordered.iter().map(|e| e.geom_ref.clone()));
    all.extend(collect_refs(rail_refs));
    SurfacingInputRefs {
        body_refs: all,
        ..Default::default()
    }
}

fn is_single_planar_g0(
    edges: &[BoundaryLoopEdge],
    crown: f64,
    guide_rails: &[NurbsCurve3D],
) -> bool {
    edges.len() == 1
        && crown.abs() <= crate::tolerances::CONFUSION_TOL
        && guide_rails.is_empty()
        && edges[0].continuity == ContinuityOrder::G0Position
        && is_closed_planar_curve(&edges[0].curve)
}

pub(super) fn parse_boundary_continuity(
    raw: &str,
    label: &str,
) -> Result<ContinuityOrder, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "free" | "g0" | "g0position" => Ok(ContinuityOrder::G0Position),
        "tangent" | "g1" | "g1tangent" => Ok(ContinuityOrder::G1Tangent),
        "curvature" | "continuous" | "smooth" | "g2" | "g2curvature" => {
            Ok(ContinuityOrder::G2Curvature)
        }
        "g3" | "g3curvaturerate" => Ok(ContinuityOrder::G3CurvatureRate),
        other => Err(wire_err(
            label,
            format!("free|g0|tangent|g1|curvature|g2|g3, got {other:?}"),
        )),
    }
}

pub(super) fn parse_tangent_weight(raw: f64) -> Result<f64, DomainError> {
    if !raw.is_finite() || raw < 0.0 {
        let msg = format!("finite non-negative tangentWeight, got {raw}");
        return Err(wire_err("boundaryPatch.tangentWeight", msg));
    }
    Ok(if raw == 0.0 { 1.0 } else { raw })
}

fn resolve_per_edge_conts(
    raw: Option<&[String]>,
    expected: usize,
    default_cont: ContinuityOrder,
) -> Result<Vec<ContinuityOrder>, DomainError> {
    let Some(list) = raw.filter(|s| !s.is_empty()) else {
        return Ok(vec![default_cont; expected]);
    };
    if list.len() != expected {
        let msg = format!(
            "length {expected} matching edgeLoopRefs, got {}",
            list.len()
        );
        return Err(wire_err("boundaryPatch.boundaryContinuities", msg));
    }
    list.iter()
        .enumerate()
        .map(|(i, s)| {
            parse_boundary_continuity(s, &format!("boundaryPatch.boundaryContinuities[{i}]"))
        })
        .collect()
}

fn resolve_key_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    label: &str,
) -> Result<crate::features::wire_surfacing_refs::ResolvedCurveInput, DomainError> {
    let sel = SurfacingEntityRef {
        reference_key: key.trim().to_owned(),
        ..Default::default()
    };
    resolve_curve_input(doc, eval, &sel, label)
}

fn resolve_loop_edges(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    edge_refs: &[String],
    conts: &[ContinuityOrder],
    tangent_scale: f64,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    let mut edges = Vec::with_capacity(edge_refs.len());
    for (key, &continuity) in edge_refs.iter().zip(conts) {
        let r = resolve_key_curve(doc, eval, key, "boundaryPatch.edgeLoopRefs")?;
        let (curve, adjacent) = resolve_edge_curve_and_surface(
            doc,
            eval,
            r.geom_ref.as_ref(),
            r.curve,
            KIND_BOUNDARY_PATCH,
        );
        edges.push(BoundaryLoopEdge {
            curve: curve.normalized_domain(),
            adjacent,
            continuity,
            tangent_scale,
            geom_ref: r.geom_ref,
            reversed: false,
        });
    }
    Ok(edges)
}

fn resolve_guide_rails(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw_refs: Option<&[String]>,
) -> Result<(Vec<NurbsCurve3D>, EdgeRefList), DomainError> {
    let keys = raw_refs.unwrap_or(&[]);
    let mut curves = Vec::with_capacity(keys.len());
    let mut refs = Vec::with_capacity(keys.len());
    for key in keys {
        let r = resolve_key_curve(doc, eval, key, "boundaryPatch.guideRailRefs")?;
        curves.push(r.curve.normalized_domain());
        refs.push(r.geom_ref);
    }
    Ok((curves, refs))
}

fn is_closed_planar_curve(curve: &NurbsCurve3D) -> bool {
    let norm = curve.normalized_domain();
    if vec3::dist(norm.eval(0.0), norm.eval(1.0)) > 1e-3 {
        return false;
    }
    let pts: Vec<[f64; 3]> = (0..16).map(|i| norm.eval((i as f64) / 16.0)).collect();
    let Some(normal) = best_plane_normal(&pts) else {
        return false;
    };
    pts.iter().all(|&p| {
        vec3::dot(vec3::sub(p, pts[0]), normal).abs() <= crate::tolerances::PLANARITY_SEW_TOL
    })
}

fn best_plane_normal(pts: &[[f64; 3]]) -> Option<[f64; 3]> {
    let p0 = *pts.first()?;
    let mut best = ([0.0; 3], 0.0_f64);
    for (i, &p1) in pts.iter().enumerate().skip(1) {
        let v1 = vec3::sub(p1, p0);
        for &p2 in pts.iter().skip(i + 1) {
            let cross = vec3::cross(v1, vec3::sub(p2, p0));
            let area = vec3::norm(cross);
            if area > best.1 {
                best = (cross, area);
            }
        }
    }
    vec3::normalize(best.0, crate::tolerances::DIRECTION_TOL)
}

fn split_closed_curve_into_quad(
    edge: &BoundaryLoopEdge,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    let norm = edge.curve.normalized_domain();
    if vec3::dist(norm.eval(0.0), norm.eval(1.0)) > 1e-2 {
        return Err(wire_err(
            KIND_BOUNDARY_PATCH,
            "single-edge boundaryPatch requires a closed curve",
        ));
    }
    let split =
        |c: &NurbsCurve3D| detach_curve_at(c, 0.5).map_err(|e| wire_err(KIND_BOUNDARY_PATCH, e));
    let (h0, h1) = split(&norm)?;
    let (q0, q1) = split(&h0.normalized_domain())?;
    let (q2, q3) = split(&h1.normalized_domain())?;
    Ok([q0, q1, q2, q3]
        .into_iter()
        .map(|c| BoundaryLoopEdge {
            curve: c.normalized_domain(),
            adjacent: edge.adjacent.clone(),
            continuity: edge.continuity,
            tangent_scale: edge.tangent_scale,
            geom_ref: edge.geom_ref.clone(),
            reversed: true,
        })
        .collect())
}

fn chain_edges_head_to_tail(mut edges: Vec<BoundaryLoopEdge>) -> Vec<BoundaryLoopEdge> {
    if edges.len() <= 2 {
        return edges;
    }
    orient_seed_edge(&mut edges);
    let mut ordered = vec![edges.remove(0)];
    while let Some(last) = ordered.last() {
        if edges.is_empty() {
            break;
        }
        let (idx, rev) = closest_next_edge(&edges, last.curve.eval(1.0));
        let mut next = edges.remove(idx);
        if rev {
            next.curve = reverse_nurbs_curve(&next.curve);
            next.reversed = !next.reversed;
        }
        ordered.push(next);
    }
    ordered
}

fn orient_seed_edge(edges: &mut [BoundaryLoopEdge]) {
    let min_d = |pt| {
        edges[1..]
            .iter()
            .map(|e| vec3::dist(pt, e.curve.eval(0.0)).min(vec3::dist(pt, e.curve.eval(1.0))))
            .fold(f64::INFINITY, f64::min)
    };
    if min_d(edges[0].curve.eval(0.0)) + crate::tolerances::DIRECTION_TOL
        < min_d(edges[0].curve.eval(1.0))
    {
        edges[0].curve = reverse_nurbs_curve(&edges[0].curve);
        edges[0].reversed = !edges[0].reversed;
    }
}

fn closest_next_edge(edges: &[BoundaryLoopEdge], tail: [f64; 3]) -> (usize, bool) {
    let mut best = (0usize, false, f64::INFINITY);
    for (idx, e) in edges.iter().enumerate() {
        let (ds, de) = (
            vec3::dist(tail, e.curve.eval(0.0)),
            vec3::dist(tail, e.curve.eval(1.0)),
        );
        if ds < best.2 {
            best = (idx, false, ds);
        }
        if de < best.2 {
            best = (idx, true, de);
        }
    }
    (best.0, best.1)
}

/// Build a `SurfacingOperation::Square` and `SquareBoundaryOptions` from ordered loop edges.
pub(super) fn loop_edges_to_square(
    edges: Vec<BoundaryLoopEdge>,
    crown: f64,
    guide_rails: Vec<NurbsCurve3D>,
    label: &str,
) -> Result<(SurfacingOperation, SquareBoundaryOptions), DomainError> {
    let max_cont = edges
        .iter()
        .map(|e| e.continuity)
        .max_by_key(|c| c.minimum_cross_degree())
        .unwrap_or(ContinuityOrder::G0Position);
    let ((c0, c1, d0, d1), constraints) = match edges.len() {
        2 => two_edge_square(edges, label)?,
        3 => three_edge_square(edges, label)?,
        _ => n_edge_square(&edges, label)?,
    };
    let op = SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown,
        boundary_continuity: Some(max_cont),
    };
    let opts = SquareBoundaryOptions {
        constraints,
        guide_rails,
        guide_rail_refs: Vec::new(),
    };
    Ok((op, opts))
}

fn constraint_for(
    edge: &BoundaryLoopEdge,
    slave_edge: SurfaceBoundaryEdge,
) -> Option<SquareBoundaryConstraint> {
    let (master_surface, master_edge) = edge.adjacent.as_ref()?;
    Some(SquareBoundaryConstraint {
        slave_edge,
        master_surface: master_surface.clone(),
        master_edge: *master_edge,
        continuity: edge.continuity,
        tangent_scale: edge.tangent_scale,
        param_range: None,
        master_ref: None,
    })
}

fn two_edge_square(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    let [e0, e1]: [BoundaryLoopEdge; 2] = edges
        .try_into()
        .map_err(|_| wire_err(label, "2 loop curves"))?;
    let (c0, e1n) = (e0.curve.normalized_domain(), e1.curve.normalized_domain());
    let fwd = vec3::dist(c0.eval(0.0), e1n.eval(0.0)) + vec3::dist(c0.eval(1.0), e1n.eval(1.0));
    let rev = vec3::dist(c0.eval(0.0), e1n.eval(1.0)) + vec3::dist(c0.eval(1.0), e1n.eval(0.0));
    let c1 = if rev + crate::tolerances::DIRECTION_TOL < fwd {
        reverse_nurbs_curve(&e1n)
    } else {
        e1n
    };
    let (d0, d1) = (
        NurbsCurve3D::line(c0.eval(0.0), c1.eval(0.0)),
        NurbsCurve3D::line(c0.eval(1.0), c1.eval(1.0)),
    );
    let cs = [
        (&e0, SurfaceBoundaryEdge::VMin),
        (&e1, SurfaceBoundaryEdge::VMax),
    ]
    .into_iter()
    .filter_map(|(e, s)| constraint_for(e, s))
    .collect();
    Ok(((c0, c1, d0, d1), cs))
}

fn three_edge_square(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    let [e0, e1, e2]: [BoundaryLoopEdge; 3] = edges
        .try_into()
        .map_err(|_| wire_err(label, "3 loop curves"))?;
    let apex = e1.curve.eval(1.0);
    let c1 = NurbsCurve3D::from_cvs(1, vec![apex, apex], None).map_err(|e| wire_err(label, e))?;
    let cs = [
        (&e0, SurfaceBoundaryEdge::VMin),
        (&e1, SurfaceBoundaryEdge::UMax),
        (&e2, SurfaceBoundaryEdge::UMin),
    ]
    .into_iter()
    .filter_map(|(e, s)| constraint_for(e, s))
    .collect();
    Ok(((e0.curve, c1, reverse_nurbs_curve(&e2.curve), e1.curve), cs))
}

fn n_edge_square(
    edges: &[BoundaryLoopEdge],
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    let (n, base, rem) = (edges.len(), edges.len() / 4, edges.len() % 4);
    let (s0, s1) = (
        base + usize::from(rem > 0),
        2 * base + usize::from(rem > 0) + usize::from(rem > 1),
    );
    let s2 = s1 + base + usize::from(rem > 2);
    let groups = [
        (&edges[0..s0], SurfaceBoundaryEdge::VMin),
        (&edges[s0..s1], SurfaceBoundaryEdge::UMax),
        (&edges[s1..s2], SurfaceBoundaryEdge::VMax),
        (&edges[s2..n], SurfaceBoundaryEdge::UMin),
    ];
    let quad = (
        merge_edge_chain(groups[0].0, label)?,
        reverse_nurbs_curve(&merge_edge_chain(groups[2].0, label)?),
        reverse_nurbs_curve(&merge_edge_chain(groups[3].0, label)?),
        merge_edge_chain(groups[1].0, label)?,
    );
    let cs = groups
        .into_iter()
        .filter(|(g, _)| g.len() == 1)
        .filter_map(|(g, side)| constraint_for(&g[0], side))
        .collect();
    Ok((quad, cs))
}

fn merge_edge_chain(chain: &[BoundaryLoopEdge], label: &str) -> Result<NurbsCurve3D, DomainError> {
    if chain.len() == 1 {
        return Ok(chain[0].curve.clone());
    }
    let mut pts = Vec::new();
    for (idx, edge) in chain.iter().enumerate() {
        for step in usize::from(idx > 0)..=3 {
            pts.push(edge.curve.eval((step as f64) / 3.0));
        }
    }
    let deg = 3.min(pts.len().saturating_sub(1)).max(1);
    NurbsCurve3D::from_cvs(deg, pts, None).map_err(|e| wire_err(label, e))
}
