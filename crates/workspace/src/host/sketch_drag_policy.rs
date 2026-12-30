// SPDX-License-Identifier: GPL-2.0-only
//! Policy-aware dimension relaxation and geometric constraint removal for `sketch.planMove` (#4171).

use super::sketch_drag::{DragCertificateTuple, run_certified_drag};
use oblikovati_api::{
    Error,
    types::{
        SKETCH_MOVE_DIMENSION_IF_NO_EQUATION, SKETCH_MOVE_DIMENSION_NEVER,
        SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_PROMPT,
        SketchMoveDimensionPolicy, SketchMoveGeometricPolicy,
    },
    wire::{SketchMoveDimensionChange, SketchMoveGeometricChange},
};
use oblikovati_foundation::Quantity;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPoint2D};

pub(super) struct PlannedMoveRelaxation {
    pub(super) cert: DragCertificateTuple,
    pub(super) parameter_updates: Vec<(String, String)>,
    pub(super) dimension_changes: Vec<SketchMoveDimensionChange>,
    pub(super) geometric_changes: Vec<SketchMoveGeometricChange>,
    pub(super) requires_dim_approval: bool,
    pub(super) requires_geom_approval: bool,
}

pub(super) struct DragEvalContext<'a> {
    pub(super) doc: &'a PartDocument,
    pub(super) geom: &'a Sketch2D,
    pub(super) anchors: &'a [SketchPoint2D],
    pub(super) targets: &'a [SketchPoint2D],
    pub(super) method: &'a str,
}

impl DragEvalContext<'_> {
    fn run_drag(
        &self,
        params: &oblikovati_parameters::ParameterCollection<u64>,
        geom: &Sketch2D,
    ) -> Result<DragCertificateTuple, Error> {
        run_certified_drag(params, geom, self.anchors, self.targets, self.method)
    }

    /// The nearest place that the relations permit is also a certified result. Only a drag that
    /// brings each point to its target does not need the policies (#4430).
    fn reaches_targets(&self, moved: &Sketch2D) -> bool {
        self.targets.iter().all(|target| {
            moved.point(target.id).is_ok_and(|point| {
                let away = [0, 1].map(|axis| point.position[axis] - target.position[axis]);
                away[0].hypot(away[1]) <= REACHED_CM
            })
        })
    }
}

/// A point nearer than this to its target, in centimeters, is there.
const REACHED_CM: f64 = 1.0e-6; // tol:metric

pub(super) fn certify_move_with_policies(
    ctx: &DragEvalContext<'_>,
    dim_policy: &SketchMoveDimensionPolicy,
    geom_policy: &SketchMoveGeometricPolicy,
) -> Result<PlannedMoveRelaxation, Error> {
    let strict = ctx.run_drag(ctx.doc.parameters(), ctx.geom);
    if (strict.as_ref()).is_ok_and(|cert| ctx.reaches_targets(&cert.0)) {
        return strict.map(unmodified_relaxation);
    }
    let target_ids: Vec<SketchEntityId> = ctx.targets.iter().map(|p| p.id).collect();
    let relaxed = match try_relax_dimensions(ctx, &target_ids, dim_policy) {
        Err(cause) if strict.is_err() => return Err(cause),
        relaxed => relaxed.ok().flatten(),
    };
    if let Some(relaxed) = relaxed.or_else(|| try_relax_geometric(ctx, &target_ids, geom_policy)) {
        return Ok(relaxed);
    }
    strict.map(unmodified_relaxation)
}

fn unmodified_relaxation(cert: DragCertificateTuple) -> PlannedMoveRelaxation {
    PlannedMoveRelaxation {
        cert,
        parameter_updates: Vec::new(),
        dimension_changes: Vec::new(),
        geometric_changes: Vec::new(),
        requires_dim_approval: false,
        requires_geom_approval: false,
    }
}

fn try_relax_dimensions(
    ctx: &DragEvalContext<'_>,
    target_ids: &[SketchEntityId],
    dim_policy: &SketchMoveDimensionPolicy,
) -> Result<Option<PlannedMoveRelaxation>, Error> {
    if dim_policy.0 == SKETCH_MOVE_DIMENSION_NEVER.0 {
        return Ok(None);
    }
    let candidates = eligible_dimension_candidates(ctx.doc, ctx.geom, target_ids, dim_policy);
    if candidates.is_empty() {
        return Ok(None);
    }
    let Some(free_candidate) = certify_without_dimensions(ctx, &candidates) else {
        return Ok(None);
    };
    build_dimension_relaxation(ctx, &free_candidate, &candidates, dim_policy).map(Some)
}

pub(super) fn eligible_dimension_candidates(
    doc: &PartDocument,
    geom: &Sketch2D,
    target_ids: &[SketchEntityId],
    dim_policy: &SketchMoveDimensionPolicy,
) -> Vec<(usize, u64, u64)> {
    let skip_equations = dim_policy.0 == SKETCH_MOVE_DIMENSION_IF_NO_EQUATION.0;
    geom.driving_dimensions_touching(target_ids)
        .into_iter()
        .filter(|&(_, _, pid)| {
            !skip_equations
                || doc
                    .parameters()
                    .drivers(pid)
                    .is_ok_and(|drivers| drivers.is_empty())
        })
        .collect()
}

fn certify_without_dimensions(
    ctx: &DragEvalContext<'_>,
    candidates: &[(usize, u64, u64)],
) -> Option<Sketch2D> {
    let mut relaxed = ctx.geom.clone();
    for &(_, cid, _) in candidates {
        relaxed.remove_constraint_raw(cid, true).ok()?;
    }
    let cert = ctx.run_drag(ctx.doc.parameters(), &relaxed).ok()?;
    ctx.reaches_targets(&cert.0).then_some(cert.0)
}

fn build_dimension_relaxation(
    ctx: &DragEvalContext<'_>,
    free_candidate: &Sketch2D,
    candidates: &[(usize, u64, u64)],
    dim_policy: &SketchMoveDimensionPolicy,
) -> Result<PlannedMoveRelaxation, Error> {
    let seeded = ctx
        .geom
        .with_point_positions_from(free_candidate)
        .map_err(|e| Error(e.to_string()))?;
    let approval = dim_policy.0 == SKETCH_MOVE_DIMENSION_PROMPT.0;
    let (params, updates, changes) =
        compute_dimension_updates(ctx.doc, &seeded, candidates, approval)?;
    let cert = run_certified_drag(&params, &seeded, ctx.anchors, ctx.targets, ctx.method)?;
    let mut plan = unmodified_relaxation(cert);
    plan.requires_dim_approval = approval && !changes.is_empty();
    plan.parameter_updates = updates;
    plan.dimension_changes = changes;
    Ok(plan)
}

pub(super) type DimensionUpdateSet = (
    oblikovati_parameters::ParameterCollection<u64>,
    Vec<(String, String)>,
    Vec<SketchMoveDimensionChange>,
);

struct RelaxedDimensionEntry {
    update: (String, String),
    change: SketchMoveDimensionChange,
}

struct DimRelaxer<'a> {
    params: oblikovati_parameters::ParameterCollection<u64>,
    units: oblikovati_foundation::UnitsOfMeasure,
    seeded: &'a Sketch2D,
    approval_required: bool,
}

impl<'a> DimRelaxer<'a> {
    fn new(doc: &PartDocument, seeded: &'a Sketch2D, approval_required: bool) -> Self {
        let params = doc.parameters().clone();
        let units = params.units().clone();
        Self {
            params,
            units,
            seeded,
            approval_required,
        }
    }

    fn relax_one(
        &mut self,
        (idx, cid, pid): (usize, u64, u64),
    ) -> Result<Option<RelaxedDimensionEntry>, Error> {
        let Some(param) = self.params.get(pid) else {
            return Ok(None);
        };
        let (name, before) = (param.name.clone(), param.source.clone());
        let after = self.measure_and_update_param(cid, pid)?;
        Ok(Some(build_relaxed_dimension_entry(
            idx,
            name,
            before,
            after,
            self.approval_required,
        )))
    }

    fn measure_and_update_param(&mut self, cid: u64, pid: u64) -> Result<String, Error> {
        let (val, dim) = self
            .seeded
            .measure_dimension_raw(cid)
            .map_err(|e| Error(e.to_string()))?;
        let after = format_preferred_expression(&self.units, val, dim);
        self.params
            .set_expression(pid, &after)
            .map_err(|e| Error(e.to_string()))?;
        Ok(after)
    }
}

pub(super) fn compute_dimension_updates(
    doc: &PartDocument,
    seeded: &Sketch2D,
    candidates: &[(usize, u64, u64)],
    approval_required: bool,
) -> Result<DimensionUpdateSet, Error> {
    let mut relaxer = DimRelaxer::new(doc, seeded, approval_required);
    let (mut updates, mut changes) = (Vec::new(), Vec::new());
    for &candidate in candidates {
        if let Some(entry) = relaxer.relax_one(candidate)? {
            updates.push(entry.update);
            changes.push(entry.change);
        }
    }
    Ok((relaxer.params, updates, changes))
}

fn build_relaxed_dimension_entry(
    idx: usize,
    name: String,
    before_expression: String,
    after_expression: String,
    approval_required: bool,
) -> RelaxedDimensionEntry {
    let change = SketchMoveDimensionChange {
        index: idx as i64,
        before_expression,
        after_expression: after_expression.clone(),
        approval_required,
    };
    RelaxedDimensionEntry {
        update: (name, after_expression),
        change,
    }
}

fn format_preferred_expression(
    units: &oblikovati_foundation::UnitsOfMeasure,
    value: f64,
    dim: oblikovati_foundation::Dimension,
) -> String {
    let preferred = units.to_preferred(Quantity::new(value, dim));
    let suffix = units.preferred_name(dim);
    format!("{preferred:.6} {suffix}")
}

type GeomCandidate = (usize, u64, String, Vec<u64>);

fn try_relax_geometric(
    ctx: &DragEvalContext<'_>,
    target_ids: &[SketchEntityId],
    geom_policy: &SketchMoveGeometricPolicy,
) -> Option<PlannedMoveRelaxation> {
    if geom_policy.0 == SKETCH_MOVE_GEOMETRIC_NEVER.0 {
        return None;
    }
    let candidates = ctx.geom.geometric_constraints_touching(target_ids);
    let approval_required = geom_policy.0 == SKETCH_MOVE_GEOMETRIC_PROMPT.0;
    candidates
        .iter()
        .find_map(|c| try_remove_subset(ctx, std::slice::from_ref(c), approval_required))
        .or_else(|| {
            (candidates.len() > 1)
                .then(|| try_remove_subset(ctx, &candidates, approval_required))
                .flatten()
        })
}

fn try_remove_subset(
    ctx: &DragEvalContext<'_>,
    subset: &[GeomCandidate],
    approval_required: bool,
) -> Option<PlannedMoveRelaxation> {
    let mut relaxed = ctx.geom.clone();
    for (_, cid, _, _) in subset {
        relaxed.remove_constraint_raw(*cid, false).ok()?;
    }
    let cert = ctx.run_drag(ctx.doc.parameters(), &relaxed).ok()?;
    if !ctx.reaches_targets(&cert.0) {
        return None;
    }
    let geometric_changes = build_geometric_changes(subset, approval_required);
    let mut plan = unmodified_relaxation(cert);
    plan.requires_geom_approval = approval_required && !geometric_changes.is_empty();
    plan.geometric_changes = geometric_changes;
    Some(plan)
}

fn build_geometric_changes(
    subset: &[GeomCandidate],
    approval_required: bool,
) -> Vec<SketchMoveGeometricChange> {
    subset
        .iter()
        .map(|(idx, _, kind, ids)| SketchMoveGeometricChange {
            index: *idx as i64,
            kind: (*kind).to_owned(),
            entities: Some(ids.clone()),
            approval_required,
        })
        .collect()
}
