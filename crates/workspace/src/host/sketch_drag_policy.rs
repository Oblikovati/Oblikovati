// SPDX-License-Identifier: GPL-2.0-only
//! Policy-aware dimension relaxation and geometric constraint removal for `sketch.planMove` (#4171).

use super::sketch_drag::{DragCertificateTuple, run_certified_drag};
use oblikovati_api::{
    Error,
    types::*,
    wire::{PlanSketchMoveArgs, SketchMoveDimensionChange, SketchMoveGeometricChange},
};
use oblikovati_command_core::SketchApplicationOptions;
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

/// What a move may change when the relations of the sketch stop it.
pub(super) struct MoveRelaxation {
    dimensions: SketchMoveDimensionPolicy,
    geometric: SketchMoveGeometricPolicy,
    /// The relations that Relax Mode can remove. A request can remove each relation.
    relaxed: Option<SketchRelaxTypes>,
    /// A point nearer than this to its target, in centimeters, is there.
    pub(super) reach: f64,
}

impl MoveRelaxation {
    /// The caller of the API decides.
    pub(super) fn of_request(args: &PlanSketchMoveArgs) -> Self {
        Self {
            dimensions: args.dimension_policy.clone(),
            geometric: args.geometric_policy.clone(),
            relaxed: None,
            reach: REACHED_CM,
        }
    }

    /// Relax Mode of the document decides. Without it, each relation stays. `reach` is the size of
    /// the pointer, because the user cannot put it exactly on a direction that a relation permits.
    pub(super) fn of_settings(settings: &SketchSettings, reach: f64) -> Self {
        let is_on = settings.enable_relax_mode;
        let dimensions = match settings.keep_dimensions_with_equation_in_relax_mode {
            _ if !is_on => SKETCH_MOVE_DIMENSION_NEVER,
            true => SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
            false => SKETCH_MOVE_DIMENSION_ALWAYS,
        };
        let geometric = [SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_ALWAYS];
        Self {
            dimensions,
            geometric: geometric[usize::from(is_on)].clone(),
            relaxed: Some(SketchApplicationOptions::relaxed_types(settings)),
            reach: reach.max(REACHED_CM),
        }
    }

    /// The drag keeps all dimensions and relations.
    pub(super) fn none() -> Self {
        Self {
            dimensions: SKETCH_MOVE_DIMENSION_NEVER,
            geometric: SKETCH_MOVE_GEOMETRIC_NEVER,
            relaxed: None,
            reach: REACHED_CM,
        }
    }

    fn can_remove(&self, kind: &str) -> bool {
        self.relaxed.is_none_or(|types| {
            relax_type_of(kind).is_some_and(|relation| types.0 & relation.0 != 0)
        })
    }
}

/// The choice of Relax Mode for each kind of relation. Offsets and patterns have none, thus they
/// stay.
const RELAX_CHOICES: [(GeometricConstraintKind, SketchRelaxTypes); 19] = [
    (GEO_CONSTRAINT_COINCIDENT, SKETCH_RELAX_COINCIDENT),
    (GEO_CONSTRAINT_MIDPOINT, SKETCH_RELAX_COINCIDENT),
    (GEO_CONSTRAINT_POINT_ON_LINE, SKETCH_RELAX_COINCIDENT),
    (GEO_CONSTRAINT_POINT_ON_CIRCLE, SKETCH_RELAX_COINCIDENT),
    (GEO_CONSTRAINT_COLLINEAR, SKETCH_RELAX_COLLINEAR),
    (GEO_CONSTRAINT_CONCENTRIC, SKETCH_RELAX_CONCENTRIC),
    (GEO_CONSTRAINT_FIX, SKETCH_RELAX_FIX),
    (GEO_CONSTRAINT_GROUND, SKETCH_RELAX_FIX),
    (GEO_CONSTRAINT_PARALLEL, SKETCH_RELAX_PARALLEL),
    (GEO_CONSTRAINT_PERPENDICULAR, SKETCH_RELAX_PERPENDICULAR),
    (GEO_CONSTRAINT_HORIZONTAL, SKETCH_RELAX_HORIZONTAL),
    (GEO_CONSTRAINT_HORIZONTAL_ALIGN, SKETCH_RELAX_HORIZONTAL),
    (GEO_CONSTRAINT_VERTICAL, SKETCH_RELAX_VERTICAL),
    (GEO_CONSTRAINT_VERTICAL_ALIGN, SKETCH_RELAX_VERTICAL),
    (GEO_CONSTRAINT_TANGENT, SKETCH_RELAX_TANGENT),
    (GEO_CONSTRAINT_SMOOTH, SKETCH_RELAX_SMOOTH),
    (GEO_CONSTRAINT_SYMMETRY, SKETCH_RELAX_SYMMETRIC),
    (GEO_CONSTRAINT_EQUAL_LENGTH, SKETCH_RELAX_EQUAL),
    (GEO_CONSTRAINT_EQUAL_RADIUS, SKETCH_RELAX_EQUAL),
];

fn relax_type_of(kind: &str) -> Option<SketchRelaxTypes> {
    let mut choices = RELAX_CHOICES.into_iter();
    choices.find_map(|(known, choice)| (known.0 == kind).then_some(choice))
}

pub(super) struct DragEvalContext<'a> {
    pub(super) doc: &'a PartDocument,
    pub(super) geom: &'a Sketch2D,
    pub(super) anchors: &'a [SketchPoint2D],
    pub(super) targets: &'a [SketchPoint2D],
    pub(super) method: &'a str,
    pub(super) reach: f64,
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
    /// A point that did not move is not at the pointer, although the pointer is larger than the drag.
    pub(super) fn reaches_targets(&self, moved: &Sketch2D) -> bool {
        self.are_within(moved, REACHED_CM)
            || self.are_within(moved, self.reach) && self.moves(moved)
    }

    fn are_within(&self, moved: &Sketch2D, reach: f64) -> bool {
        self.targets.iter().all(|target| {
            moved
                .point(target.id)
                .is_ok_and(|point| distance(point.position, target.position) <= reach)
        })
    }

    fn moves(&self, moved: &Sketch2D) -> bool {
        self.targets.iter().any(|target| {
            let place = |sketch: &Sketch2D| sketch.point(target.id).ok().map(|at| at.position);
            let ends = place(self.geom).zip(place(moved));
            ends.is_some_and(|(from, to)| distance(from, to) > REACHED_CM)
        })
    }
}

fn distance(from: [f64; 2], to: [f64; 2]) -> f64 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// A point nearer than this to its target, in centimeters, is there.
const REACHED_CM: f64 = 1.0e-6; // tol:metric

pub(super) fn certify_move_with_policies(
    ctx: &DragEvalContext<'_>,
    rules: &MoveRelaxation,
) -> Result<PlannedMoveRelaxation, Error> {
    let strict = ctx.run_drag(ctx.doc.parameters(), ctx.geom);
    if (strict.as_ref()).is_ok_and(|cert| ctx.reaches_targets(&cert.0)) {
        return strict.map(unmodified_relaxation);
    }
    let target_ids: Vec<SketchEntityId> = ctx.targets.iter().map(|p| p.id).collect();
    let relaxed = match try_relax_dimensions(ctx, &target_ids, &rules.dimensions) {
        Err(cause) if strict.is_err() => return Err(cause),
        relaxed => relaxed.ok().flatten(),
    };
    let relaxed = relaxed
        .or_else(|| try_relax_geometric(ctx, &target_ids, rules))
        .or_else(|| try_relax_both(ctx, &target_ids, rules));
    relaxed.map_or_else(|| strict.map(unmodified_relaxation), Ok)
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

pub(super) fn certify_without_dimensions(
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
    let seeded = ctx.geom.with_point_positions_from(free_candidate);
    let seeded = seeded.map_err(|e| Error(e.to_string()))?;
    let approval = dim_policy.0 == SKETCH_MOVE_DIMENSION_PROMPT.0;
    let (params, updates, changes) =
        compute_dimension_updates(ctx.doc, &seeded, candidates, approval)?;
    let targets = targets_at_sizes(ctx, &params, &seeded)?;
    let cert = run_certified_drag(&params, &seeded, ctx.anchors, &targets, ctx.method)?;
    Ok(PlannedMoveRelaxation {
        requires_dim_approval: approval && !changes.is_empty(),
        parameter_updates: updates,
        dimension_changes: changes,
        ..unmodified_relaxation(cert)
    })
}

/// The places of the dragged points at the written dimension values. An expression has six decimals,
/// thus no solution of a fully constrained sketch is exactly at the pointer (#4430).
fn targets_at_sizes(
    ctx: &DragEvalContext<'_>,
    params: &oblikovati_parameters::ParameterCollection<u64>,
    seeded: &Sketch2D,
) -> Result<Vec<SketchPoint2D>, Error> {
    let solved =
        seeded.solve_with_grounded_points(params, ctx.anchors, Default::default(), || false);
    let solved = solved.map_err(|cause| Error(cause.to_string()))?;
    let points = ctx.targets.iter();
    let points = points.map(|target| solved.candidate().point(target.id).cloned());
    points
        .collect::<Result<_, _>>()
        .map_err(|cause| Error(cause.to_string()))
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
    rules: &MoveRelaxation,
) -> Option<PlannedMoveRelaxation> {
    let candidates = removable_relations(ctx, target_ids, rules);
    let approval_required = rules.geometric.0 == SKETCH_MOVE_GEOMETRIC_PROMPT.0;
    smallest_removal(&candidates, |subset| {
        try_remove_subset(ctx, subset, approval_required)
    })
}

/// A dimension and a relation can stop the same drag. Only Relax Mode changes both, because Move
/// asks the user about one of them.
fn try_relax_both(
    ctx: &DragEvalContext<'_>,
    target_ids: &[SketchEntityId],
    rules: &MoveRelaxation,
) -> Option<PlannedMoveRelaxation> {
    rules.relaxed?;
    let candidates = removable_relations(ctx, target_ids, rules);
    smallest_removal(&candidates, |subset| {
        let freed = without_relations(ctx.geom, subset)?;
        let free = DragEvalContext {
            geom: &freed,
            ..*ctx
        };
        let relaxed = try_relax_dimensions(&free, target_ids, &rules.dimensions);
        let mut plan = relaxed.ok().flatten()?;
        plan.geometric_changes = build_geometric_changes(subset, false);
        Some(plan)
    })
}

fn removable_relations(
    ctx: &DragEvalContext<'_>,
    target_ids: &[SketchEntityId],
    rules: &MoveRelaxation,
) -> Vec<GeomCandidate> {
    if rules.geometric.0 == SKETCH_MOVE_GEOMETRIC_NEVER.0 {
        return Vec::new();
    }
    let mut relations = ctx.geom.geometric_constraints_touching(target_ids);
    // The origin of a sketch is a grounded point. Fix grounds a line, and gives a different relation
    // to a point, thus a drag can free those but not the origin.
    let is_origin = |kind: &str, on: &[u64]| kind == GEO_CONSTRAINT_GROUND.0 && on.len() == 1;
    relations.retain(|(_, _, kind, on)| {
        rules.can_remove(kind) && !(rules.relaxed.is_some() && is_origin(kind, on))
    });
    relations
}

/// The first single relation that is sufficient. Otherwise all of them, without those that can
/// stay: a drag must not remove a relation that does not stop it.
fn smallest_removal(
    candidates: &[GeomCandidate],
    attempt: impl Fn(&[GeomCandidate]) -> Option<PlannedMoveRelaxation>,
) -> Option<PlannedMoveRelaxation> {
    let mut each = candidates.iter();
    if let Some(plan) = each.find_map(|one| attempt(std::slice::from_ref(one))) {
        return Some(plan);
    }
    let mut removed = candidates.to_vec();
    let mut plan = (removed.len() > 1).then(|| attempt(&removed)).flatten()?;
    for relation in candidates {
        let mut fewer = removed.clone();
        fewer.retain(|(_, id, ..)| *id != relation.1);
        if let Some(smaller) = attempt(&fewer) {
            (plan, removed) = (smaller, fewer);
        }
    }
    Some(plan)
}

fn without_relations(geometry: &Sketch2D, subset: &[GeomCandidate]) -> Option<Sketch2D> {
    let mut freed = geometry.clone();
    for (_, id, ..) in subset {
        freed.remove_constraint_raw(*id, false).ok()?;
    }
    Some(freed)
}

fn try_remove_subset(
    ctx: &DragEvalContext<'_>,
    subset: &[GeomCandidate],
    approval_required: bool,
) -> Option<PlannedMoveRelaxation> {
    let relaxed = without_relations(ctx.geom, subset)?;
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
