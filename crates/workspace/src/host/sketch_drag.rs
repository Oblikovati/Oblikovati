// SPDX-License-Identifier: GPL-2.0-only
//! Certified constraint-preserving 2D sketch drag and move wire handlers (`#4171`).
//!
//! Routes `sketch.planMove` / `sketch.commitMove` through the unified exact-affine + nonlinear
//! KKT/SOSC certificate solver in `oblikovati-sketch`, while `sketch.transform` handles only the
//! canonical rigid/copy operations (`move`, `rotate`, `copy`, `mirror`).

use super::{
    decode_wire_arguments, encode_wire_reply,
    sketch::{active_part, active_part_id, sketch_err},
    sketch_drag_policy::{
        DragEvalContext, MoveRelaxation, PlannedMoveRelaxation, certify_move_with_policies,
    },
    sketch_entity_input::resolve_sketch_id,
    sketch_transform::apply_exact_transform,
};
use crate::workspace_state::{CertifiedMoveScope, PendingSketchMovePlan, WorkspaceState};
use oblikovati_api::{
    Error,
    types::{
        SKETCH_MOVE_DIMENSION_ALWAYS, SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
        SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_ALWAYS,
        SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_PROMPT, SketchMoveDimensionPolicy,
        SketchMoveGeometricPolicy, SketchSettings,
    },
    wire::*,
};
use oblikovati_foundation::{Document, DocumentId, DomainError};
use oblikovati_parameters::ParameterCollection;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, PlacedSketch, Sketch2D, SketchEntityId, SketchPoint2D};

/// Certified preview snapshot stored for an active `sketch.planMove` token (#4171).
#[derive(Clone, Debug, PartialEq)]
pub struct CertifiedMovePreview {
    /// Mathematical certification scope achieved (`GlobalAffine`, `ExactFeasibleTarget`, or `LocalStrictMinimum`).
    pub scope: CertifiedMoveScope,
    /// Solved preview point positions in sketch coordinates (cm).
    pub preview_points: Vec<SketchPoint2D>,
    /// Verified maximum constraint residual on the candidate binary64 sketch.
    pub max_constraint_residual: f64,
    /// Verified KKT projected-gradient residual (`0.0` for exact affine certificates).
    pub kkt_residual: f64,
    /// Tolerance bound certifying the stored candidate coordinates.
    pub tolerance: f64,
    /// True when the certified candidate differs from the starting sketch geometry.
    pub changed: bool,
}

impl CertifiedMovePreview {
    pub(crate) fn from_plan(plan: &PendingSketchMovePlan) -> Self {
        Self {
            scope: plan.scope,
            preview_points: plan.certified.points().to_vec(),
            max_constraint_residual: plan.max_constraint_residual,
            kkt_residual: plan.kkt_residual,
            tolerance: plan.tolerance,
            changed: plan.changed,
        }
    }
}

pub(super) fn sketch_transform(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: TransformSketchArgs = decode_wire_arguments(METHOD_SKETCH_TRANSFORM, request)?;
    apply_exact_transform(ws, &args)
}

/// Plan a read-only certified affine + nonlinear 2D sketch drag (`sketch.planMove`, #4171).
pub(super) fn plan_sketch_move(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: PlanSketchMoveArgs = decode_wire_arguments(METHOD_SKETCH_PLAN_MOVE, request)?;
    validate_move_policies(&args.dimension_policy, &args.geometric_policy)?;
    let plan = certify_move_plan(ws, &args, &MoveRelaxation::of_request(&args))?;
    let dimensions = plan.dimension_changes.clone();
    let geometric = plan.geometric_changes.clone();
    let token = store_move_plan(ws, plan);
    encode_wire_reply(&PlanSketchMoveResult {
        token,
        dimensions: Some(dimensions),
        geometric: Some(geometric),
    })
}

/// Commit a previously planned certified drag atomically (`sketch.commitMove`, #4171).
pub(super) fn commit_sketch_move(
    ws: &mut WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CommitSketchMoveArgs = decode_wire_arguments(METHOD_SKETCH_COMMIT_MOVE, request)?;
    let id = validate_pending_commit(ws, &args)?;
    let plan = take_move_plan(ws, &args.token)?;
    apply_committed_move_plan(ws, id, plan)?;
    encode_wire_reply(&CommitSketchMoveResult { committed: true })
}

fn validate_pending_commit(
    ws: &WorkspaceState,
    args: &CommitSketchMoveArgs,
) -> Result<DocumentId, Error> {
    let plan = ws.session_scalars.sketch.pending_sketch_moves.get(&args.token).ok_or_else(|| {
        Error(format!(
            "sketch.commitMove token {:?}: expected an active unused token from sketch.planMove",
            args.token
        ))
    })?;
    let id = verify_plan_fresh(ws, plan)?;
    verify_commit_approvals(plan, args)?;
    Ok(id)
}

fn verify_commit_approvals(
    plan: &PendingSketchMovePlan,
    args: &CommitSketchMoveArgs,
) -> Result<(), Error> {
    if plan.requires_dim_approval && !args.approve_dimensions {
        return Err(Error(
            "sketch.commitMove approval required [DimensionApprovalRequired]: pending dimension changes require approveDimensions=true"
                .into(),
        ));
    }
    if plan.requires_geom_approval && !args.approve_geometric {
        return Err(Error(
            "sketch.commitMove approval required [GeometricApprovalRequired]: pending geometric constraint removals require approveGeometric=true"
                .into(),
        ));
    }
    Ok(())
}

fn apply_committed_move_plan(
    ws: &mut WorkspaceState,
    id: DocumentId,
    plan: PendingSketchMovePlan,
) -> Result<(), Error> {
    if !plan.changed && plan.parameter_updates.is_empty() {
        return Ok(());
    }
    ws.edit_part(id, "Move Sketch Geometry", |part| {
        for (name, expression) in &plan.parameter_updates {
            part.set_parameter_expression(name, expression)?;
        }
        part.replace_sketch_geometry(plan.sketch, plan.certified)
    })
    .map_err(|e| Error(e.to_string()))?;
    Ok(())
}

fn certify_move_plan(
    ws: &WorkspaceState,
    args: &PlanSketchMoveArgs,
    rules: &MoveRelaxation,
) -> Result<PendingSketchMovePlan, Error> {
    let (doc, sketch, placed) = resolve_move_sketch(ws, args.sketch_index)?;
    let geom = placed.geometry();
    let relaxed = certify_move_of(doc, placed, args, rules)?;
    let meta = PlanMeta::from_doc(doc, sketch, !relaxed.cert.0.same_recipe(geom));
    Ok(build_pending_plan(meta, relaxed))
}

fn certify_move_of(
    doc: &PartDocument,
    placed: &PlacedSketch,
    args: &PlanSketchMoveArgs,
    rules: &MoveRelaxation,
) -> Result<PlannedMoveRelaxation, Error> {
    let (entities, vector) = (args.entities.as_deref(), args.vector.as_deref());
    let method = METHOD_SKETCH_PLAN_MOVE;
    let ctx = DragEvalContext {
        doc,
        geom: placed.geometry(),
        anchors: &collect_projected_anchors(placed),
        targets: &build_drag_targets(placed.geometry(), method, entities, vector)?,
        method,
        reach: rules.reach,
    };
    certify_move_with_policies(&ctx, rules)
}

/// Plan a drag with the pointer. Relax Mode of the document tells what it can change (#4430).
pub(crate) fn plan_pointer_drag(
    ws: &WorkspaceState,
    args: &PlanSketchMoveArgs,
    (settings, reach): (&SketchSettings, f64),
) -> Result<PendingSketchMovePlan, Error> {
    certify_move_plan(ws, args, &MoveRelaxation::of_settings(settings, reach))
}

/// Put a planned drag into the document as one step of Undo.
pub(crate) fn commit_pointer_drag(
    ws: &mut WorkspaceState,
    plan: PendingSketchMovePlan,
) -> Result<(), Error> {
    let id = active_part_id(ws)?;
    apply_committed_move_plan(ws, id, plan)
}

fn resolve_move_sketch(
    ws: &WorkspaceState,
    sketch_index: i64,
) -> Result<(&PartDocument, DocumentSketchId, &PlacedSketch), Error> {
    let doc = active_part(ws)?;
    let sketch = resolve_sketch_id(doc, sketch_index).map_err(domain_err)?;
    let placed = doc
        .sketches()
        .get(sketch)
        .map_err(|e| Error(e.to_string()))?;
    Ok((doc, sketch, placed))
}

pub(super) fn collect_projected_anchors(placed: &PlacedSketch) -> Vec<SketchPoint2D> {
    let geom = placed.geometry();
    let mut ids: Vec<SketchEntityId> = placed
        .point_projections()
        .iter()
        .map(|binding| binding.anchor)
        .chain(
            placed
                .geometry_projections()
                .iter()
                .filter(|proj| proj.ground_constraint.is_none())
                .flat_map(|proj| proj.points.iter().copied()),
        )
        .collect();
    ids.sort_by_key(|id| id.0);
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| geom.point(id).ok().copied())
        .collect()
}

pub(super) type DragCertificateTuple = (Sketch2D, CertifiedMoveScope, f64, f64, f64);

struct PlanMeta {
    doc_id: DocumentId,
    doc_generation: u64,
    sketch: DocumentSketchId,
    changed: bool,
}

impl PlanMeta {
    fn from_doc(doc: &PartDocument, sketch: DocumentSketchId, changed: bool) -> Self {
        Self {
            doc_id: doc.base().id(),
            doc_generation: doc.generation(),
            sketch,
            changed,
        }
    }
}

fn build_pending_plan(meta: PlanMeta, r: PlannedMoveRelaxation) -> PendingSketchMovePlan {
    PendingSketchMovePlan {
        doc_id: meta.doc_id,
        doc_generation: meta.doc_generation,
        sketch: meta.sketch,
        certified: r.cert.0,
        changed: meta.changed,
        scope: r.cert.1,
        max_constraint_residual: r.cert.2,
        kkt_residual: r.cert.3,
        tolerance: r.cert.4,
        parameter_updates: r.parameter_updates,
        dimension_changes: r.dimension_changes,
        geometric_changes: r.geometric_changes,
        requires_dim_approval: r.requires_dim_approval,
        requires_geom_approval: r.requires_geom_approval,
    }
}

fn validate_move_policies(
    dim: &SketchMoveDimensionPolicy,
    geom: &SketchMoveGeometricPolicy,
) -> Result<(), Error> {
    validate_dimension_policy(dim)?;
    validate_geometric_policy(geom)
}

fn validate_dimension_policy(dim: &SketchMoveDimensionPolicy) -> Result<(), Error> {
    let valid = [
        SKETCH_MOVE_DIMENSION_NEVER.0.as_ref(),
        SKETCH_MOVE_DIMENSION_ALWAYS.0.as_ref(),
        SKETCH_MOVE_DIMENSION_PROMPT.0.as_ref(),
        SKETCH_MOVE_DIMENSION_IF_NO_EQUATION.0.as_ref(),
    ]
    .contains(&dim.0.as_ref());
    if !valid {
        return Err(Error(format!(
            "sketch.planMove dimensionPolicy {:?}: expected \"never\", \"prompt\", \"ifNoEquation\", or \"always\"",
            dim.0
        )));
    }
    Ok(())
}

fn validate_geometric_policy(geom: &SketchMoveGeometricPolicy) -> Result<(), Error> {
    let valid = [
        SKETCH_MOVE_GEOMETRIC_NEVER.0.as_ref(),
        SKETCH_MOVE_GEOMETRIC_ALWAYS.0.as_ref(),
        SKETCH_MOVE_GEOMETRIC_PROMPT.0.as_ref(),
    ]
    .contains(&geom.0.as_ref());
    if !valid {
        return Err(Error(format!(
            "sketch.planMove geometricPolicy {:?}: expected \"never\", \"prompt\", or \"always\"",
            geom.0
        )));
    }
    Ok(())
}

fn store_move_plan(ws: &mut WorkspaceState, plan: PendingSketchMovePlan) -> String {
    ws.session_scalars.sketch.next_move_token += 1;
    let token = format!("move-{}", ws.session_scalars.sketch.next_move_token);
    ws.session_scalars
        .sketch
        .pending_sketch_moves
        .insert(token.clone(), plan);
    token
}

fn take_move_plan(ws: &mut WorkspaceState, token: &str) -> Result<PendingSketchMovePlan, Error> {
    ws.session_scalars.sketch.pending_sketch_moves.remove(token).ok_or_else(|| {
        Error(format!(
            "sketch.commitMove token {token:?}: expected an active unused token from sketch.planMove"
        ))
    })
}

fn verify_plan_fresh(
    ws: &WorkspaceState,
    plan: &PendingSketchMovePlan,
) -> Result<DocumentId, Error> {
    let id = active_part_id(ws)?;
    if id != plan.doc_id {
        return Err(Error(format!(
            "sketch.commitMove active document {}: expected planned document {}",
            id.raw(),
            plan.doc_id.raw()
        )));
    }
    check_plan_generation(ws, plan.doc_generation)?;
    Ok(id)
}

fn check_plan_generation(ws: &WorkspaceState, expected: u64) -> Result<(), Error> {
    let generation = active_part(ws)?.generation();
    if generation != expected {
        return Err(Error(format!(
            "sketch.commitMove stale token: document generation {generation} differs from planned generation {expected}"
        )));
    }
    Ok(())
}

pub(super) fn run_certified_drag(
    params: &ParameterCollection<u64>,
    geom: &Sketch2D,
    anchors: &[SketchPoint2D],
    targets: &[SketchPoint2D],
    method: &str,
) -> Result<DragCertificateTuple, Error> {
    let cert = geom
        .certify_constrained_drag_details(params, anchors, targets)
        .map_err(|e| Error(e.to_string()))?
        .map_err(|d| drag_decline_err(method, d.label(), d.detail()))?;
    let scope = parse_move_scope(cert.kind_label(), cert.min_reduced_eigenvalue());
    let (max_res, kkt_res, tol) = (
        cert.max_constraint_residual(),
        cert.kkt_residual(),
        cert.tolerance(),
    );
    Ok((cert.into_candidate(), scope, max_res, kkt_res, tol))
}

fn drag_decline_err(method: &str, label: &str, detail: &str) -> Error {
    Error(format!(
        "{method} certified drag declined [{label}]: {detail}"
    ))
}

fn parse_move_scope(label: &str, min_eig: Option<f64>) -> CertifiedMoveScope {
    match label {
        "GlobalAffine" => CertifiedMoveScope::GlobalAffine,
        "ExactFeasibleTarget" => CertifiedMoveScope::ExactFeasibleTarget,
        _ => CertifiedMoveScope::LocalStrictMinimum {
            min_reduced_eigenvalue: min_eig.unwrap_or(0.0),
        },
    }
}

pub(super) fn build_drag_targets(
    geom: &Sketch2D,
    method: &str,
    raw_entities: Option<&[u64]>,
    raw_vector: Option<&[f64]>,
) -> Result<Vec<SketchPoint2D>, Error> {
    let entities = raw_entities.unwrap_or_default();
    if entities.is_empty() {
        return Err(Error(format!(
            "{method} entities []: expected at least one point or entity id"
        )));
    }
    let delta = decode_vector_cm(method, raw_vector)?;
    let point_ids = collect_sorted_target_points(geom, entities)?;
    point_ids
        .into_iter()
        .map(|id| shifted_target(geom, id, delta))
        .collect()
}

fn collect_sorted_target_points(
    geom: &Sketch2D,
    entities: &[u64],
) -> Result<Vec<SketchEntityId>, Error> {
    let mut point_ids = Vec::new();
    for &raw in entities {
        collect_entity_points(geom, SketchEntityId(raw), &mut point_ids).map_err(domain_err)?;
    }
    point_ids.sort_by_key(|id| id.0);
    point_ids.dedup();
    Ok(point_ids)
}
fn collect_entity_points(
    geom: &Sketch2D,
    id: SketchEntityId,
    out: &mut Vec<SketchEntityId>,
) -> Result<(), DomainError> {
    if geom.point(id).is_ok() {
        out.push(id);
    } else if let Ok(line) = geom.line(id) {
        out.extend(line.endpoints);
    } else if !collect_curved_entity_points(geom, id, out) {
        return Err(sketch_err(format!("owned sketch entity {id:?}")));
    }
    Ok(())
}

fn collect_curved_entity_points(
    geom: &Sketch2D,
    id: SketchEntityId,
    out: &mut Vec<SketchEntityId>,
) -> bool {
    if let Some(circle) = geom.circles().iter().find(|c| c.id == id) {
        out.push(circle.center);
    } else if let Some(arc) = geom.arcs().iter().find(|a| a.id == id) {
        out.extend([arc.center, arc.start, arc.end]);
    } else if let Some(ellipse) = geom.ellipses().iter().find(|e| e.id() == id) {
        out.push(ellipse.center());
    } else if let Some(spline) = geom.splines().iter().find(|s| s.id() == id) {
        out.extend(spline.points().iter().copied());
    } else {
        return false;
    }
    true
}

fn shifted_target(
    geom: &Sketch2D,
    id: SketchEntityId,
    delta: [f64; 2],
) -> Result<SketchPoint2D, Error> {
    let pt = geom.point(id).map_err(|e| Error(e.to_string()))?;
    Ok(SketchPoint2D {
        id,
        position: [pt.position[0] + delta[0], pt.position[1] + delta[1]],
    })
}

/// The API contract gives each plain vector and position of a sketch in centimetres (#4426).
pub(super) fn decode_vector_cm(method: &str, raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    let raw = raw.unwrap_or_default();
    match raw {
        [dx, dy] if dx.is_finite() && dy.is_finite() => Ok([*dx, *dy]),
        _ => Err(Error(format!(
            "{method} vector {raw:?}: expected [dx, dy] with finite coordinates in cm"
        ))),
    }
}

fn domain_err(err: DomainError) -> Error {
    Error(err.to_string())
}
