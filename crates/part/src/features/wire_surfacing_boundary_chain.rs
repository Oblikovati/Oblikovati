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
        ContinuityOrder, NurbsCurve3D,
        curves_math::{endpoints_prefer_reversed, join_nurbs_curves_exact},
        symmetry::SurfaceBoundaryEdge,
    },
    tolerances::DIRECTION_TOL,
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
        master_param_range: edge.master_param_range,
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
    let a = (c0.eval(0.0), c0.eval(1.0));
    let b = (e1.eval(0.0), e1.eval(1.0));
    if endpoints_prefer_reversed(a, b) {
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
    let [c0, d1, c1, d0]: [NurbsCurve3D; 4] = curves
        .try_into()
        .map_err(|_| wire_err(label, "4 quad boundary sides"))?;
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
    let mut best = (f64::INFINITY, [0, 1, 2, 3]);
    for c0 in 0..cos_turns.len() {
        search_quadruples_from(cos_turns, c0, &mut best);
    }
    best.1
}

fn search_quadruples_from(cos_turns: &[f64], c0: usize, best: &mut (f64, [usize; 4])) {
    for c1 in (c0 + 1)..cos_turns.len() {
        search_quadruples_tail(cos_turns, [c0, c1], best);
    }
}

fn search_quadruples_tail(cos_turns: &[f64], [c0, c1]: [usize; 2], best: &mut (f64, [usize; 4])) {
    for c2 in (c1 + 1)..cos_turns.len() {
        consider_quadruple_end(cos_turns, [c0, c1, c2], best);
    }
}

fn consider_quadruple_end(
    cos_turns: &[f64],
    [c0, c1, c2]: [usize; 3],
    best: &mut (f64, [usize; 4]),
) {
    for c3 in (c2 + 1)..cos_turns.len() {
        let quad = [c0, c1, c2, c3];
        let score = quadruple_score(cos_turns, quad);
        if score < best.0 {
            *best = (score, quad);
        }
    }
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
    let curves: Vec<NurbsCurve3D> = edges.iter().map(|e| e.curve.clone()).collect();
    join_nurbs_curves_exact(&curves).map_err(|e| wire_err(label, e))
}
