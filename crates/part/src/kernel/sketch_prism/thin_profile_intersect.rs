// SPDX-License-Identifier: GPL-2.0-only
//! Martensite-backed 2D analytic intersections with orientation-certified root selection (#4361).
use super::thin_profile_geom::Seg2D;
use martensite_tkbo::profile_extrusion::Resolution;
use martensite_tkgeombase::int_ana2d::AnaIntersection;
use martensite_tkmath::gp::{Axis2d, Circle2, Direction2, Line2, Point2};

pub(super) fn intersect_pair(
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    res: Resolution,
) -> Option<[f64; 2]> {
    match (prev, next) {
        (Seg2D::Line { .. }, Seg2D::Line { .. }) => intersect_lines(prev, next, res),
        (Seg2D::Line { .. }, Seg2D::Arc { center, radius, .. }) => {
            intersect_line_circle(prev, *center, *radius, prev, next, orig_turn, res)
        }
        (Seg2D::Arc { center, radius, .. }, Seg2D::Line { .. }) => {
            intersect_line_circle(next, *center, *radius, prev, next, orig_turn, res)
        }
        (Seg2D::Arc { .. }, Seg2D::Arc { .. }) => intersect_arc_pair(prev, next, orig_turn, res),
        _ => None,
    }
}

fn intersect_arc_pair(
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    res: Resolution,
) -> Option<[f64; 2]> {
    let c1 = arc_circle(prev)?;
    let c2 = arc_circle(next)?;
    intersect_circles([c1, c2], prev, next, orig_turn, res)
}

fn arc_circle(seg: &Seg2D) -> Option<([f64; 2], f64)> {
    match seg {
        Seg2D::Arc { center, radius, .. } => Some((*center, *radius)),
        _ => None,
    }
}

pub(super) fn corner_turn(prev: &Seg2D, next: &Seg2D, weld: f64) -> Option<f64> {
    let tp = prev.end_tangent(weld)?;
    let tn = next.start_tangent(weld)?;
    let turn = cross2d(tp, tn);
    (turn != 0.0).then_some(turn)
}

fn intersect_lines(prev: &Seg2D, next: &Seg2D, res: Resolution) -> Option<[f64; 2]> {
    let ta = prev.end_tangent(res.weld)?;
    let tb = next.start_tangent(res.weld)?;
    if cross2d(ta, tb).abs() <= res.angular {
        return None;
    }
    let l1 = line2_from_seg(prev)?;
    let l2 = line2_from_seg(next)?;
    let inter = AnaIntersection::lines(l1, l2);
    let pts = collect_intersections(&inter)?;
    (pts.len() == 1).then(|| pts[0])
}

fn intersect_line_circle(
    line_seg: &Seg2D,
    center: [f64; 2],
    radius: f64,
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    res: Resolution,
) -> Option<[f64; 2]> {
    let line = line2_from_seg(line_seg)?;
    let circ = circle2_from_center_radius(center, radius)?;
    let inter = AnaIntersection::line_circle(line, circ).ok()?;
    let pts = collect_intersections(&inter)?;
    select_certified_root(&pts, prev, next, orig_turn, res.weld)
}

fn intersect_circles(
    [(c1, r1), (c2, r2)]: [([f64; 2], f64); 2],
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    res: Resolution,
) -> Option<[f64; 2]> {
    let circ1 = circle2_from_center_radius(c1, r1)?;
    let circ2 = circle2_from_center_radius(c2, r2)?;
    let inter = AnaIntersection::circles(circ1, circ2).ok()?;
    let pts = collect_intersections(&inter)?;
    select_certified_root(&pts, prev, next, orig_turn, res.weld)
}

/// Select the unique physical corner miter from analytic intersection roots using
/// exact tangent-orientation certification (never proximity).
///
/// For any transverse line-circle or circle-circle corner offset, the two roots
/// lie on opposite sides of the carrier axis and therefore have opposite signs of
/// `T_prev(Q) x T_next(Q)`. Only the physical continuation of the corner preserves
/// the original corner's signed turn `t_prev_orig x t_next_orig`.
fn select_certified_root(
    pts: &[[f64; 2]],
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    weld: f64,
) -> Option<[f64; 2]> {
    if pts.len() == 1 {
        return Some(pts[0]);
    }
    let expected = orig_turn?;
    let mut certified = pts
        .iter()
        .copied()
        .filter(|&q| root_matches_turn(q, prev, next, expected, weld));
    match (certified.next(), certified.next()) {
        (Some(root), None) => Some(root),
        _ => None,
    }
}

fn root_matches_turn(q: [f64; 2], prev: &Seg2D, next: &Seg2D, expected: f64, weld: f64) -> bool {
    let (Some(tp), Some(tn)) = (prev.tangent_at(q, weld), next.tangent_at(q, weld)) else {
        return false;
    };
    cross2d(tp, tn) * expected > 0.0
}

fn collect_intersections(inter: &AnaIntersection) -> Option<Vec<[f64; 2]>> {
    if !inter.is_done() || inter.is_empty().ok()? || inter.identical_elements().ok()? {
        return None;
    }
    let n = inter.nb_points().ok()?;
    let mut pts = Vec::with_capacity(n.max(0) as usize);
    for i in 1..=n {
        let p = inter.point(i).ok()?.value();
        pts.push([p.x(), p.y()]);
    }
    Some(pts)
}

fn line2_from_seg(seg: &Seg2D) -> Option<Line2> {
    let (a0, a1) = (seg.start(), seg.end());
    let dir = Direction2::new(a1[0] - a0[0], a1[1] - a0[1]).ok()?;
    Some(Line2::new(Point2::new(a0[0], a0[1]), dir))
}

fn circle2_from_center_radius(center: [f64; 2], radius: f64) -> Option<Circle2> {
    let axis = Axis2d::new(Point2::new(center[0], center[1]), Direction2::X);
    Circle2::from_x_axis(axis, radius, true).ok()
}

fn cross2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
