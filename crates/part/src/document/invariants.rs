// SPDX-License-Identifier: GPL-2.0-only
//! Atomic cross-field invariant helpers for [`super::PartDocument`].

use crate::{
    graph::PartFeatureGraph,
    model_state::{
        ModelStateMembers, ModelStateParameterBase, ModelStateParameterTable,
        ModelStateParameterValue,
    },
};
use oblikovati_foundation::{DomainError, ParameterId, SketchId};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches};
use std::collections::BTreeSet;

/// Collect all `SketchId`s whose `Sketch2D` references any parameter in `changed`.
pub(super) fn affected_sketches(
    sketches: &DocumentSketches,
    changed: &[ParameterId],
) -> BTreeSet<SketchId> {
    let mut dirty = BTreeSet::new();
    if changed.is_empty() {
        return dirty;
    }
    let changed_raw: BTreeSet<u64> = changed.iter().map(|id| id.raw()).collect();
    for placed in sketches.sketches() {
        let reads = placed.geometry().parameter_dependencies();
        if reads.iter().any(|p| changed_raw.contains(p))
            && let Ok(sid) = SketchId::new(placed.id().0)
        {
            dirty.insert(sid);
        }
    }
    dirty
}

/// Synchronize active `ModelStateMembers` parameter table entries for changed parameters.
pub(super) fn sync_model_state_parameters(
    model_states: &mut ModelStateMembers,
    parameters: &ParameterSheet,
    changed: &[ParameterId],
) -> Result<(), DomainError> {
    let Some(active) = model_states.active().map(|m| m.id) else {
        return Ok(());
    };
    let table = model_states.parameter_table();
    let mut bases = table.bases().to_vec();
    let mut values = table.values().to_vec();
    let mut touched = false;
    for &param_id in changed {
        let Some(expr) = parameter_expression_text(parameters, param_id) else {
            continue;
        };
        upsert_param_cell(&mut bases, &mut values, active, param_id.raw(), &expr);
        touched = true;
    }
    if touched {
        model_states
            .set_parameter_table(ModelStateParameterTable::new(bases, values))
            .map_err(|e| validation("ModelStateMembers", &e))?;
    }
    Ok(())
}

fn parameter_expression_text(parameters: &ParameterSheet, id: ParameterId) -> Option<String> {
    parameters.get(id.raw()).map(|p| p.source.clone())
}

fn upsert_param_cell(
    bases: &mut Vec<ModelStateParameterBase>,
    values: &mut Vec<ModelStateParameterValue>,
    member: u64,
    parameter: u64,
    expression: &str,
) {
    if !bases.iter().any(|b| b.parameter == parameter) {
        bases.push(ModelStateParameterBase {
            parameter,
            expression: expression.into(),
        });
    }
    if let Some(cell) = values
        .iter_mut()
        .find(|v| v.member == member && v.parameter == parameter)
    {
        cell.expression = expression.into();
    } else {
        values.push(ModelStateParameterValue {
            member,
            parameter,
            expression: expression.into(),
        });
    }
}

/// Apply the newly activated model state's suppression and parameter overrides atomically.
pub(super) fn apply_active_model_state(
    model_states: &ModelStateMembers,
    parameters: &mut ParameterSheet,
    features: &mut PartFeatureGraph,
    sketches: &DocumentSketches,
) -> Result<(BTreeSet<SketchId>, Option<usize>), DomainError> {
    let Some(active) = model_states.active().map(|m| m.id) else {
        return Ok((BTreeSet::new(), None));
    };
    let changed_params = apply_member_parameters(model_states, parameters, active)?;
    let dirty_sketches = affected_sketches(sketches, &changed_params);
    let mut earliest = features.earliest_dependent_index(&changed_params, &dirty_sketches);
    let ids: Vec<_> = features
        .features()
        .iter()
        .map(|f| (f.id(), f.suppressed()))
        .collect();
    for (id, authored) in ids {
        let target = model_states.suppressed(id.raw(), authored);
        if target != authored {
            let idx = features.set_suppressed(id, target)?;
            earliest = Some(earliest.map_or(idx, |e| e.min(idx)));
        }
    }
    Ok((dirty_sketches, earliest))
}

fn apply_member_parameters(
    model_states: &ModelStateMembers,
    parameters: &mut ParameterSheet,
    member: u64,
) -> Result<Vec<ParameterId>, DomainError> {
    let mut changed = Vec::new();
    let table = model_states.parameter_table();
    for base in table.bases() {
        let expr = table
            .expression(member, base.parameter)
            .unwrap_or(&base.expression);
        if let Some(existing) = parameters.get(base.parameter)
            && existing.source != expr
        {
            parameters
                .set_expression(base.parameter, expr)
                .map_err(|e| validation("ParameterSheet", &e.to_string()))?;
            if let Ok(pid) = ParameterId::new(base.parameter) {
                changed.push(pid);
            }
        }
    }
    Ok(changed)
}

/// Compute earliest dirty index after mutating one sketch ID.
pub(super) fn earliest_for_sketch(
    features: &PartFeatureGraph,
    sketch: DocumentSketchId,
) -> Option<usize> {
    let Ok(sid) = SketchId::new(sketch.0) else {
        return None;
    };
    let mut set = BTreeSet::new();
    set.insert(sid);
    features.earliest_dependent_index(&[], &set)
}

fn validation(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
