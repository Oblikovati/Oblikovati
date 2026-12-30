// SPDX-License-Identifier: GPL-2.0-only
//! The model-state table keeps and shows each cell that a client writes (#4432).

use crate::{PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_api::{
    types::{
        MODEL_STATE_TABLE_PARAMETER_COLUMN, MODEL_STATE_TABLE_PROPERTY_COLUMN,
        ModelStatePropertyKey, Variant, VariantValue,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentId, SUMMARY_INFORMATION};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

struct Table {
    doc: PartDocument,
    eval: PartEvaluationService,
    width: u64,
}

impl Table {
    fn new() -> Self {
        let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Plate");
        let width = doc.add_user_parameter("Width", "20 mm").unwrap().raw();
        let eval = PartEvaluationService::new();
        Self { doc, eval, width }
    }

    fn try_call(&mut self, method: &str, request: &str) -> Result<String, String> {
        PartFeatureSlice::dispatch_wire(&mut self.doc, &mut self.eval, method, request)
            .map_err(|cause| cause.to_string())
    }

    fn call<T: DeserializeOwned>(&mut self, method: &str, request: &Value) -> T {
        let reply = self.try_call(method, &request.to_string());
        let reply = reply.unwrap_or_else(|cause| panic!("{method}: {cause}"));
        serde_json::from_str(&reply).unwrap()
    }

    fn view(&mut self) -> ModelStateTableView {
        self.call(METHOD_MODEL_STATES_GET_TABLE, &json!({}))
    }

    fn set(&mut self, request: &SetModelStateTableArgs) -> Result<ModelStateTableView, String> {
        let request = serde_json::to_string(request).unwrap();
        let reply = self.try_call(METHOD_MODEL_STATES_SET_TABLE, &request)?;
        let reply: ModelStateTableResult = serde_json::from_str(&reply).unwrap();
        Ok(reply.table)
    }

    fn verify(&mut self, request: &SetModelStateTableArgs) -> Vec<ModelStateTableDiagnostic> {
        let request = serde_json::to_string(request).unwrap();
        let reply = self.try_call(METHOD_MODEL_STATES_VERIFY_TABLE, &request);
        let reply: ModelStateTableVerification = serde_json::from_str(&reply.unwrap()).unwrap();
        let found = reply.diagnostics.unwrap_or_default();
        assert_eq!(reply.valid, found.is_empty());
        found
    }

    fn activate(&mut self, id: u64) {
        let _: ModelStateResult = self.call(METHOD_MODEL_STATES_ACTIVATE, &json!({ "id": id }));
    }

    /// The present rows and one new row "Long" with a width of its own.
    fn with_long_row(&mut self, width: &str) -> SetModelStateTableArgs {
        let mut rows = self.view().rows.unwrap();
        rows.push(draft_row("long", "Long", member(1)));
        SetModelStateTableArgs {
            rows: Some(rows),
            parameters: Some(vec![self.widths(draft("long"), Some(width))]),
            ..Default::default()
        }
    }

    fn widths(&self, row: ModelStateTableRowRef, width: Option<&str>) -> ModelStateTableParameter {
        ModelStateTableParameter {
            parameter_id: self.width,
            base: "20 mm".into(),
            cells: Some(vec![ModelStateTableParameterCell {
                row,
                expression: width.map(|text| Box::new(text.to_owned())),
            }]),
        }
    }

    fn title(&self) -> Option<String> {
        match self.doc.property_variant(&title_key())?.value {
            VariantValue::String(title) => Some(title),
            other => panic!("Title: expected a text, got {other:?}"),
        }
    }
}

fn member(member_id: u64) -> ModelStateTableRowRef {
    ModelStateTableRowRef {
        member_id,
        draft_key: String::new(),
    }
}

fn draft(key: &str) -> ModelStateTableRowRef {
    ModelStateTableRowRef {
        member_id: 0,
        draft_key: key.into(),
    }
}

fn draft_row(key: &str, name: &str, source: ModelStateTableRowRef) -> ModelStateTableRow {
    ModelStateTableRow {
        ref_: draft(key),
        name: name.into(),
        source: Some(Box::new(source)),
    }
}

fn title_key() -> ModelStatePropertyKey {
    ModelStatePropertyKey {
        set: SUMMARY_INFORMATION.into(),
        name: "Title".into(),
    }
}

fn titles(row: ModelStateTableRowRef, title: Option<&str>) -> ModelStateTableProperty {
    let value = title.map(|title| Variant {
        value: VariantValue::String(title.into()),
        unit: String::new(),
    });
    ModelStateTableProperty {
        property: title_key(),
        base: None,
        cells: Some(vec![ModelStateTablePropertyCell {
            row,
            value: value.map(Box::new),
        }]),
    }
}

fn row_named(view: &ModelStateTableView, name: &str) -> u64 {
    let mut rows = view.rows.as_ref().unwrap().iter();
    rows.find(|row| row.name == name).unwrap().ref_.member_id
}

fn cell_count(view: &ModelStateTableView) -> usize {
    let columns = view.parameters.as_ref().unwrap();
    columns[0].cells.as_ref().map_or(0, Vec::len)
}

#[test]
fn an_empty_cell_removes_the_value_of_the_member() {
    let mut table = Table::new();
    let request = table.with_long_row("30 mm");
    let view = table.set(&request).unwrap();
    assert_eq!(cell_count(&view), 1);

    let long = row_named(&view, "Long");
    let view = table
        .set(&SetModelStateTableArgs {
            parameters: Some(vec![table.widths(member(long), None)]),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(cell_count(&view), 0);
}

#[test]
fn a_new_row_can_copy_a_row_that_is_new_in_the_same_request() {
    let mut table = Table::new();
    let first = table.with_long_row("30 mm");
    let long = table.set(&first).unwrap();
    let mut rows = long.rows.clone().unwrap();
    let source = member(row_named(&long, "Long"));
    rows.push(draft_row("a", "Copy", source));
    rows.push(draft_row("b", "Copy of Copy", draft("a")));
    let view = table
        .set(&SetModelStateTableArgs {
            rows: Some(rows),
            ..Default::default()
        })
        .unwrap();
    let last = row_named(&view, "Copy of Copy");
    let values = view.evaluations.unwrap();
    let value = values.iter().find(|cell| cell.row.member_id == last);
    assert!(value.unwrap().value.starts_with("30"), "{value:?}");
}

#[test]
fn a_draft_key_that_no_row_has_is_an_error() {
    let mut table = Table::new();
    let mut request = table.with_long_row("30 mm");
    request.rows.as_mut().unwrap()[1].source = Some(Box::new(draft("nobody")));
    let before = table.view();
    assert!(table.verify(&request)[0].message.contains("nobody"));
    let cause = table.set(&request).unwrap_err();
    assert!(cause.contains("nobody"), "{cause}");
    assert_eq!(before.active_member_id, 1);
}

#[test]
fn a_property_column_changes_the_document_with_the_active_member() {
    let mut table = Table::new();
    let mut request = table.with_long_row("30 mm");
    request.columns = Some(vec![ModelStateTableColumnRef {
        kind: MODEL_STATE_TABLE_PROPERTY_COLUMN,
        property: Some(Box::new(title_key())),
        ..Default::default()
    }]);
    request.properties = Some(vec![titles(draft("long"), Some("Long plate"))]);
    let view = table.set(&request).unwrap();
    assert_eq!(view.columns.as_ref().unwrap().len(), 1);
    let cells = view.properties.as_ref().unwrap()[0].cells.as_ref().unwrap();
    assert_eq!(cells.len(), 1);
    let offered = view.available_properties.as_ref().unwrap();
    assert!(offered.iter().any(|choice| choice.property == title_key()));

    let before = table.title();
    table.activate(row_named(&view, "Long"));
    assert_eq!(table.title().as_deref(), Some("Long plate"));
    table.activate(1);
    assert_eq!(table.title(), before);
}

#[test]
fn an_empty_property_cell_gives_the_base_value_back() {
    let mut table = Table::new();
    let mut request = table.with_long_row("30 mm");
    request.properties = Some(vec![titles(draft("long"), Some("Long plate"))]);
    let view = table.set(&request).unwrap();
    let long = row_named(&view, "Long");
    let base = table.title();
    table.activate(long);
    table
        .set(&SetModelStateTableArgs {
            properties: Some(vec![titles(member(long), None)]),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(table.title(), base);
}

#[test]
fn a_wrong_expression_names_its_row_and_its_parameter() {
    let mut table = Table::new();
    let request = table.with_long_row("no_such_name * 2");
    let found = table.verify(&request);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].parameter_id, table.width);
    assert_eq!(found[0].expression, "no_such_name * 2");
    assert_eq!(found[0].row.as_deref(), Some(&draft("long")));
    assert!(table.set(&request).is_err());
}

#[test]
fn a_visible_parameter_column_has_a_value_in_each_row() {
    let mut table = Table::new();
    let mut request = table.with_long_row("30 mm");
    request.parameters = None;
    request.columns = Some(vec![ModelStateTableColumnRef {
        kind: MODEL_STATE_TABLE_PARAMETER_COLUMN,
        parameter_id: table.width,
        ..Default::default()
    }]);
    let view = table.set(&request).unwrap();
    let values = view.evaluations.unwrap();
    assert_eq!(values.len(), 2);
    let all_20 = values.iter().all(|cell| cell.value.starts_with("20"));
    assert!(all_20 && values.iter().all(|cell| cell.failure.is_empty()));
}

#[test]
fn a_column_for_an_unknown_parameter_is_an_error() {
    let mut table = Table::new();
    let mut request = table.with_long_row("30 mm");
    request.parameters.as_mut().unwrap()[0].parameter_id = 9_999;
    let found = table.verify(&request);
    assert_eq!(found[0].parameter_id, 9_999);
    assert!(table.set(&request).unwrap_err().contains("9999"));
}

#[test]
fn the_reply_names_the_member_of_each_new_row() {
    let mut table = Table::new();
    let request = table.with_long_row("30 mm");
    let result: ModelStateTableResult = table.call(METHOD_MODEL_STATES_SET_TABLE, &json!(request));
    let created = result.created_rows.unwrap();
    assert_eq!(created.len(), 1);
    assert_eq!(created[0].draft_key, "long");
    let rows = result.table.rows.unwrap();
    let long = rows.iter().find(|row| row.name == "Long").unwrap();
    assert_eq!(created[0].member_id, long.ref_.member_id);

    let again = SetModelStateTableArgs {
        rows: Some(rows),
        ..Default::default()
    };
    let again: ModelStateTableResult = table.call(METHOD_MODEL_STATES_SET_TABLE, &json!(again));
    assert_eq!(again.created_rows, Some(vec![]));
}

/// The window marks the cell that has this row, this parameter, and this text.
#[test]
fn each_wrong_expression_gives_the_cell_that_has_it() {
    for text in ["20 mm +", "nosuch * 2", "Width * 2", "5 deg", "0 / 0"] {
        let mut table = Table::new();
        let request = table.with_long_row(text);
        assert_eq!(
            cells(&table.verify(&request)),
            [(draft("long"), table.width, text.into())]
        );
        let mut active = table.with_long_row("30 mm");
        active.parameters = Some(vec![table.widths(member(1), Some(text))]);
        assert_eq!(
            cells(&table.verify(&active)),
            [(member(1), table.width, text.into())]
        );
    }
}

fn cells(found: &[ModelStateTableDiagnostic]) -> Vec<(ModelStateTableRowRef, u64, String)> {
    let cell = |it: &ModelStateTableDiagnostic| {
        let row = it.row.as_deref().cloned().unwrap_or_default();
        (row, it.parameter_id, it.expression.clone())
    };
    found.iter().map(cell).collect()
}
