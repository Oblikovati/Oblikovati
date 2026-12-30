// SPDX-License-Identifier: GPL-2.0-only
//! Model-state parameter table synchronization and member activation for `PartDocument`.

use super::validation_err;
use crate::model_state::{
    ModelStateEditScope, ModelStateMembers, ModelStateParameterBase, ModelStateParameterTable,
    ModelStateParameterValue, ModelStateTableColumn,
};
use oblikovati_foundation::{DomainError, ParameterId};
use oblikovati_parameters::ParameterSheet;

/// Project the active model-state member's parameter expressions into `parameters`.
pub(super) fn project_active_parameters(
    members: &ModelStateMembers,
    parameters: &mut ParameterSheet,
) -> Result<(), DomainError> {
    let active = active_member_id(members)?;
    let changes = collect_member_changes(members, active, parameters)?;
    if !changes.is_empty() {
        parameters
            .set_expressions(&changes)
            .map_err(|e| validation_err("model-state parameter projection", e))?;
    }
    Ok(())
}

/// Record a parameter expression edit into the active model-state member's parameter table.
pub(super) fn record_parameter_edit(
    members: &mut ModelStateMembers,
    param_id: u64,
    previous_expr: &str,
    new_expr: &str,
) -> Result<(), DomainError> {
    let active = active_member_id(members)?;
    let tracked = members
        .parameter_table()
        .bases()
        .iter()
        .any(|b| b.parameter == param_id);
    if members.list().len() <= 1 && !tracked {
        return Ok(());
    }
    let table = updated_table(members, active, param_id, previous_expr, new_expr, tracked);
    members
        .set_parameter_table(table)
        .map_err(|e| validation_err("model-state parameter table", e))
}

fn updated_table(
    members: &ModelStateMembers,
    active: u64,
    param_id: u64,
    previous_expr: &str,
    new_expr: &str,
    tracked: bool,
) -> ModelStateParameterTable {
    let selected = selected_member_ids(members, active);
    let mut bases = members.parameter_table().bases().to_vec();
    let mut values = members.parameter_table().values().to_vec();
    if !tracked {
        bases.push(ModelStateParameterBase {
            parameter: param_id,
            expression: previous_expr.to_owned(),
        });
    }
    apply_member_values(&mut values, &selected, param_id, new_expr);
    ModelStateParameterTable::new(bases, values)
}

/// Synchronize `changed` parameters (and prune deleted ones) against the active model-state table.
pub(super) fn sync_changed_parameters(
    members: &mut ModelStateMembers,
    parameters: &ParameterSheet,
    changed: &[ParameterId],
) -> Result<(), DomainError> {
    let active = active_member_id(members)?;
    let selected = selected_member_ids(members, active);
    let mut bases = members.parameter_table().bases().to_vec();
    let mut values = members.parameter_table().values().to_vec();
    let removed = prune_missing_bases(&mut bases, &mut values, parameters);
    for pid in changed {
        sync_one_parameter(&bases, &mut values, &selected, parameters, pid.raw());
    }
    members
        .set_parameter_table(ModelStateParameterTable::new(bases, values))
        .map_err(|e| validation_err("model-state parameter sync", e))?;
    prune_table_columns(members, &removed)
}

fn active_member_id(members: &ModelStateMembers) -> Result<u64, DomainError> {
    members
        .active()
        .map(|m| m.id)
        .ok_or_else(|| validation_err("model-state", "an active member"))
}

pub(super) fn selected_member_ids(members: &ModelStateMembers, active: u64) -> Vec<u64> {
    members
        .list()
        .iter()
        .filter(|m| members.edit_scope() == ModelStateEditScope::AllMembers || m.id == active)
        .map(|m| m.id)
        .collect()
}

fn collect_member_changes(
    members: &ModelStateMembers,
    active: u64,
    parameters: &ParameterSheet,
) -> Result<Vec<(u64, String)>, DomainError> {
    let mut changes = Vec::new();
    for base in members.parameter_table().bases() {
        let expr = members
            .parameter_table()
            .expression(active, base.parameter)
            .ok_or_else(|| validation_err("model-state parameter", "an inherited expression"))?;
        let current = parameters
            .get(base.parameter)
            .ok_or_else(|| validation_err("model-state parameter", "an existing parameter"))?;
        if current.source != expr {
            changes.push((base.parameter, expr.to_owned()));
        }
    }
    Ok(changes)
}

fn apply_member_values(
    values: &mut Vec<ModelStateParameterValue>,
    selected: &[u64],
    param_id: u64,
    expression: &str,
) {
    values.retain(|v| v.parameter != param_id || !selected.contains(&v.member));
    for &member in selected {
        values.push(ModelStateParameterValue {
            member,
            parameter: param_id,
            expression: expression.to_owned(),
        });
    }
}

fn prune_missing_bases(
    bases: &mut Vec<ModelStateParameterBase>,
    values: &mut Vec<ModelStateParameterValue>,
    parameters: &ParameterSheet,
) -> Vec<u64> {
    let mut removed = Vec::new();
    bases.retain(|base| {
        let keep = parameters.get(base.parameter).is_some();
        if !keep {
            removed.push(base.parameter);
        }
        keep
    });
    values.retain(|v| !removed.contains(&v.parameter));
    removed
}

fn sync_one_parameter(
    bases: &[ModelStateParameterBase],
    values: &mut Vec<ModelStateParameterValue>,
    selected: &[u64],
    parameters: &ParameterSheet,
    param_id: u64,
) {
    if !bases.iter().any(|b| b.parameter == param_id) {
        return;
    }
    if let Some(param) = parameters.get(param_id) {
        apply_member_values(values, selected, param_id, &param.source);
    }
}

fn prune_table_columns(
    members: &mut ModelStateMembers,
    removed: &[u64],
) -> Result<(), DomainError> {
    if removed.is_empty() {
        return Ok(());
    }
    let cols: Vec<_> = members
        .table_columns()
        .iter()
        .filter(|c| !matches!(c, ModelStateTableColumn::Parameter(id) if removed.contains(id)))
        .cloned()
        .collect();
    members
        .set_table_columns(cols)
        .map_err(|e| validation_err("model-state columns", e))
}
