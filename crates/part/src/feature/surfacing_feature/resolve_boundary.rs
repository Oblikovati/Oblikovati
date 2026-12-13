// SPDX-License-Identifier: GPL-2.0-only
//! Associative replay resolution of `SquareBoundaryOptions` (`master_surface` constraints and
//! `guide_rails`) alongside `SurfacingOperation` against a live `DocumentSnapshot` (#4251).

use super::{
    ResolvedSurfacingFeature, SquareBoundaryConstraint, SquareBoundaryOptions,
    SurfacingFeatureDefinition, SurfacingOperation,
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
    tolerances::CURVE_PARAM_KNOT_TOL,
};

const ALL_SIDES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
];

impl SurfacingFeatureDefinition {
    /// Re-resolve both the `SurfacingOperation` and persisted `SquareBoundaryOptions`
    /// (`master_surface` constraints and `guide_rails`) against `snapshot` before `self_id`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::legacy::eval_source::PartEvalSource;
    /// use oblikovati_part::legacy::feature::surfacing_feature::SurfacingFeatureDefinition;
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
        let mut op = self.resolve_with_snapshot(&part, self_id)?;
        let mut boundary_options = self
            .boundary_options()
            .map(|opts| refresh_boundary_options(opts, &part, self_id))
            .transpose()?;
        if let Some(opts) = boundary_options.as_mut() {
            sync_square_edges_from_constraints(&mut op, &mut opts.constraints)?;
        }
        Ok(ResolvedSurfacingFeature {
            operation: op,
            mesh_options: self.mesh_options(),
            boundary_options,
        })
    }
}

fn refresh_boundary_options(
    opts: &SquareBoundaryOptions,
    snapshot: &DocumentSnapshot,
    self_id: Option<FeatureId>,
) -> Result<SquareBoundaryOptions, String> {
    let mut constraints = Vec::with_capacity(opts.constraints.len());
    for c in &opts.constraints {
        constraints.push(refresh_constraint(c, snapshot, self_id)?);
    }
    let guide_rails = refresh_guide_rails(opts, snapshot, self_id)?;
    Ok(SquareBoundaryOptions {
        constraints,
        guide_rails,
        guide_rail_refs: opts.guide_rail_refs.clone(),
    })
}

fn refresh_constraint(
    c: &SquareBoundaryConstraint,
    snapshot: &DocumentSnapshot,
    self_id: Option<FeatureId>,
) -> Result<SquareBoundaryConstraint, String> {
    let mut next = c.clone();
    if let Some(r) = c.master_ref.as_ref() {
        next.master_surface = resolve_surface_body_ref_before(snapshot, r, self_id)?.0;
    }
    Ok(next)
}

fn refresh_guide_rails(
    opts: &SquareBoundaryOptions,
    snapshot: &DocumentSnapshot,
    self_id: Option<FeatureId>,
) -> Result<Vec<NurbsCurve3D>, String> {
    if opts.guide_rail_refs.is_empty() {
        return Ok(opts.guide_rails.clone());
    }
    let mut rails = opts.guide_rails.clone();
    for (idx, r) in opts.guide_rail_refs.iter().enumerate() {
        let curve = resolve_curve_ref_before(snapshot, r, self_id)?;
        if let Some(slot) = rails.get_mut(idx) {
            *slot = curve;
        }
    }
    Ok(rails)
}

fn sync_square_edges_from_constraints(
    op: &mut SurfacingOperation,
    constraints: &mut [SquareBoundaryConstraint],
) -> Result<(), String> {
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = op else {
        return Ok(());
    };
    for side in ALL_SIDES {
        let target = square_edge_mut(c0, c1, d0, d1, side);
        sync_one_square_side(target, constraints, side)?;
    }
    Ok(())
}

fn sync_one_square_side(
    target: &mut NurbsCurve3D,
    constraints: &mut [SquareBoundaryConstraint],
    side: SurfaceBoundaryEdge,
) -> Result<(), String> {
    if sync_joined_side(target, constraints, side)? {
        return Ok(());
    }
    let full = constraints
        .iter()
        .find(|c| c.slave_edge == side && c.param_range.is_none() && c.master_ref.is_some());
    let Some(c) = full else {
        return Ok(());
    };
    let prev = target.normalized_domain();
    let prev_ends = (prev.eval(0.0), prev.eval(1.0));
    *target = extract_oriented_constraint_edge(c, prev_ends)?;
    Ok(())
}

fn sync_joined_side(
    target: &mut NurbsCurve3D,
    constraints: &mut [SquareBoundaryConstraint],
    side: SurfaceBoundaryEdge,
) -> Result<bool, String> {
    let subs = sorted_subrange_indices(constraints, side);
    if !has_associative_subrange(constraints, &subs) || !subranges_ordered_valid(&subs) {
        return Ok(false);
    }
    let pieces = build_joined_side_pieces(&target.normalized_domain(), constraints, &subs)?;
    let curves: Vec<NurbsCurve3D> = pieces.iter().map(|(_, c)| c.clone()).collect();
    let (joined, new_ranges) = join_nurbs_curves_exact(&curves)?;
    *target = joined;
    update_joined_param_ranges(constraints, &pieces, &new_ranges);
    Ok(true)
}

fn has_associative_subrange(
    constraints: &[SquareBoundaryConstraint],
    subs: &[(usize, [f64; 2])],
) -> bool {
    subs.iter()
        .any(|&(ci, _)| constraints[ci].master_ref.is_some())
}

fn update_joined_param_ranges(
    constraints: &mut [SquareBoundaryConstraint],
    pieces: &[(Option<usize>, NurbsCurve3D)],
    new_ranges: &[[f64; 2]],
) {
    for ((ci, _), &r) in pieces.iter().zip(new_ranges) {
        if let Some(idx) = ci {
            constraints[*idx].param_range = Some(r);
        }
    }
}

fn build_joined_side_pieces(
    prev: &NurbsCurve3D,
    constraints: &[SquareBoundaryConstraint],
    subs: &[(usize, [f64; 2])],
) -> Result<Vec<(Option<usize>, NurbsCurve3D)>, String> {
    let mut pieces = Vec::with_capacity(subs.len() * 2 + 1);
    let mut cursor = 0.0;
    for &(ci, [r0, r1]) in subs {
        if r0 > cursor + CURVE_PARAM_KNOT_TOL {
            pieces.push((None, trim_normalized_curve(prev, cursor, r0)?));
        }
        let seg = extract_subrange_piece(prev, &constraints[ci], [r0, r1])?;
        pieces.push((Some(ci), seg));
        cursor = r1;
    }
    if 1.0 - cursor > CURVE_PARAM_KNOT_TOL {
        pieces.push((None, trim_normalized_curve(prev, cursor, 1.0)?));
    }
    Ok(pieces)
}

fn extract_subrange_piece(
    prev: &NurbsCurve3D,
    c: &SquareBoundaryConstraint,
    [r0, r1]: [f64; 2],
) -> Result<NurbsCurve3D, String> {
    if c.master_ref.is_some() {
        extract_oriented_constraint_edge(c, (prev.eval(r0), prev.eval(r1)))
    } else {
        trim_normalized_curve(prev, r0, r1)
    }
}

fn sorted_subrange_indices(
    constraints: &[SquareBoundaryConstraint],
    side: SurfaceBoundaryEdge,
) -> Vec<(usize, [f64; 2])> {
    let mut out: Vec<(usize, [f64; 2])> = constraints
        .iter()
        .enumerate()
        .filter(|(_, c)| c.slave_edge == side)
        .filter_map(|(i, c)| c.param_range.map(|r| (i, r)))
        .collect();
    out.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    out
}

fn subranges_ordered_valid(entries: &[(usize, [f64; 2])]) -> bool {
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

fn extract_oriented_constraint_edge(
    c: &SquareBoundaryConstraint,
    prev_ends: ([f64; 3], [f64; 3]),
) -> Result<NurbsCurve3D, String> {
    let raw = extract_master_edge_segment(&c.master_surface, c.master_edge, c.master_param_range)?;
    let norm = raw.normalized_domain();
    let ext_ends = (norm.eval(0.0), norm.eval(1.0));
    if endpoints_prefer_reversed(prev_ends, ext_ends) {
        return Ok(reverse_curve(&norm));
    }
    Ok(norm)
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

fn trim_normalized_curve(curve: &NurbsCurve3D, u0: f64, u1: f64) -> Result<NurbsCurve3D, String> {
    let right_trimmed = if u1 < 1.0 - CURVE_PARAM_KNOT_TOL {
        detach_curve_at(curve, u1)?.0
    } else {
        curve.clone()
    };
    let sub = if u0 > CURVE_PARAM_KNOT_TOL {
        detach_curve_at(&right_trimmed, u0)?.1
    } else {
        right_trimmed
    };
    Ok(sub.normalized_domain())
}
