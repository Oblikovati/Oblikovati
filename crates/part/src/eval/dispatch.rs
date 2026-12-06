// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive single-evaluator feature dispatch onto Martensite Shared-Kernel operations.
//!
//! Zero `PartFeatureEvaluator` optional-method traits; every `PartFeatureRecipe` variant is
//! handled exhaustively with quarantined failure isolation.

use super::state::{FeatureHealth, ReplayState};
use crate::{
    graph::{BooleanOp, PartFeatureNode, PartFeatureRecipe},
    kernel::{datums, modify_ops, sketched_ops},
};
use oblikovati_foundation::{Defect, DomainError, FeatureId, FeatureReadKey};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;

/// Evaluate one feature node against `state`, quarantining failures without aborting siblings.
pub(super) fn evaluate_node(
    node: &PartFeatureNode,
    state: &mut ReplayState,
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
) {
    if node.suppressed() {
        state.health.insert(node.id(), FeatureHealth::Suppressed);
        return;
    }
    if let Some(upstream) = first_failed_upstream(node, state) {
        state
            .health
            .insert(node.id(), FeatureHealth::Quarantined(upstream));
        state.failed_features.insert(node.id());
        return;
    }
    match execute_recipe(node, state, sketches, parameters) {
        Ok(()) => {
            state.health.insert(node.id(), FeatureHealth::Healthy);
        }
        Err(cause) => {
            let defect = Defect::new(
                format!("part.{}", node.kind().label()),
                format!("{}", node.id()),
                node.name(),
                cause.to_string(),
            );
            state
                .health
                .insert(node.id(), FeatureHealth::Failed(defect));
            state.failed_features.insert(node.id());
        }
    }
}

fn first_failed_upstream(node: &PartFeatureNode, state: &ReplayState) -> Option<FeatureId> {
    for key in node.reads().keys() {
        if let FeatureReadKey::Feature(dep) = key
            && let Ok(dep_id) = FeatureId::new(dep.0)
            && state.failed_features.contains(&dep_id)
        {
            return Some(dep_id);
        }
    }
    None
}

fn execute_recipe(
    node: &PartFeatureNode,
    state: &mut ReplayState,
    sketches: &DocumentSketches,
    parameters: &ParameterSheet,
) -> Result<(), DomainError> {
    let id = node.id();
    match node.recipe() {
        PartFeatureRecipe::Extrude(r) => {
            let solid = sketched_ops::evaluate_extrude(id, r, sketches, parameters, &state.bodies)?;
            commit_boolean_solid(id, r.operation, r.target_body, solid, state);
        }
        PartFeatureRecipe::Revolve(r) => {
            let solid = sketched_ops::evaluate_revolve(id, r, sketches, parameters, &state.bodies)?;
            commit_boolean_solid(id, r.operation, r.target_body, solid, state);
        }
        PartFeatureRecipe::Sweep(r) => {
            let solid = sketched_ops::evaluate_sweep(id, r, sketches, &state.bodies)?;
            commit_boolean_solid(id, r.operation, r.target_body, solid, state);
        }
        PartFeatureRecipe::Loft(r) => {
            let solid = sketched_ops::evaluate_loft(id, r, sketches, &state.bodies)?;
            commit_boolean_solid(id, r.operation, r.target_body, solid, state);
        }
        _ => execute_modify_or_datum(node, state, parameters)?,
    }
    Ok(())
}

fn execute_modify_or_datum(
    node: &PartFeatureNode,
    state: &mut ReplayState,
    parameters: &ParameterSheet,
) -> Result<(), DomainError> {
    let id = node.id();
    match node.recipe() {
        PartFeatureRecipe::Fillet(r) => {
            let solid = modify_ops::evaluate_fillet(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::Chamfer(r) => {
            let solid = modify_ops::evaluate_chamfer(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::Hole(r) => {
            let solid = modify_ops::evaluate_hole(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::Shell(r) => {
            let solid = modify_ops::evaluate_shell(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::MoveBody(r) => {
            let solid = modify_ops::evaluate_move_body(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::DeleteBody(r) => {
            if state.bodies.remove(&r.target_body).is_none() {
                return Err(DomainError::Validation {
                    subject: format!("{}", r.target_body),
                    expected: "existing live body for DeleteBody".into(),
                });
            }
        }
        PartFeatureRecipe::Combine(r) => {
            let solid = modify_ops::evaluate_combine(id, r, &state.bodies)?;
            if !r.keep_tools {
                r.tool_bodies.iter().for_each(|t| {
                    state.bodies.remove(t);
                });
            }
            replace_body(id, r.base_body, solid, state);
        }
        _ => execute_pattern_datum_or_extended(node, state, parameters)?,
    }
    Ok(())
}

fn execute_pattern_datum_or_extended(
    node: &PartFeatureNode,
    state: &mut ReplayState,
    parameters: &ParameterSheet,
) -> Result<(), DomainError> {
    let id = node.id();
    match node.recipe() {
        PartFeatureRecipe::Draft(r) => {
            let solid = modify_ops::evaluate_draft(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::Split(r) => {
            let solid = modify_ops::evaluate_split(id, r, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::ThickenOffset(r) => {
            let solid = modify_ops::evaluate_thicken_offset(id, r, parameters, &state.bodies)?;
            replace_body(id, r.target_body, solid, state);
        }
        PartFeatureRecipe::Mirror(r) => {
            let solid = modify_ops::evaluate_mirror(id, r, &state.bodies)?;
            if r.join_result {
                replace_body(id, r.target_body, solid, state);
            } else {
                state.bodies.insert(id, solid);
            }
        }
        PartFeatureRecipe::RectangularPattern(r) => {
            let solids = modify_ops::evaluate_rect_pattern(id, r, parameters, &state.bodies)?;
            commit_pattern_solids(id, r.target_body, r.join_result, solids, state);
        }
        PartFeatureRecipe::CircularPattern(r) => {
            let solids = modify_ops::evaluate_circ_pattern(id, r, parameters, &state.bodies)?;
            commit_pattern_solids(id, r.target_body, r.join_result, solids, state);
        }
        PartFeatureRecipe::WorkPlane(r) => {
            let d = datums::evaluate_work_plane(r, &state.datums, parameters)?;
            state.datums.insert(id, d);
        }
        PartFeatureRecipe::WorkAxis(r) => {
            state.datums.insert(id, datums::evaluate_work_axis(r)?);
        }
        PartFeatureRecipe::WorkPoint(r) => {
            let d = datums::evaluate_work_point(r, &state.datums, parameters)?;
            state.datums.insert(id, d);
        }
        PartFeatureRecipe::Extended(ext) => {
            return Err(DomainError::Validation {
                subject: format!("ExtendedFeature({})", ext.legacy_tag),
                expected: "extended feature vertical slice evaluator (M50-T07)".into(),
            });
        }
        _ => {}
    }
    Ok(())
}

fn commit_boolean_solid(
    id: FeatureId,
    op: BooleanOp,
    target_body: Option<FeatureId>,
    solid: crate::kernel::provenance::CheckedSolid,
    state: &mut ReplayState,
) {
    if op != BooleanOp::NewBody {
        if let Some(tid) = target_body {
            state.bodies.remove(&tid);
        } else if let Some(&last) = state.bodies.keys().next_back() {
            state.bodies.remove(&last);
        }
    }
    state.bodies.insert(id, solid);
}

fn replace_body(
    id: FeatureId,
    target: FeatureId,
    solid: crate::kernel::provenance::CheckedSolid,
    state: &mut ReplayState,
) {
    state.bodies.remove(&target);
    state.bodies.insert(id, solid);
}

fn commit_pattern_solids(
    id: FeatureId,
    target: FeatureId,
    joined: bool,
    mut solids: Vec<crate::kernel::provenance::CheckedSolid>,
    state: &mut ReplayState,
) {
    if joined {
        if let Some(first) = solids.pop() {
            replace_body(id, target, first, state);
        }
    } else if let Some(first) = solids.pop() {
        state.bodies.insert(id, first);
    }
}
