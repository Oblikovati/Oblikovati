// SPDX-License-Identifier: GPL-2.0-only
//! Associative replay resolution of `SquareBoundaryOptions` (`master_surface` constraints,
//! `side_curve_refs`, and `guide_rails`) alongside `SurfacingOperation` against a live
//! `DocumentSnapshot` (#4251).

use super::{
    ResolvedSurfacingFeature, SquareBoundaryConstraint, SquareBoundaryCurveSegment,
    SquareBoundaryOptions, SurfacingFeatureDefinition, SurfacingOperation,
    implied_symmetry::add_implied_sides,
    inputs_resolve::{resolve_curve_ref_before, resolve_surface_body_ref_before},
    to_edge_side,
};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        align_rebuild::detach_curve_at,
        curve_tools::reverse_curve,
        curves_math::{endpoints_prefer_reversed, join_nurbs_curves_exact},
        fillets_blends::extract_edge_curve,
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
    },
    tolerances::{CONFUSION_TOL, CURVE_PARAM_KNOT_TOL},
    vec3,
};

const ALL_SIDES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
];

#[derive(Clone, Copy)]
enum SideSubrangeRef {
    Constraint(usize),
    CurveSegment(usize),
}

struct ReplaySnap<'a> {
    snapshot: &'a DocumentSnapshot,
    self_id: Option<FeatureId>,
}

impl SurfacingFeatureDefinition {
    /// Re-resolve both the `SurfacingOperation` and persisted `SquareBoundaryOptions`
    /// (`master_surface` constraints, `side_curve_refs`, and `guide_rails`) against `snapshot`
    /// before `self_id`.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::eval_source::PartEvalSource;
    /// use oblikovati_part::feature::surfacing_feature::SurfacingFeatureDefinition;
    /// fn replay<S: PartEvalSource + ?Sized>(def: &SurfacingFeatureDefinition, snap: &S) {
    ///     let _ = def.resolve_full_with_snapshot(snap, None);
    /// }
    /// ```
    pub fn resolve_full_with_snapshot<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
        self_id: Option<FeatureId>,
    ) -> Result<ResolvedSurfacingFeature, String> {
        let part = snapshot.to_part_eval_snapshot();
        let (mut operation, trims) = self.resolve_with_trims(&part, self_id)?;
        let boundary_options = self.resolve_boundary(&mut operation, &part, self_id)?;
        Ok(ResolvedSurfacingFeature {
            operation,
            mesh_options: self.mesh_options(),
            boundary_options,
            sides: self.side_outputs(&part, self_id)?,
            role: None,
            body_name: None,
            trims,
            checked: self.checked_body(),
        })
    }

    fn resolve_boundary(
        &self,
        operation: &mut SurfacingOperation,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<Option<SquareBoundaryOptions>, String> {
        let ctx = ReplaySnap { snapshot, self_id };
        let synthetic = has_synthetic_two_edge_closers(self.operation());
        refresh_and_sync_boundary(self.boundary_options(), operation, synthetic, &ctx)
    }
}

fn refresh_and_sync_boundary(
    raw: Option<&SquareBoundaryOptions>,
    op: &mut SurfacingOperation,
    closers_synthetic: bool,
    ctx: &ReplaySnap<'_>,
) -> Result<Option<SquareBoundaryOptions>, String> {
    let Some(opts) = raw else {
        return Ok(None);
    };
    let mut refreshed = refresh_boundary_options(opts, ctx)?;
    sync_square_edges_from_options(op, &mut refreshed, closers_synthetic, ctx)?;
    super::planar_rule::check_planar(op, &refreshed)?;
    add_implied_sides(op, &mut refreshed)?;
    Ok(Some(refreshed))
}

fn refresh_boundary_options(
    opts: &SquareBoundaryOptions,
    ctx: &ReplaySnap<'_>,
) -> Result<SquareBoundaryOptions, String> {
    let constraints = opts
        .constraints
        .iter()
        .map(|c| refresh_constraint(c, ctx))
        .collect::<Result<Vec<_>, _>>()?;
    let guide_rails = refresh_guide_rails(opts, ctx)?;
    Ok(SquareBoundaryOptions {
        constraints,
        guide_rails,
        ..opts.clone()
    })
}

fn refresh_constraint(
    c: &SquareBoundaryConstraint,
    ctx: &ReplaySnap<'_>,
) -> Result<SquareBoundaryConstraint, String> {
    let mut next = c.clone();
    if let Some(r) = c.master_ref.as_ref() {
        next.master_surface = resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?.0;
    }
    Ok(next)
}

fn refresh_guide_rails(
    opts: &SquareBoundaryOptions,
    ctx: &ReplaySnap<'_>,
) -> Result<Vec<NurbsCurve3D>, String> {
    if opts.guide_rail_refs.is_empty() {
        return Ok(opts.guide_rails.clone());
    }
    let mut rails = opts.guide_rails.clone();
    for (idx, r) in opts.guide_rail_refs.iter().enumerate() {
        let curve = resolve_curve_ref_before(ctx.snapshot, r, ctx.self_id)?;
        if let Some(slot) = rails.get_mut(idx) {
            *slot = curve;
        }
    }
    Ok(rails)
}

fn sync_square_edges_from_options(
    op: &mut SurfacingOperation,
    opts: &mut SquareBoundaryOptions,
    closers_synthetic: bool,
    ctx: &ReplaySnap<'_>,
) -> Result<(), String> {
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = op else {
        return Ok(());
    };
    let mut refreshed = [false; 4];
    for (i, s) in ALL_SIDES.into_iter().enumerate() {
        refreshed[i] = sync_one_square_side(square_edge_mut(c0, c1, d0, d1, s), opts, s, ctx)?;
    }
    if is_two_edge_replay(opts, refreshed, closers_synthetic) {
        regenerate_two_edge_closers(c0, c1, d0, d1);
    } else if is_three_edge_replay(opts, refreshed, c1) {
        regenerate_three_edge_apex(c1, d0, d1)?;
    }
    Ok(())
}

fn has_synthetic_two_edge_closers(op: &SurfacingOperation) -> bool {
    // The four boundaries of a square with options are inputs, also when two of them are lines.
    if matches!(op, SurfacingOperation::Square { fill, .. } if !fill.is_plain()) {
        return false;
    }
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = op else {
        return false;
    };
    let (c0_s, c0_e) = normalized_endpoints(c0);
    let (c1_s, c1_e) = normalized_endpoints(c1);
    is_synthetic_closing_line(d0, c0_s, c1_s) && is_synthetic_closing_line(d1, c0_e, c1_e)
}

fn is_synthetic_closing_line(curve: &NurbsCurve3D, start: [f64; 3], end: [f64; 3]) -> bool {
    curve.degree == 1
        && curve.control_points.len() == 2
        && curve.weights.is_none()
        && !curve.periodic
        && vec3::dist(curve.control_points[0], start) <= CONFUSION_TOL
        && vec3::dist(curve.control_points[1], end) <= CONFUSION_TOL
}

fn is_two_edge_replay(
    opts: &SquareBoundaryOptions,
    refreshed: [bool; 4],
    closers_synthetic: bool,
) -> bool {
    closers_synthetic
        && refreshed[0]
        && refreshed[1]
        && !has_side_ref(opts, SurfaceBoundaryEdge::UMin)
        && !has_side_ref(opts, SurfaceBoundaryEdge::UMax)
}

fn is_three_edge_replay(
    opts: &SquareBoundaryOptions,
    refreshed: [bool; 4],
    c1: &NurbsCurve3D,
) -> bool {
    refreshed[0]
        && refreshed[2]
        && refreshed[3]
        && !has_side_ref(opts, SurfaceBoundaryEdge::VMax)
        && is_degenerate_edge(c1)
}

fn has_side_ref(opts: &SquareBoundaryOptions, side: SurfaceBoundaryEdge) -> bool {
    opts.constraints.iter().any(|c| c.slave_edge == side)
        || opts.side_curve_refs.iter().any(|s| s.slave_edge == side)
}

fn is_degenerate_edge(curve: &NurbsCurve3D) -> bool {
    let norm = curve.normalized_domain();
    let p0 = norm.eval(0.0);
    vec3::dist(p0, norm.eval(1.0)) <= CONFUSION_TOL
        && vec3::dist(p0, norm.eval(0.5)) <= CONFUSION_TOL
}

fn regenerate_two_edge_closers(
    c0: &NurbsCurve3D,
    c1: &mut NurbsCurve3D,
    d0: &mut NurbsCurve3D,
    d1: &mut NurbsCurve3D,
) {
    let n0 = c0.normalized_domain();
    *c1 = orient_to_prev(c1.clone(), (n0.eval(0.0), n0.eval(1.0)));
    *d0 = NurbsCurve3D::line(n0.eval(0.0), c1.eval(0.0));
    *d1 = NurbsCurve3D::line(n0.eval(1.0), c1.eval(1.0));
}

fn regenerate_three_edge_apex(
    c1: &mut NurbsCurve3D,
    d0: &NurbsCurve3D,
    d1: &NurbsCurve3D,
) -> Result<(), String> {
    let a = d0.normalized_domain().eval(1.0);
    let b = d1.normalized_domain().eval(1.0);
    let apex = vec3::lerp(a, b, 0.5);
    *c1 = NurbsCurve3D::from_cvs(1, vec![apex, apex], None)?;
    Ok(())
}

fn sync_one_square_side(
    target: &mut NurbsCurve3D,
    opts: &mut SquareBoundaryOptions,
    side: SurfaceBoundaryEdge,
    ctx: &ReplaySnap<'_>,
) -> Result<bool, String> {
    if sync_joined_side(target, opts, side, ctx)? {
        return Ok(true);
    }
    let prev_ends = normalized_endpoints(target);
    if let Some(c) = full_side_constraint(&opts.constraints, side) {
        *target = extract_oriented_constraint_edge(c, prev_ends)?;
        return Ok(true);
    }
    if let Some(seg) = full_side_curve_segment(&opts.side_curve_refs, side) {
        *target = extract_oriented_curve_segment(seg, prev_ends, ctx)?;
        return Ok(true);
    }
    Ok(false)
}

fn normalized_endpoints(curve: &NurbsCurve3D) -> ([f64; 3], [f64; 3]) {
    let norm = curve.normalized_domain();
    (norm.eval(0.0), norm.eval(1.0))
}

fn full_side_constraint(
    constraints: &[SquareBoundaryConstraint],
    side: SurfaceBoundaryEdge,
) -> Option<&SquareBoundaryConstraint> {
    constraints
        .iter()
        .find(|c| c.slave_edge == side && c.param_range.is_none() && c.master_ref.is_some())
}

fn full_side_curve_segment(
    segments: &[SquareBoundaryCurveSegment],
    side: SurfaceBoundaryEdge,
) -> Option<&SquareBoundaryCurveSegment> {
    segments
        .iter()
        .find(|s| s.slave_edge == side && s.param_range.is_none())
}

fn sync_joined_side(
    target: &mut NurbsCurve3D,
    opts: &mut SquareBoundaryOptions,
    side: SurfaceBoundaryEdge,
    ctx: &ReplaySnap<'_>,
) -> Result<bool, String> {
    let subs = sorted_subrange_entries(opts, side);
    if !has_associative_subrange(opts, &subs) || !subranges_ordered_valid(&subs) {
        return Ok(false);
    }
    let pieces = build_joined_side_pieces(&target.normalized_domain(), opts, &subs, ctx)?;
    let curves: Vec<NurbsCurve3D> = pieces.iter().map(|(_, c)| c.clone()).collect();
    let (joined, new_ranges) = join_nurbs_curves_exact(&curves)?;
    *target = joined;
    update_joined_param_ranges(opts, &pieces, &new_ranges);
    Ok(true)
}

fn has_associative_subrange(
    opts: &SquareBoundaryOptions,
    subs: &[(SideSubrangeRef, [f64; 2])],
) -> bool {
    subs.iter().any(|&(kind, _)| match kind {
        SideSubrangeRef::Constraint(ci) => opts.constraints[ci].master_ref.is_some(),
        SideSubrangeRef::CurveSegment(_) => true,
    })
}

fn update_joined_param_ranges(
    opts: &mut SquareBoundaryOptions,
    pieces: &[(Option<SideSubrangeRef>, NurbsCurve3D)],
    new_ranges: &[[f64; 2]],
) {
    for ((kind, _), &r) in pieces.iter().zip(new_ranges) {
        match kind {
            Some(SideSubrangeRef::Constraint(ci)) => opts.constraints[*ci].param_range = Some(r),
            Some(SideSubrangeRef::CurveSegment(si)) => {
                opts.side_curve_refs[*si].param_range = Some(r);
            }
            None => {}
        }
    }
}

fn build_joined_side_pieces(
    prev: &NurbsCurve3D,
    opts: &SquareBoundaryOptions,
    subs: &[(SideSubrangeRef, [f64; 2])],
    ctx: &ReplaySnap<'_>,
) -> Result<Vec<(Option<SideSubrangeRef>, NurbsCurve3D)>, String> {
    let mut pieces = Vec::with_capacity(subs.len() * 2 + 1);
    let mut cursor = 0.0;
    for &(kind, [r0, r1]) in subs {
        push_gap_piece(prev, cursor, r0, &mut pieces)?;
        let seg = extract_subrange_piece(prev, opts, kind, [r0, r1], ctx)?;
        pieces.push((Some(kind), seg));
        cursor = r1;
    }
    push_gap_piece(prev, cursor, 1.0, &mut pieces)?;
    Ok(pieces)
}

fn push_gap_piece(
    prev: &NurbsCurve3D,
    t0: f64,
    t1: f64,
    out: &mut Vec<(Option<SideSubrangeRef>, NurbsCurve3D)>,
) -> Result<(), String> {
    if t1 > t0 + CURVE_PARAM_KNOT_TOL {
        out.push((None, trim_normalized_curve(prev, t0, t1)?));
    }
    Ok(())
}

fn extract_subrange_piece(
    prev: &NurbsCurve3D,
    opts: &SquareBoundaryOptions,
    kind: SideSubrangeRef,
    [r0, r1]: [f64; 2],
    ctx: &ReplaySnap<'_>,
) -> Result<NurbsCurve3D, String> {
    let prev_ends = (prev.eval(r0), prev.eval(r1));
    match kind {
        SideSubrangeRef::Constraint(ci) if opts.constraints[ci].master_ref.is_some() => {
            extract_oriented_constraint_edge(&opts.constraints[ci], prev_ends)
        }
        SideSubrangeRef::Constraint(_) => trim_normalized_curve(prev, r0, r1),
        SideSubrangeRef::CurveSegment(si) => {
            extract_oriented_curve_segment(&opts.side_curve_refs[si], prev_ends, ctx)
        }
    }
}

fn sorted_subrange_entries(
    opts: &SquareBoundaryOptions,
    side: SurfaceBoundaryEdge,
) -> Vec<(SideSubrangeRef, [f64; 2])> {
    let cs = opts
        .constraints
        .iter()
        .enumerate()
        .filter(|(_, c)| c.slave_edge == side)
        .filter_map(|(i, c)| c.param_range.map(|r| (SideSubrangeRef::Constraint(i), r)));
    let segs = opts
        .side_curve_refs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.slave_edge == side)
        .filter_map(|(i, s)| s.param_range.map(|r| (SideSubrangeRef::CurveSegment(i), r)));
    let mut out: Vec<(SideSubrangeRef, [f64; 2])> = cs.chain(segs).collect();
    out.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    out
}

fn subranges_ordered_valid(entries: &[(SideSubrangeRef, [f64; 2])]) -> bool {
    let in_bounds = entries.iter().all(|&(_, [r0, r1])| {
        r0.is_finite()
            && r1.is_finite()
            && r0 >= -CURVE_PARAM_KNOT_TOL
            && r1 <= 1.0 + CURVE_PARAM_KNOT_TOL
            && r1 > r0 + CURVE_PARAM_KNOT_TOL
    });
    in_bounds
        && entries
            .windows(2)
            .all(|w| w[0].1[1] <= w[1].1[0] + CURVE_PARAM_KNOT_TOL)
}

fn square_edge_mut<'a>(
    c0: &'a mut NurbsCurve3D,
    c1: &'a mut NurbsCurve3D,
    d0: &'a mut NurbsCurve3D,
    d1: &'a mut NurbsCurve3D,
    side: SurfaceBoundaryEdge,
) -> &'a mut NurbsCurve3D {
    match side {
        SurfaceBoundaryEdge::VMin => c0,
        SurfaceBoundaryEdge::VMax => c1,
        SurfaceBoundaryEdge::UMin => d0,
        SurfaceBoundaryEdge::UMax => d1,
    }
}

fn orient_to_prev(raw: NurbsCurve3D, prev_ends: ([f64; 3], [f64; 3])) -> NurbsCurve3D {
    let norm = raw.normalized_domain();
    let ext_ends = (norm.eval(0.0), norm.eval(1.0));
    if endpoints_prefer_reversed(prev_ends, ext_ends) {
        return reverse_curve(&norm);
    }
    norm
}

fn extract_oriented_constraint_edge(
    c: &SquareBoundaryConstraint,
    prev_ends: ([f64; 3], [f64; 3]),
) -> Result<NurbsCurve3D, String> {
    let raw = extract_master_edge_segment(&c.master_surface, c.master_edge, c.master_param_range)?;
    Ok(orient_to_prev(raw, prev_ends))
}

fn extract_oriented_curve_segment(
    seg: &SquareBoundaryCurveSegment,
    prev_ends: ([f64; 3], [f64; 3]),
    ctx: &ReplaySnap<'_>,
) -> Result<NurbsCurve3D, String> {
    let live = resolve_curve_ref_before(ctx.snapshot, &seg.curve_ref, ctx.self_id)?;
    let trimmed = match seg.source_param_range {
        Some([u0, u1]) => trim_normalized_curve(&live.normalized_domain(), u0, u1)?,
        None => live,
    };
    Ok(orient_to_prev(trimmed, prev_ends))
}

fn extract_master_edge_segment(
    master: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    master_range: Option<[f64; 2]>,
) -> Result<NurbsCurve3D, String> {
    let full = extract_edge_curve(master, to_edge_side(side))?;
    let Some([u0, u1]) = master_range else {
        return Ok(full);
    };
    trim_normalized_curve(&full.normalized_domain(), u0, u1)
}

pub(super) fn trim_normalized_curve(
    curve: &NurbsCurve3D,
    u0: f64,
    u1: f64,
) -> Result<NurbsCurve3D, String> {
    let mut sub = curve.clone();
    if u1 < 1.0 - CURVE_PARAM_KNOT_TOL {
        sub = detach_curve_at(&sub, u1)?.0;
    }
    if u0 > CURVE_PARAM_KNOT_TOL {
        sub = detach_curve_at(&sub, u0)?.1;
    }
    Ok(sub.normalized_domain())
}
