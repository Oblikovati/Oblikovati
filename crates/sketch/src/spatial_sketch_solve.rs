// SPDX-License-Identifier: GPL-2.0-only
//! Iterative 3D sketch constraint solver over [`SpatialSketchRecipe`].

use std::collections::BTreeSet;

use super::{
    SpatialSketchCoincident, SpatialSketchDimensionKind, SpatialSketchRecipe,
    align_segment_colinear_to_line, align_segment_parallel_to_axis, align_segment_parallel_to_line,
    align_segment_perpendicular_to_line, align_spline_cv_tangent_to_line,
    connected_lines_shared_vertex, project_point_onto_supporting_line, resize_arc_to_radius,
    resize_segment_to_length, rotate_connected_endpoint_to_angle,
};
use crate::{sketch::SketchEntityId, tolerances::COARSE_SOLVER_TOL};

const MAX_SOLVE_PASSES: usize = 24;

/// Result of running the iterative 3D sketch constraint solver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpatialSolveOutcome {
    pub converged: bool,
    pub healthy: bool,
    pub max_residual: f64,
}

/// Iteratively enforce geometric constraints and driving dimensions on `recipe`.
pub(crate) fn solve_spatial_recipe(recipe: &mut SpatialSketchRecipe) -> SpatialSolveOutcome {
    let fixed = collect_fixed_points(recipe);
    let mut residual = 0.0_f64;
    for _ in 0..MAX_SOLVE_PASSES {
        residual = run_solve_pass(recipe, &fixed);
        if !residual.is_finite() || residual <= COARSE_SOLVER_TOL {
            return solve_outcome(residual);
        }
    }
    solve_outcome(residual)
}

fn solve_outcome(residual: f64) -> SpatialSolveOutcome {
    let ok = residual.is_finite() && residual <= COARSE_SOLVER_TOL;
    SpatialSolveOutcome {
        converged: ok,
        healthy: ok,
        max_residual: residual,
    }
}

fn collect_fixed_points(recipe: &SpatialSketchRecipe) -> BTreeSet<SketchEntityId> {
    let mut fixed = BTreeSet::new();
    for c in &recipe.fix_constraints {
        fixed.insert(c.entity);
        if let Some(line) = recipe.lines.iter().find(|l| l.id == c.entity) {
            fixed.extend(line.endpoints);
        }
    }
    fixed.extend(recipe.on_face_constraints.iter().map(|c| c.point));
    fixed
}

fn run_solve_pass(recipe: &mut SpatialSketchRecipe, fixed: &BTreeSet<SketchEntityId>) -> f64 {
    let mut max_err = 0.0_f64;
    max_err = max_err.max(solve_coincident_pass(recipe, fixed));
    max_err = max_err.max(solve_tangent_smooth_pass(recipe, fixed));
    max_err = max_err.max(solve_axis_pass(recipe, fixed));
    max_err = max_err.max(solve_pair_lines_pass(recipe, fixed));
    max_err = max_err.max(solve_equal_pass(recipe, fixed));
    max_err.max(solve_dimensions_pass(recipe, fixed))
}

fn solve_tangent_smooth_pass(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
) -> f64 {
    let pairs: Vec<_> = recipe
        .tangent_constraints
        .iter()
        .map(|c| (c.spline, c.connected_curve))
        .chain(
            recipe
                .smooth_constraints
                .iter()
                .map(|c| (c.spline, c.connected_curve)),
        )
        .collect();
    pairs.into_iter().fold(0.0_f64, |acc, (sp, cv)| {
        acc.max(align_one_spline_to_line(recipe, fixed, sp, cv))
    })
}

pub(crate) fn align_one_spline_to_line(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    spline_id: SketchEntityId,
    curve_id: SketchEntityId,
) -> f64 {
    let Some((adj_cv, adj, new_adj)) = planned_spline_cv_tangent(recipe, spline_id, curve_id)
    else {
        return 0.0;
    };
    set_pt_if_free(recipe, fixed, adj_cv, new_adj);
    dist3(adj, new_adj)
}

fn planned_spline_cv_tangent(
    recipe: &SpatialSketchRecipe,
    spline_id: SketchEntityId,
    curve_id: SketchEntityId,
) -> Option<(SketchEntityId, [f64; 3], [f64; 3])> {
    let (line_ends, la, lb) = line_pts(recipe, curve_id)?;
    let (end_cv, adj_cv) = spline_joint_cvs(recipe, spline_id, curve_id, line_ends)?;
    let (shared, adj) = (get_pt(recipe, end_cv)?, get_pt(recipe, adj_cv)?);
    let line_dir = [lb[0] - la[0], lb[1] - la[1], lb[2] - la[2]];
    let new_adj = align_spline_cv_tangent_to_line(shared, adj, line_dir).ok()?;
    Some((adj_cv, adj, new_adj))
}

fn is_point_on_line(
    recipe: &SpatialSketchRecipe,
    point: SketchEntityId,
    line_id: SketchEntityId,
) -> bool {
    recipe
        .constraints
        .iter()
        .any(|c| c.external_sketch.is_none() && c.point == point && c.curve == line_id)
}

fn point_coincident_neighbor(
    recipe: &SpatialSketchRecipe,
    c: &SpatialSketchCoincident,
    point: SketchEntityId,
) -> Option<SketchEntityId> {
    if c.external_sketch.is_some() || get_pt(recipe, c.curve).is_none() {
        return None;
    }
    (c.point == point)
        .then_some(c.curve)
        .or_else(|| (c.curve == point).then_some(c.point))
}

fn enqueue_coincident_neighbors(
    recipe: &SpatialSketchRecipe,
    cur: SketchEntityId,
    visited: &mut BTreeSet<SketchEntityId>,
    queue: &mut Vec<SketchEntityId>,
) {
    for c in &recipe.constraints {
        let Some(next) = point_coincident_neighbor(recipe, c, cur) else {
            continue;
        };
        if visited.insert(next) {
            queue.push(next);
        }
    }
}

fn is_coincident_with_line_end(
    recipe: &SpatialSketchRecipe,
    cv: SketchEntityId,
    line_id: SketchEntityId,
    line_ends: [SketchEntityId; 2],
) -> bool {
    let mut visited = BTreeSet::from([cv]);
    let mut queue = vec![cv];
    while let Some(cur) = queue.pop() {
        if line_ends.contains(&cur) || is_point_on_line(recipe, cur, line_id) {
            return true;
        }
        enqueue_coincident_neighbors(recipe, cur, &mut visited, &mut queue);
    }
    false
}

fn explicit_spline_joint(
    recipe: &SpatialSketchRecipe,
    line_id: SketchEntityId,
    line_ends: [SketchEntityId; 2],
    pairs: [(SketchEntityId, SketchEntityId); 2],
) -> Option<(SketchEntityId, SketchEntityId)> {
    if let Some(exact) = pairs.into_iter().find(|(cv, _)| line_ends.contains(cv)) {
        return Some(exact);
    }
    pairs
        .into_iter()
        .find(|(cv, _)| is_coincident_with_line_end(recipe, *cv, line_id, line_ends))
}

/// End control vertex the line connects to and its neighbour, resolved strictly
/// via exact `SketchEntityId` membership, transitive `SpatialSketchCoincident`
/// point junctions, or point-on-line constraints on `line_id`.
pub(crate) fn spline_joint_cvs(
    recipe: &SpatialSketchRecipe,
    spline_id: SketchEntityId,
    line_id: SketchEntityId,
    line_ends: [SketchEntityId; 2],
) -> Option<(SketchEntityId, SketchEntityId)> {
    let sp = recipe.splines.iter().find(|s| s.id == spline_id)?;
    let cvs = &sp.control_vertices;
    if cvs.len() < 2 {
        return None;
    }
    let pairs = [(cvs[cvs.len() - 1], cvs[cvs.len() - 2]), (cvs[0], cvs[1])];
    explicit_spline_joint(recipe, line_id, line_ends, pairs)
}

fn solve_coincident_pass(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
) -> f64 {
    let mut max_err = 0.0_f64;
    let items = recipe.constraints.clone();
    for c in items {
        let Some(p) = get_pt(recipe, c.point) else {
            continue;
        };
        let target = resolve_coincident_target(recipe, p, c.curve);
        if let Some(t) = target {
            max_err = max_err.max(dist3(p, t));
            set_pt_if_free(recipe, fixed, c.point, t);
        }
    }
    max_err
}

fn resolve_coincident_target(
    recipe: &SpatialSketchRecipe,
    p: [f64; 3],
    curve: SketchEntityId,
) -> Option<[f64; 3]> {
    if let Some(pt) = get_pt(recipe, curve) {
        return Some(pt);
    }
    if let Some(circle) = recipe.circles.iter().find(|c| c.id == curve) {
        return Some(circle.project_point(p));
    }
    let line = recipe.lines.iter().find(|l| l.id == curve)?;
    let (a, b) = (
        get_pt(recipe, line.endpoints[0])?,
        get_pt(recipe, line.endpoints[1])?,
    );
    project_point_onto_supporting_line(p, a, b).ok()
}

fn solve_axis_pass(recipe: &mut SpatialSketchRecipe, fixed: &BTreeSet<SketchEntityId>) -> f64 {
    let mut max_err = 0.0_f64;
    let items = recipe.axis_constraints.clone();
    for c in items {
        let Some((ep, a, b)) = line_pts(recipe, c.line) else {
            continue;
        };
        let Ok((na, nb)) = align_segment_parallel_to_axis(a, b, c.axis) else {
            return f64::INFINITY;
        };
        max_err = max_err.max(dist3(a, na)).max(dist3(b, nb));
        set_pt_if_free(recipe, fixed, ep[0], na);
        set_pt_if_free(recipe, fixed, ep[1], nb);
    }
    max_err
}

fn solve_pair_lines_pass(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
) -> f64 {
    let (par, perp, col) = line_pair_constraints(recipe);
    align_pairs(recipe, fixed, &par, align_segment_parallel_to_line)
        .max(align_pairs(
            recipe,
            fixed,
            &perp,
            align_segment_perpendicular_to_line,
        ))
        .max(align_pairs(
            recipe,
            fixed,
            &col,
            align_segment_colinear_to_line,
        ))
}

type LinePairs = Vec<(SketchEntityId, SketchEntityId)>;

/// Parallel, perpendicular, and colinear line pairs, copied so the passes can move points.
fn line_pair_constraints(recipe: &SpatialSketchRecipe) -> (LinePairs, LinePairs, LinePairs) {
    let par = recipe.parallel_constraints.iter();
    let perp = recipe.perpendicular_constraints.iter();
    let col = recipe.colinear_constraints.iter();
    (
        par.map(|c| (c.first_line, c.second_line)).collect(),
        perp.map(|c| (c.first_line, c.second_line)).collect(),
        col.map(|c| (c.first_line, c.second_line)).collect(),
    )
}

fn align_pairs(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    pairs: &[(SketchEntityId, SketchEntityId)],
    align_fn: PairAlignFn,
) -> f64 {
    pairs.iter().fold(0.0_f64, |acc, &(a, b)| {
        acc.max(align_line_pair(recipe, fixed, a, b, align_fn))
    })
}

type PairAlignFn =
    fn([f64; 3], [f64; 3], [f64; 3], [f64; 3]) -> Result<([f64; 3], [f64; 3]), String>;

fn align_line_pair(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    ref_id: SketchEntityId,
    target_id: SketchEntityId,
    align_fn: PairAlignFn,
) -> f64 {
    let (Some((_, ra, rb)), Some((ep, ta, tb))) =
        (line_pts(recipe, ref_id), line_pts(recipe, target_id))
    else {
        return 0.0;
    };
    let Ok((na, nb)) = align_fn(ta, tb, ra, rb) else {
        return f64::INFINITY;
    };
    set_pt_if_free(recipe, fixed, ep[0], na);
    set_pt_if_free(recipe, fixed, ep[1], nb);
    dist3(ta, na).max(dist3(tb, nb))
}

fn solve_equal_pass(recipe: &mut SpatialSketchRecipe, fixed: &BTreeSet<SketchEntityId>) -> f64 {
    let mut max_err = 0.0_f64;
    for c in recipe.equal_constraints.clone() {
        let (Some((_, a1, b1)), Some((ep2, a2, b2))) = (
            line_pts(recipe, c.first_entity),
            line_pts(recipe, c.second_entity),
        ) else {
            continue;
        };
        let target_len = dist3(a1, b1);
        let Ok((na, nb)) = resize_segment_to_length(a2, b2, target_len, false) else {
            return f64::INFINITY;
        };
        max_err = max_err.max(dist3(a2, na)).max(dist3(b2, nb));
        set_pt_if_free(recipe, fixed, ep2[0], na);
        set_pt_if_free(recipe, fixed, ep2[1], nb);
    }
    max_err
}

fn solve_dimensions_pass(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
) -> f64 {
    let mut max_err = 0.0_f64;
    for dim in recipe.dimensions.clone() {
        if dim.driven {
            continue;
        }
        let err = match dim.kind {
            SpatialSketchDimensionKind::Length { line } => {
                solve_length_dim(recipe, fixed, line, dim.value / 10.0)
            }
            SpatialSketchDimensionKind::Radius { arc } => {
                solve_radius_dim(recipe, fixed, arc, dim.value / 10.0)
            }
            SpatialSketchDimensionKind::Angle {
                first_line,
                second_line,
            } => solve_angle_dim(recipe, fixed, first_line, second_line, dim.value),
        };
        max_err = max_err.max(err);
    }
    max_err
}

fn solve_length_dim(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    line_id: SketchEntityId,
    target_cm: f64,
) -> f64 {
    let Some((ep, a, b)) = line_pts(recipe, line_id) else {
        return 0.0;
    };
    let anchor_end = fixed.contains(&ep[1]) && !fixed.contains(&ep[0]);
    let Ok((na, nb)) = resize_segment_to_length(a, b, target_cm, anchor_end) else {
        return f64::INFINITY;
    };
    set_pt_if_free(recipe, fixed, ep[0], na);
    set_pt_if_free(recipe, fixed, ep[1], nb);
    let actual = dist3(
        get_pt(recipe, ep[0]).unwrap_or(a),
        get_pt(recipe, ep[1]).unwrap_or(b),
    );
    (actual - target_cm).abs()
}

fn solve_radius_dim(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    arc_id: SketchEntityId,
    target_cm: f64,
) -> f64 {
    if let Some(circle) = recipe.circles.iter_mut().find(|c| c.id == arc_id) {
        let err = (circle.radius - target_cm).abs();
        circle.radius = target_cm;
        return err;
    }
    let Some(idx) = recipe.arcs.iter().position(|a| a.id == arc_id) else {
        return 0.0;
    };
    let arc = recipe.arcs[idx];
    let (Some(center), Some(start)) = (get_pt(recipe, arc.center), get_pt(recipe, arc.start))
    else {
        return 0.0;
    };
    let Ok((new_arc, ns, ne)) = resize_arc_to_radius(arc, center, start, target_cm) else {
        return f64::INFINITY;
    };
    set_pt_if_free(recipe, fixed, arc.start, ns);
    set_pt_if_free(recipe, fixed, arc.end, ne);
    recipe.arcs[idx] = new_arc;
    (dist3(center, get_pt(recipe, arc.start).unwrap_or(start)) - target_cm).abs()
}

fn solve_angle_dim(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
    deg: f64,
) -> f64 {
    let Some(pts) = angle_vertex_positions(recipe, l1_id, l2_id) else {
        return 0.0;
    };
    let Ok(np2) = rotate_connected_endpoint_to_angle(pts.shared, pts.first, pts.second, deg) else {
        return f64::INFINITY;
    };
    set_pt_if_free(recipe, fixed, pts.free_id, np2);
    dist3(pts.second, np2)
}

struct AngleVertexPositions {
    shared: [f64; 3],
    first: [f64; 3],
    second: [f64; 3],
    free_id: SketchEntityId,
}

fn angle_vertex_positions(
    recipe: &SpatialSketchRecipe,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
) -> Option<AngleVertexPositions> {
    let l1 = *recipe.lines.iter().find(|l| l.id == l1_id)?;
    let l2 = *recipe.lines.iter().find(|l| l.id == l2_id)?;
    let (shared, other1, other2) = connected_lines_shared_vertex(l1, l2)?;
    Some(AngleVertexPositions {
        shared: get_pt(recipe, shared)?,
        first: get_pt(recipe, other1)?,
        second: get_pt(recipe, other2)?,
        free_id: other2,
    })
}

fn line_pts(
    recipe: &SpatialSketchRecipe,
    id: SketchEntityId,
) -> Option<([SketchEntityId; 2], [f64; 3], [f64; 3])> {
    let line = recipe.lines.iter().find(|l| l.id == id)?;
    let a = get_pt(recipe, line.endpoints[0])?;
    let b = get_pt(recipe, line.endpoints[1])?;
    Some((line.endpoints, a, b))
}

pub(crate) fn get_pt(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Option<[f64; 3]> {
    recipe
        .points
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.position)
}

fn set_pt_if_free(
    recipe: &mut SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    id: SketchEntityId,
    pos: [f64; 3],
) {
    if fixed.contains(&id) {
        return;
    }
    if let Some(pt) = recipe.points.iter_mut().find(|p| p.id == id) {
        pt.position = pos;
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
