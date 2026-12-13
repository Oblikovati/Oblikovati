// SPDX-License-Identifier: GPL-2.0-only
//! Associative replay resolution of `SquareBoundaryOptions` (`master_surface` constraints and
//! `guide_rails`) alongside `SurfacingOperation` against a live `DocumentSnapshot` (#4251).

use super::{
    ResolvedSurfacingFeature, SquareBoundaryConstraint, SquareBoundaryOptions,
    SurfacingFeatureDefinition, SurfacingOperation,
    inputs_resolve::{resolve_curve_ref_before, resolve_surface_body_ref_before},
};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        curve_tools::reverse_curve,
        fillets_blends::{SurfaceEdgeSide, extract_edge_curve},
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
    },
};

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
        let boundary_options = self
            .boundary_options()
            .map(|opts| refresh_boundary_options(opts, &part, self_id))
            .transpose()?;
        if let Some(opts) = boundary_options.as_ref() {
            sync_square_edges_from_constraints(&mut op, &opts.constraints);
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
    if let Some(r) = c.master_ref.as_ref()
        && let Ok((patch, _)) = resolve_surface_body_ref_before(snapshot, r, self_id)
    {
        next.master_surface = patch;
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
        if let Ok(curve) = resolve_curve_ref_before(snapshot, r, self_id)
            && let Some(slot) = rails.get_mut(idx)
        {
            *slot = curve;
        }
    }
    Ok(rails)
}

fn sync_square_edges_from_constraints(
    op: &mut SurfacingOperation,
    constraints: &[SquareBoundaryConstraint],
) {
    let SurfacingOperation::Square { c0, c1, d0, d1, .. } = op else {
        return;
    };
    for c in constraints
        .iter()
        .filter(|c| c.param_range.is_none() && c.master_ref.is_some())
    {
        let target = square_edge_mut(c0, c1, d0, d1, c.slave_edge);
        if let Some(live) = extract_oriented_master_edge(&c.master_surface, c.master_edge, target) {
            *target = live;
        }
    }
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

fn to_edge_side(side: SurfaceBoundaryEdge) -> SurfaceEdgeSide {
    match side {
        SurfaceBoundaryEdge::UMin => SurfaceEdgeSide::UMin,
        SurfaceBoundaryEdge::UMax => SurfaceEdgeSide::UMax,
        SurfaceBoundaryEdge::VMin => SurfaceEdgeSide::VMin,
        SurfaceBoundaryEdge::VMax => SurfaceEdgeSide::VMax,
    }
}

fn extract_oriented_master_edge(
    master: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    prev: &NurbsCurve3D,
) -> Option<NurbsCurve3D> {
    let extracted = extract_edge_curve(master, to_edge_side(side)).ok()?;
    let (p0, p1) = (prev.eval(prev.domain().0), prev.eval(prev.domain().1));
    let (e0, e1) = (
        extracted.eval(extracted.domain().0),
        extracted.eval(extracted.domain().1),
    );
    let direct = crate::vec3::dist(e0, p0) + crate::vec3::dist(e1, p1);
    let flipped = crate::vec3::dist(e0, p1) + crate::vec3::dist(e1, p0);
    if flipped + crate::tolerances::CONFUSION_TOL < direct {
        return Some(reverse_curve(&extracted));
    }
    Some(extracted)
}
