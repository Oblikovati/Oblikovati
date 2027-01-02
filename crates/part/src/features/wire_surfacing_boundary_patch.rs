// SPDX-License-Identifier: GPL-2.0-only
//! Multi-edge `boundaryPatch` wire resolution and `Square` loop partitioning (#4251).

#[path = "wire_surfacing_boundary_chain.rs"]
mod chain;
#[path = "wire_surfacing_boundary_kinds.rs"]
mod kinds;
#[path = "wire_surfacing_loop_close.rs"]
mod loop_close;

pub(super) use chain::loop_edges_to_square;
pub(super) use kinds::implied;
pub(super) use loop_close::close_loop_edges;

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingEvalOptions, SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
            to_edge_side,
        },
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_fill::reverse_nurbs_curve,
        wire_surfacing_refs::{
            AdjacentSurface, collect_refs, eval_length_expr_or, finalize_with_eval_options,
            finalize_with_refs, resolve_curve_input, resolve_edge_curve_and_surface,
            resolve_sketch_item,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        advanced_ops::{closed_loops, is_closed_curve},
        align_rebuild::detach_curve_at,
        fillets_blends::extract_edge_curve,
    },
    tolerances::{CONFUSION_TOL, DIRECTION_TOL, PLANARITY_SEW_TOL, SPATIAL_CLOSURE_TOL_CM},
    vec3,
};
use oblikovati_api::wire::featureargs::{BoundaryPatch, KIND_BOUNDARY_PATCH, SurfacingEntityRef};
use oblikovati_foundation::DomainError;

type QuadBoundaries = (NurbsCurve3D, NurbsCurve3D, NurbsCurve3D, NurbsCurve3D);
type EdgeRefList = Vec<Option<SurfacingGeometryRef>>;

/// One resolved boundary curve in an N-sided loop with optional adjacent master surface edge.
pub(super) struct BoundaryLoopEdge {
    pub(super) curve: NurbsCurve3D,
    pub(super) adjacent: Option<AdjacentSurface>,
    pub(super) continuity: ContinuityOrder,
    pub(super) tangent_scale: f64,
    pub(super) geom_ref: Option<SurfacingGeometryRef>,
    pub(super) master_param_range: Option<[f64; 2]>,
}

/// Resolve multi-edge `boundaryPatch.edgeLoopRefs`, continuity options, crown, and guide rails.
pub(super) fn build_edge_loop_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &BoundaryPatch,
    edge_refs: &[String],
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let default_cont = parse_boundary_continuity(&args.condition, "boundaryPatch.condition")?;
    let own = args.boundary_continuities.as_deref();
    let conts = resolve_per_edge_conts(own, edge_refs.len(), default_cont)?;
    let crown = eval_length_expr_or(doc, &args.crown, 0.0, "boundaryPatch.crown")?;
    let weight = parse_tangent_weight(args.tangent_weight)?;
    let edges = resolve_loop_edges(doc, eval, edge_refs, &conts, weight)?;
    if own.is_some() {
        kinds::require_free_curves(&edges)?;
    }
    let (rails, rail_refs) = resolve_guide_rails(doc, eval, args.guide_rail_refs.as_deref())?;
    let (name, made) = finalize_edge_loop_patch(doc, edges, crown, rails, rail_refs)?;
    Ok((name, with_planar_rule(made, args.require_planar)?))
}

/// Record that the boundary must be planar, and refuse it when it is not.
fn with_planar_rule(
    made: PartFeatureDefinition,
    is_required: bool,
) -> Result<PartFeatureDefinition, DomainError> {
    match made {
        PartFeatureDefinition::Surfacing(surface) if is_required => {
            let surface = surface.with_planar_boundary();
            let surface =
                surface.map_err(|cause| wire_err("boundaryPatch.requirePlanar", cause))?;
            Ok(PartFeatureDefinition::Surfacing(Box::new(surface)))
        }
        other => Ok(other),
    }
}

fn finalize_edge_loop_patch(
    doc: &PartDocument,
    edges: Vec<BoundaryLoopEdge>,
    crown: f64,
    guide_rails: Vec<NurbsCurve3D>,
    rail_refs: EdgeRefList,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    if let Some(loops) = planar_loops(&edges, crown, &guide_rails)? {
        return finalize_planar_edge_patch(doc, &edges, loops);
    }
    let single = edges.len() == 1;
    let ordered = order_loop_for_patch(edges)?;
    let rrefs = collect_refs(rail_refs);
    let refs = build_square_input_refs(&ordered, &rrefs, single);
    let orders = edge_orders(&ordered, &refs);
    let (op, mut b) =
        loop_edges_to_square(ordered, crown, guide_rails, rrefs, KIND_BOUNDARY_PATCH)?;
    b.edge_orders = orders;
    finalize_with_eval_options(doc, KIND_BOUNDARY_PATCH, op, refs, boundary_eval_options(b))
}

fn boundary_eval_options(
    b: crate::feature::surfacing_feature::SquareBoundaryOptions,
) -> SurfacingEvalOptions {
    SurfacingEvalOptions {
        mesh_options: None,
        boundary_options: Some(b),
    }
}

fn finalize_planar_edge_patch(
    doc: &PartDocument,
    edges: &[BoundaryLoopEdge],
    (boundary, more_loops): (NurbsCurve3D, Vec<NurbsCurve3D>),
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs(edges.iter().map(|edge| edge.geom_ref.clone())),
        ..Default::default()
    };
    let op = SurfacingOperation::SetPlanar {
        boundary,
        more_loops,
        planarity_tol: PLANARITY_SEW_TOL,
    };
    finalize_with_refs(doc, KIND_BOUNDARY_PATCH, op, refs)
}

fn order_loop_for_patch(
    edges: Vec<BoundaryLoopEdge>,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    if edges.len() == 1 {
        split_closed_curve_into_quad(&edges[0])
    } else {
        close_loop_edges(chain_edges_head_to_tail(edges), KIND_BOUNDARY_PATCH)
    }
}

fn build_square_input_refs(
    ordered: &[BoundaryLoopEdge],
    rail_refs: &[SurfacingGeometryRef],
    single_closed: bool,
) -> SurfacingInputRefs {
    if let Some(curves) = quad_sketch_curve_refs(ordered, rail_refs, single_closed) {
        return SurfacingInputRefs {
            sketch_curve_refs: curves,
            ..Default::default()
        };
    }
    let mut all = collect_refs(ordered.iter().map(|e| e.geom_ref.clone()));
    all.extend(rail_refs.iter().cloned());
    SurfacingInputRefs {
        body_refs: all,
        ..Default::default()
    }
}

/// The continuity of each edge in the order that the references of the feature have.
fn edge_orders(ordered: &[BoundaryLoopEdge], refs: &SurfacingInputRefs) -> Vec<ContinuityOrder> {
    let all = refs.sketch_curve_refs.iter().chain(&refs.body_refs);
    let of = |reference: &SurfacingGeometryRef| {
        let mut edges = ordered.iter();
        let edge = edges.find(|edge| edge.geom_ref.as_ref() == Some(reference));
        edge.map(|edge| edge.continuity)
    };
    all.map_while(of).collect()
}

fn quad_sketch_curve_refs(
    ordered: &[BoundaryLoopEdge],
    rail_refs: &[SurfacingGeometryRef],
    single_closed: bool,
) -> Option<Vec<SurfacingGeometryRef>> {
    if single_closed || ordered.len() != 4 || ordered.iter().any(|e| e.adjacent.is_some()) {
        return None;
    }
    let mut curves = collect_refs([
        ordered[0].geom_ref.clone(),
        ordered[2].geom_ref.clone(),
        ordered[3].geom_ref.clone(),
        ordered[1].geom_ref.clone(),
    ]);
    if curves.len() != 4 {
        return None;
    }
    curves.extend(rail_refs.iter().cloned());
    Some(curves)
}

/// The closed loops of the edges, or no loop for the sides of an open patch.
fn loops_of_edges(edges: &[BoundaryLoopEdge]) -> Result<Vec<NurbsCurve3D>, DomainError> {
    let curves: Vec<_> = edges.iter().map(|edge| edge.curve.clone()).collect();
    let loops = closed_loops(&curves);
    if loops.is_none() && curves.iter().any(is_closed_curve) {
        let subject = format!("boundaryPatch with a closed curve in {} edges", edges.len());
        return Err(wire_err(
            subject,
            "only closed loops, or the edges of one loop",
        ));
    }
    Ok(loops.unwrap_or_default())
}

/// The first loop and the other loops of a planar surface. `None` when the edges are the sides of
/// one patch. Several loops can only make a planar surface.
fn planar_loops(
    edges: &[BoundaryLoopEdge],
    crown: f64,
    guide_rails: &[NurbsCurve3D],
) -> Result<Option<(NurbsCurve3D, Vec<NurbsCurve3D>)>, DomainError> {
    let mut loops = loops_of_edges(edges)?.into_iter();
    let (Some(first), others) = (loops.next(), loops.collect::<Vec<_>>()) else {
        return Ok(None);
    };
    let is_position = |edge: &BoundaryLoopEdge| edge.continuity == ContinuityOrder::G0Position;
    let is_plain =
        crown.abs() <= CONFUSION_TOL && guide_rails.is_empty() && edges.iter().all(is_position);
    if !others.is_empty() && !is_plain {
        let subject = format!("boundaryPatch with {} closed loops", others.len() + 1);
        let expected = "G0, no crown, and no guide rail, or the edges of one loop";
        return Err(wire_err(subject, expected));
    }
    let is_disc = is_plain && edges.len() == 1 && is_closed_planar_curve(&first);
    Ok((is_disc || !others.is_empty()).then_some((first, others)))
}

const CONTINUITIES: &str = "free|g0|tangent|g1|curvature|g2|g3|impliedTangent|impliedCurvature";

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
        "impliedtangent" => Ok(ContinuityOrder::ImpliedTangent),
        "impliedcurvature" => Ok(ContinuityOrder::ImpliedCurvature),
        other => Err(wire_err(label, format!("{CONTINUITIES}, got {other:?}"))),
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
    let parse = |(i, s): (usize, &String)| {
        parse_boundary_continuity(s, &format!("boundaryPatch.boundaryContinuities[{i}]"))
    };
    list.iter().enumerate().map(parse).collect()
}

fn resolve_key_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    label: &str,
) -> Result<crate::features::wire_surfacing_refs::ResolvedCurveInput, DomainError> {
    if let Some(curve) = resolve_sketch_item(doc, key.trim(), label) {
        return curve;
    }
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
    edge_refs
        .iter()
        .zip(conts)
        .map(|(key, &cont)| resolve_one_loop_edge(doc, eval, key, cont, tangent_scale))
        .collect()
}

fn resolve_one_loop_edge(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    key: &str,
    continuity: ContinuityOrder,
    tangent_scale: f64,
) -> Result<BoundaryLoopEdge, DomainError> {
    let r = resolve_key_curve(doc, eval, key, "boundaryPatch.edgeLoopRefs")?;
    let (curve, adjacent) = resolve_edge_curve_and_surface(doc, eval, r.geom_ref.as_ref(), r.curve);
    Ok(BoundaryLoopEdge {
        curve: curve.normalized_domain(),
        adjacent,
        continuity,
        tangent_scale,
        geom_ref: r.geom_ref,
        master_param_range: None,
    })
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
    if !is_closed_curve(curve) {
        return false;
    }
    let norm = curve.normalized_domain();
    let pts: Vec<[f64; 3]> = (0..16).map(|i| norm.eval((i as f64) / 16.0)).collect();
    let Some(normal) = best_plane_normal(&pts) else {
        return false;
    };
    pts.iter()
        .all(|&p| vec3::dot(vec3::sub(p, pts[0]), normal).abs() <= PLANARITY_SEW_TOL)
}

fn best_plane_normal(pts: &[[f64; 3]]) -> Option<[f64; 3]> {
    let p0 = *pts.first()?;
    let mut best = ([0.0; 3], 0.0_f64);
    for (i, &p1) in pts.iter().enumerate().skip(1) {
        update_best_cross(p0, vec3::sub(p1, p0), &pts[(i + 1)..], &mut best);
    }
    vec3::normalize(best.0, DIRECTION_TOL)
}

fn update_best_cross(p0: [f64; 3], v1: [f64; 3], rest: &[[f64; 3]], best: &mut ([f64; 3], f64)) {
    for &p2 in rest {
        let cross = vec3::cross(v1, vec3::sub(p2, p0));
        let area = vec3::norm(cross);
        if area > best.1 {
            *best = (cross, area);
        }
    }
}

fn split_closed_curve_into_quad(
    edge: &BoundaryLoopEdge,
) -> Result<Vec<BoundaryLoopEdge>, DomainError> {
    let norm = edge.curve.normalized_domain();
    if vec3::dist(norm.eval(0.0), norm.eval(1.0)) > SPATIAL_CLOSURE_TOL_CM {
        return Err(wire_err(
            KIND_BOUNDARY_PATCH,
            "single-edge boundaryPatch requires a closed curve",
        ));
    }
    let quarters = split_curve_quarters(&norm)?;
    let ranges = closed_quarter_master_ranges(&norm, edge.adjacent.as_ref());
    Ok(quarters
        .into_iter()
        .zip(ranges)
        .map(|(c, r)| quad_sub_edge(edge, c, r))
        .collect())
}

fn split_curve_quarters(norm: &NurbsCurve3D) -> Result<[NurbsCurve3D; 4], DomainError> {
    let split =
        |c: &NurbsCurve3D| detach_curve_at(c, 0.5).map_err(|e| wire_err(KIND_BOUNDARY_PATCH, e));
    let (h0, h1) = split(norm)?;
    let (q0, q1) = split(&h0.normalized_domain())?;
    let (q2, q3) = split(&h1.normalized_domain())?;
    Ok([q0, q1, q2, q3])
}

fn closed_quarter_master_ranges(
    norm: &NurbsCurve3D,
    adjacent: Option<&AdjacentSurface>,
) -> [[f64; 2]; 4] {
    let fwd = [[0.0, 0.25], [0.25, 0.5], [0.5, 0.75], [0.75, 1.0]];
    let Some(adj) = adjacent else {
        return fwd;
    };
    let Ok(mb) = extract_edge_curve(&adj.patch, to_edge_side(adj.edge)) else {
        return fwd;
    };
    let q = norm.eval(0.25);
    if vec3::dist(q, mb.eval(0.75)) + CONFUSION_TOL < vec3::dist(q, mb.eval(0.25)) {
        return [[0.75, 1.0], [0.5, 0.75], [0.25, 0.5], [0.0, 0.25]];
    }
    fwd
}

fn quad_sub_edge(
    edge: &BoundaryLoopEdge,
    curve: NurbsCurve3D,
    master_range: [f64; 2],
) -> BoundaryLoopEdge {
    BoundaryLoopEdge {
        curve: curve.normalized_domain(),
        adjacent: edge.adjacent.clone(),
        continuity: edge.continuity,
        tangent_scale: edge.tangent_scale,
        geom_ref: edge.geom_ref.clone(),
        master_param_range: Some(master_range),
    }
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
    if min_d(edges[0].curve.eval(0.0)) + CONFUSION_TOL < min_d(edges[0].curve.eval(1.0)) {
        edges[0].curve = reverse_nurbs_curve(&edges[0].curve);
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
