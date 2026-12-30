// SPDX-License-Identifier: GPL-2.0-only
//! The values of the model-state table, and the cells that the part cannot use.

use super::table::{DraftRows, apply_table_edit};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::wire_helpers::wire_err,
    model_state::{ModelStateMember, ModelStateParameterTable},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::{ParameterSheet, ParameterValue};
use std::collections::BTreeMap;

/// One parameter in one member: the text of its value, or the reason why it has none.
pub(super) struct MemberValue {
    pub(super) parameter: u64,
    expression: String,
    pub(super) value: Result<String, String>,
}

/// Calculate each parameter of the table as it is when `member` is active.
pub(super) fn member_values(
    sheet: &ParameterSheet,
    table: &ModelStateParameterTable,
    member: u64,
) -> Vec<MemberValue> {
    // A table without parameters is usual, and a copy of the sheet for each member is not free.
    if table.bases().is_empty() {
        return Vec::new();
    }
    let (own, mut sheet) = (sheet, sheet.clone());
    let failures = use_expressions(&mut sheet, table, member);
    let parameters = table.bases().iter().map(|base| base.parameter);
    let cells = parameters.map(|parameter| MemberValue {
        parameter,
        expression: expression_of(table, member, parameter),
        value: value_or_cause(&sheet, &failures, parameter)
            .and_then(|text| require_same_dimension([own, &sheet], parameter).map(|()| text)),
    });
    cells.collect()
}

fn value_or_cause(
    sheet: &ParameterSheet,
    failures: &BTreeMap<u64, String>,
    parameter: u64,
) -> Result<String, String> {
    let own = failures.get(&parameter).cloned();
    let cause = own.or_else(|| failed_driver(sheet, parameter, failures));
    cause.map_or_else(|| value_text(sheet, parameter), Err)
}

/// A member can change the size of a parameter, but not its kind: `5 deg` is no distance (#4432).
fn require_same_dimension(
    [own, member]: [&ParameterSheet; 2],
    parameter: u64,
) -> Result<(), String> {
    let dimension = |sheet: &ParameterSheet| {
        let value = sheet.get(parameter)?.current_value()?;
        Some(value.dimension)
    };
    match (dimension(own), dimension(member)) {
        (Some(expected), Some(got)) if expected != got => {
            Err(format!("a value of {got:?}: expected {expected:?}"))
        }
        _ => Ok(()),
    }
}

fn expression_of(table: &ModelStateParameterTable, member: u64, parameter: u64) -> String {
    let own = table.expression(member, parameter);
    own.unwrap_or_default().to_owned()
}

/// Put the expressions of a member into the sheet together, because one can read another. The
/// answer has the cause for each expression that the sheet refuses.
fn use_expressions(
    sheet: &mut ParameterSheet,
    table: &ModelStateParameterTable,
    member: u64,
) -> BTreeMap<u64, String> {
    let bases = table.bases().iter();
    let mut edits: Vec<_> = bases
        .map(|base| (base.parameter, expression_of(table, member, base.parameter)))
        .filter(|(id, wanted)| sheet.get(*id).is_none_or(|own| own.source != *wanted))
        .collect();
    let mut failures = BTreeMap::new();
    while let Err(refusal) = sheet.set_expressions_detailed(&edits) {
        edits.retain(|(id, _)| *id != refusal.parameter);
        let repeated = failures.insert(refusal.parameter, refusal.cause.to_string());
        if repeated.is_some() {
            break;
        }
    }
    failures
}

/// A refused expression leaves the old value in the sheet, thus its readers have no true value.
fn failed_driver(
    sheet: &ParameterSheet,
    parameter: u64,
    failures: &BTreeMap<u64, String>,
) -> Option<String> {
    let mut open = sheet.drivers(parameter).unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(driver) = open.pop() {
        if failures.contains_key(&driver) {
            let name = sheet.get(driver).map_or("", |own| own.name.as_str());
            return Some(format!("parameter {name:?}: expected a usable value"));
        }
        if seen.insert(driver) {
            open.extend(sheet.drivers(driver).unwrap_or_default());
        }
    }
    None
}

fn value_text(sheet: &ParameterSheet, parameter: u64) -> Result<String, String> {
    let own = sheet.get(parameter).and_then(|own| own.current());
    match own {
        Some(ParameterValue::Numeric(quantity)) => {
            let shown = sheet.units().format_precise(*quantity);
            shown.map_err(|cause| cause.to_string())
        }
        Some(ParameterValue::Text(text)) => Ok(text.clone()),
        Some(ParameterValue::Boolean(on)) => Ok(on.to_string()),
        None => Err(format!("parameter {parameter}: expected a usable value")),
    }
}

/// Refuse a table that has a cell without a value, before the part takes it.
pub(super) fn require_usable_values(doc: &PartDocument) -> Result<(), DomainError> {
    let members = doc.model_states();
    for member in members.list() {
        let values = member_values(doc.parameters(), members.parameter_table(), member.id);
        for cell in values {
            if let Err(cause) = cell.value {
                let detail = format!(
                    "row {:?} expression {:?}: {cause}",
                    member.name, cell.expression
                );
                return Err(wire_err("modelStates.setTable", detail));
            }
        }
    }
    Ok(())
}

/// Try the request on a copy of the part, and tell what is wrong with it.
pub(super) fn verify_table(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    req: &SetModelStateTableArgs,
) -> ModelStateTableVerification {
    let found = table_diagnostics(doc, eval, req);
    ModelStateTableVerification {
        valid: found.is_empty(),
        diagnostics: (!found.is_empty()).then_some(found),
    }
}

fn table_diagnostics(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    req: &SetModelStateTableArgs,
) -> Vec<ModelStateTableDiagnostic> {
    if req.rows.as_deref().unwrap_or_default().is_empty() {
        let cause = "model-state rows: expected at least Primary";
        return vec![diagnostic(None, cause)];
    }
    let unusable = unusable_cells(doc, req);
    if !unusable.is_empty() {
        return unusable;
    }
    let mut candidate = doc.clone();
    match apply_table_edit(&mut candidate, req) {
        Err(cause) => vec![diagnostic(None, cause.to_string())],
        Ok(drafts) => candidate_diagnostics(&candidate, eval, &drafts),
    }
}

fn diagnostic(
    row: Option<ModelStateTableRowRef>,
    message: impl Into<String>,
) -> ModelStateTableDiagnostic {
    ModelStateTableDiagnostic {
        row: row.map(Box::new),
        parameter_id: 0,
        expression: String::new(),
        message: message.into(),
    }
}

/// The parameters that the part does not have, and the cells with an empty expression. The table
/// refuses them as a whole, thus only this search can name the cell.
fn unusable_cells(
    doc: &PartDocument,
    req: &SetModelStateTableArgs,
) -> Vec<ModelStateTableDiagnostic> {
    let mut found = Vec::new();
    for column in req.parameters.as_deref().unwrap_or_default() {
        let parameter_id = column.parameter_id;
        if doc.parameters().get(parameter_id).is_none() {
            let message = format!("parameter {parameter_id}: expected a parameter of the part");
            found.push(ModelStateTableDiagnostic {
                parameter_id,
                ..diagnostic(None, message)
            });
        }
        let cells = column.cells.as_deref().unwrap_or_default().iter();
        found.extend(cells.filter_map(|cell| empty_cell(parameter_id, cell)));
    }
    found
}

fn empty_cell(
    parameter_id: u64,
    cell: &ModelStateTableParameterCell,
) -> Option<ModelStateTableDiagnostic> {
    let expression = cell.expression.as_deref()?;
    expression.trim().is_empty().then(|| {
        let message = format!("expression {expression:?}: expected a value or a formula");
        ModelStateTableDiagnostic {
            parameter_id,
            expression: expression.clone(),
            ..diagnostic(Some(cell.row.clone()), message)
        }
    })
}

fn candidate_diagnostics(
    candidate: &PartDocument,
    eval: &mut PartEvaluationService,
    drafts: &DraftRows,
) -> Vec<ModelStateTableDiagnostic> {
    let mut found = Vec::new();
    for member in candidate.model_states().list() {
        let row = drafts.row_ref(member.id);
        let cells = cell_diagnostics(candidate, member, &row);
        if cells.is_empty() {
            // A member with a wrong cell cannot be active, thus only a good one has a model.
            found.extend(model_diagnostic(candidate, eval, (member.id, row)));
        }
        found.extend(cells);
    }
    found
}

fn cell_diagnostics(
    candidate: &PartDocument,
    member: &ModelStateMember,
    row: &ModelStateTableRowRef,
) -> Vec<ModelStateTableDiagnostic> {
    let table = candidate.model_states().parameter_table();
    let values = member_values(candidate.parameters(), table, member.id);
    let cells = values.into_iter().filter_map(|cell| {
        Some(ModelStateTableDiagnostic {
            parameter_id: cell.parameter,
            message: cell.value.err()?,
            expression: cell.expression,
            row: Some(Box::new(row.clone())),
        })
    });
    cells.collect()
}

fn model_diagnostic(
    candidate: &PartDocument,
    eval: &mut PartEvaluationService,
    (member, row): (u64, ModelStateTableRowRef),
) -> Option<ModelStateTableDiagnostic> {
    let mut probe = candidate.clone();
    let result = probe
        .set_active_model_state(member)
        .and_then(|()| eval.evaluate(&mut probe).map(|_| ()));
    result
        .err()
        .map(|cause| diagnostic(Some(row), cause.to_string()))
}
