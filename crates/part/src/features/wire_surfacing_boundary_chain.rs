// SPDX-License-Identifier: GPL-2.0-only
//! Exact piecewise NURBS chain joining (`join_edge_curves_exact`) and `Square`
//! multi-edge partitioning (`2..=8` edges) preserving per-sub-segment constraints (#4251).

use super::{BoundaryLoopEdge, QuadBoundaries};
use crate::{
    feature::surfacing_feature::{
        SquareBoundaryConstraint, SquareBoundaryOptions, SurfacingGeometryRef, SurfacingOperation,
    },
    features::{wire_helpers::wire_err, wire_surfacing_fill::reverse_nurbs_curve},
    surfacing::{
        ContinuityOrder, NurbsCurve3D, align_rebuild::elevate_curve_degree,
        symmetry::SurfaceBoundaryEdge,
    },
    tolerances::{CONFUSION_TOL, DIRECTION_TOL, MIN_NURBS_WEIGHT_TOL, SINGULARITY_TOL},
    vec3,
};
use oblikovati_foundation::DomainError;

/// Build a `SurfacingOperation::Square` and `SquareBoundaryOptions` from ordered loop edges.
pub(in crate::features) fn loop_edges_to_square(
    edges: Vec<BoundaryLoopEdge>,
    crown: f64,
    guide_rails: Vec<NurbsCurve3D>,
    guide_rail_refs: Vec<SurfacingGeometryRef>,
    label: &str,
) -> Result<(SurfacingOperation, SquareBoundaryOptions), DomainError> {
    let cont = Some(max_edge_continuity(&edges));
    let (quad, constraints) = partition_loop_to_quad(edges, label)?;
    let op = square_op_from_quad(quad, crown, cont);
    let opts = SquareBoundaryOptions {
        constraints,
        guide_rails,
        guide_rail_refs,
    };
    Ok((op, opts))
}

fn square_op_from_quad(
    (c0, c1, d0, d1): QuadBoundaries,
    crown: f64,
    boundary_continuity: Option<ContinuityOrder>,
) -> SurfacingOperation {
    SurfacingOperation::Square {
        c0,
        c1,
        d0,
        d1,
        crown,
        boundary_continuity,
    }
}

fn max_edge_continuity(edges: &[BoundaryLoopEdge]) -> ContinuityOrder {
    edges
        .iter()
        .map(|e| e.continuity)
        .max_by_key(|c| c.minimum_cross_degree())
        .unwrap_or(ContinuityOrder::G0Position)
}

fn partition_loop_to_quad(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    match edges.len() {
        2 => two_edge_square(edges, label),
        3 => three_edge_square(edges, label),
        _ => n_edge_square(&edges, label),
    }
}

fn constraint_for(
    edge: &BoundaryLoopEdge,
    slave_edge: SurfaceBoundaryEdge,
    param_range: Option<[f64; 2]>,
) -> Option<SquareBoundaryConstraint> {
    let adj = edge.adjacent.as_ref()?;
    Some(SquareBoundaryConstraint {
        slave_edge,
        master_surface: adj.patch.clone(),
        master_edge: adj.edge,
        continuity: edge.continuity,
        tangent_scale: edge.tangent_scale,
        param_range,
        master_ref: adj.geom_ref.clone(),
    })
}

fn two_edge_square(
    edges: Vec<BoundaryLoopEdge>,
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    let [e0, e1]: [BoundaryLoopEdge; 2] = edges
        .try_into()
        .map_err(|_| wire_err(label, "2 loop curves"))?;
    let c0 = e0.curve.normalized_domain();
    let c1 = orient_opposing_curve(&c0, &e1.curve.normalized_domain());
    let d0 = NurbsCurve3D::line(c0.eval(0.0), c1.eval(0.0));
    let d1 = NurbsCurve3D::line(c0.eval(1.0), c1.eval(1.0));
    let cs = [
        (&e0, SurfaceBoundaryEdge::VMin),
        (&e1, SurfaceBoundaryEdge::VMax),
    ]
    .into_iter()
    .filter_map(|(e, s)| constraint_for(e, s, None))
    .collect();
    Ok(((c0, c1, d0, d1), cs))
}

fn orient_opposing_curve(c0: &NurbsCurve3D, e1: &NurbsCurve3D) -> NurbsCurve3D {
    let fwd = vec3::dist(c0.eval(0.0), e1.eval(0.0)) + vec3::dist(c0.eval(1.0), e1.eval(1.0));
    let rev = vec3::dist(c0.eval(0.0), e1.eval(1.0)) + vec3::dist(c0.eval(1.0), e1.eval(0.0));
    if rev + CONFUSION_TOL < fwd {
        reverse_nurbs_curve(e1)
    } else {
        e1.clone()
    }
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
    .filter_map(|(e, s)| constraint_for(e, s, None))
    .collect();
    Ok(((e0.curve, c1, reverse_nurbs_curve(&e2.curve), e1.curve), cs))
}

fn n_edge_square(
    edges: &[BoundaryLoopEdge],
    label: &str,
) -> Result<(QuadBoundaries, Vec<SquareBoundaryConstraint>), DomainError> {
    let rotated = rotate_to_sharpest_corners(edges);
    let groups = split_at_corners(&rotated.0, rotated.1);
    let specs = quad_side_specs(groups);
    let (mut curves, mut cs) = (Vec::with_capacity(4), Vec::new());
    for (g, side, rev) in specs {
        let (crv, ranges) = join_edge_curves_exact(g, label)?;
        curves.push(if rev { reverse_nurbs_curve(&crv) } else { crv });
        push_group_constraints(g, &ranges, side, rev, &mut cs);
    }
    let [c0, d1, c1, d0]: [NurbsCurve3D; 4] = curves.try_into().expect("4 sides");
    Ok(((c0, c1, d0, d1), cs))
}

fn quad_side_specs<'a>(
    g: [&'a [&'a BoundaryLoopEdge]; 4],
) -> [(&'a [&'a BoundaryLoopEdge], SurfaceBoundaryEdge, bool); 4] {
    [
        (g[0], SurfaceBoundaryEdge::VMin, false),
        (g[1], SurfaceBoundaryEdge::UMax, false),
        (g[2], SurfaceBoundaryEdge::VMax, true),
        (g[3], SurfaceBoundaryEdge::UMin, true),
    ]
}

fn rotate_to_sharpest_corners(edges: &[BoundaryLoopEdge]) -> (Vec<&BoundaryLoopEdge>, [usize; 3]) {
    let corners = choose_four_corners(edges);
    let n = edges.len();
    let ordered = (0..n).map(|i| &edges[(corners[0] + i) % n]).collect();
    let splits = [
        corners[1] - corners[0],
        corners[2] - corners[0],
        corners[3] - corners[0],
    ];
    (ordered, splits)
}

fn split_at_corners<'a>(
    edges: &'a [&'a BoundaryLoopEdge],
    [s0, s1, s2]: [usize; 3],
) -> [&'a [&'a BoundaryLoopEdge]; 4] {
    [&edges[0..s0], &edges[s0..s1], &edges[s1..s2], &edges[s2..]]
}

fn choose_four_corners(edges: &[BoundaryLoopEdge]) -> [usize; 4] {
    let n = edges.len();
    if n <= 4 {
        return [0, 1, 2, 3];
    }
    let cos_turns = vertex_turn_cosines(edges);
    if n > 12 {
        return top_four_sharpest(&cos_turns);
    }
    best_corner_quadruple(&cos_turns)
}

fn vertex_turn_cosines(edges: &[BoundaryLoopEdge]) -> Vec<f64> {
    let n = edges.len();
    (0..n)
        .map(|k| {
            let prev = &edges[(k + n - 1) % n].curve;
            let next = &edges[k].curve;
            let t_in = vec3::normalize(prev.d1(prev.domain().1), DIRECTION_TOL);
            let t_out = vec3::normalize(next.d1(next.domain().0), DIRECTION_TOL);
            match (t_in, t_out) {
                (Some(a), Some(b)) => vec3::dot(a, b),
                _ => 0.0,
            }
        })
        .collect()
}

fn best_corner_quadruple(cos_turns: &[f64]) -> [usize; 4] {
    let n = cos_turns.len();
    let mut best = (f64::INFINITY, [0, 1, 2, 3]);
    for c0 in 0..n {
        for c1 in (c0 + 1)..n {
            for c2 in (c1 + 1)..n {
                for c3 in (c2 + 1)..n {
                    let score = quadruple_score(cos_turns, [c0, c1, c2, c3]);
                    if score < best.0 {
                        best = (score, [c0, c1, c2, c3]);
                    }
                }
            }
        }
    }
    best.1
}

fn quadruple_score(cos_turns: &[f64], [c0, c1, c2, c3]: [usize; 4]) -> f64 {
    let n = cos_turns.len();
    let lens = [c1 - c0, c2 - c1, c3 - c2, n + c0 - c3];
    let mean = n as f64 / 4.0;
    let var: f64 = lens.iter().map(|&l| (l as f64 - mean).powi(2)).sum();
    let opp = (lens[0] as f64 - lens[2] as f64).powi(2) + (lens[1] as f64 - lens[3] as f64).powi(2);
    let smooth = cos_turns[c0] + cos_turns[c1] + cos_turns[c2] + cos_turns[c3];
    smooth + 0.001 * (var + 0.5 * opp)
}

fn top_four_sharpest(cos_turns: &[f64]) -> [usize; 4] {
    let mut idx: Vec<usize> = (0..cos_turns.len()).collect();
    idx.sort_by(|&a, &b| cos_turns[a].total_cmp(&cos_turns[b]));
    let mut out = [idx[0], idx[1], idx[2], idx[3]];
    out.sort_unstable();
    out
}

fn push_group_constraints(
    group: &[&BoundaryLoopEdge],
    ranges: &[[f64; 2]],
    side: SurfaceBoundaryEdge,
    reversed: bool,
    out: &mut Vec<SquareBoundaryConstraint>,
) {
    let single = group.len() == 1;
    for (edge, &[a, b]) in group.iter().zip(ranges) {
        let range = (!single).then_some(if reversed { [1.0 - b, 1.0 - a] } else { [a, b] });
        if let Some(c) = constraint_for(edge, side, range) {
            out.push(c);
        }
    }
}

/// Join one or more head-to-tail NURBS edge curves into an exact `C^0` piecewise NURBS curve,
/// returning the joined curve and each segment's normalized parameter sub-interval `[t_j, t_{j+1}]`.
pub(super) fn join_edge_curves_exact(
    edges: &[&BoundaryLoopEdge],
    label: &str,
) -> Result<(NurbsCurve3D, Vec<[f64; 2]>), DomainError> {
    if edges.len() == 1 {
        return Ok((edges[0].curve.normalized_domain(), vec![[0.0, 1.0]]));
    }
    let max_deg = edges.iter().map(|e| e.curve.degree).max().unwrap_or(1);
    let elevated = elevate_chain_to_degree(edges, max_deg, label)?;
    let ranges = arc_length_ranges(&elevated);
    let cvs = concat_chain_cvs(&elevated);
    let weights = concat_chain_weights(&elevated);
    let knots = concat_chain_knots(&elevated, &ranges, max_deg);
    let curve = NurbsCurve3D::from_explicit(max_deg, cvs, weights, knots)
        .map_err(|e| wire_err(label, e))?;
    Ok((curve, ranges))
}

fn elevate_chain_to_degree(
    edges: &[&BoundaryLoopEdge],
    target_deg: usize,
    label: &str,
) -> Result<Vec<NurbsCurve3D>, DomainError> {
    edges
        .iter()
        .map(|e| {
            let norm = e.curve.normalized_domain();
            if norm.degree < target_deg {
                elevate_curve_degree(&norm, target_deg).map_err(|err| wire_err(label, err))
            } else {
                Ok(norm)
            }
        })
        .collect()
}

fn arc_length_ranges(curves: &[NurbsCurve3D]) -> Vec<[f64; 2]> {
    let lens: Vec<f64> = curves.iter().map(approx_curve_length).collect();
    let total: f64 = lens.iter().sum();
    let k = curves.len();
    if total <= SINGULARITY_TOL || lens.iter().any(|&l| l <= SINGULARITY_TOL) {
        return (0..k)
            .map(|j| [j as f64 / k as f64, (j + 1) as f64 / k as f64])
            .collect();
    }
    let mut acc = 0.0;
    lens.iter()
        .enumerate()
        .map(|(j, &len)| {
            let t0 = acc / total;
            acc += len;
            let t1 = if j + 1 == k { 1.0 } else { acc / total };
            [t0, t1]
        })
        .collect()
}

fn approx_curve_length(curve: &NurbsCurve3D) -> f64 {
    let (a, b) = curve.domain();
    let steps = 16usize;
    let mut prev = curve.eval(a);
    let mut sum = 0.0;
    for i in 1..=steps {
        let cur = curve.eval(a + (b - a) * (i as f64 / steps as f64));
        sum += vec3::dist(prev, cur);
        prev = cur;
    }
    sum
}

fn concat_chain_cvs(curves: &[NurbsCurve3D]) -> Vec<[f64; 3]> {
    let mut cvs = curves[0].control_points.clone();
    for c in &curves[1..] {
        cvs.extend_from_slice(&c.control_points[1..]);
    }
    cvs
}

fn concat_chain_weights(curves: &[NurbsCurve3D]) -> Option<Vec<f64>> {
    if !curves.iter().any(|c| c.weights.is_some()) {
        return None;
    }
    let mut ws = curve_weights(&curves[0]);
    for c in &curves[1..] {
        let cw = curve_weights(c);
        let prev = *ws.last().unwrap_or(&1.0);
        let scale = if cw[0].abs() > MIN_NURBS_WEIGHT_TOL {
            prev / cw[0]
        } else {
            1.0
        };
        ws.extend(cw[1..].iter().map(|&w| w * scale));
    }
    Some(ws)
}

fn curve_weights(c: &NurbsCurve3D) -> Vec<f64> {
    c.weights
        .clone()
        .unwrap_or_else(|| vec![1.0; c.control_points.len()])
}

fn concat_chain_knots(curves: &[NurbsCurve3D], ranges: &[[f64; 2]], deg: usize) -> Vec<f64> {
    let mut knots = vec![0.0; deg + 1];
    for (j, (c, &[t0, t1])) in curves.iter().zip(ranges).enumerate() {
        let (a, b) = c.domain();
        let span = (b - a).max(SINGULARITY_TOL);
        let interior = &c.knots[(deg + 1)..c.control_points.len()];
        knots.extend(interior.iter().map(|&u| t0 + ((u - a) / span) * (t1 - t0)));
        let mult = if j + 1 < curves.len() { deg } else { deg + 1 };
        knots.extend(std::iter::repeat_n(t1, mult));
    }
    knots
}
