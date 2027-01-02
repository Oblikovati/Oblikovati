// SPDX-License-Identifier: GPL-2.0-only
//! The table of the model states and the materials of the document: undo, save and reopen (#4429).

use crate::{
    host_caller::{call, kept_path},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{
    types::MODEL_STATE_TABLE_PARAMETER_COLUMN,
    wire::{
        METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS,
        METHOD_MATERIALS_CREATE, METHOD_MATERIALS_LIST, METHOD_MODEL_ASSIGN_MATERIAL,
        METHOD_MODEL_STATES_CREATE, METHOD_PARAMETERS_ADD, ModelStateTableColumnRef,
        ModelStateTableParameter, ModelStateTableParameterCell, ModelStateTableView,
        SetModelStateTableArgs,
    },
};
use serde_json::json;

fn save_and_reopen(part: &mut TestPart) {
    let id = part.document().raw();
    let path = kept_path("/work/table.opd");
    let host = part.host();
    let save = json!({"document": id, "newFullDocumentName": path});
    call(&host, METHOD_DOCUMENTS_SAVE_AS, save);
    let close = json!({"id": id, "force": true});
    call(&host, METHOD_DOCUMENTS_CLOSE, close);
    let open = json!({"fullDocumentName": path, "visible": true});
    call(&host, METHOD_DOCUMENTS_OPEN, open);
}

/// A part with the parameter Width and the states Primary and Wide.
fn part_with_two_states() -> TestPart {
    let mut part = part_mm();
    let host = part.host();
    let width = json!({"name": "Width", "expression": "20 mm"});
    call(&host, METHOD_PARAMETERS_ADD, width);
    call(&host, METHOD_MODEL_STATES_CREATE, json!({"name": "Wide"}));
    part
}

fn table(part: &mut TestPart) -> ModelStateTableView {
    part.workspace.model_state_table().expect("an open part")
}

/// The table with a column for Width, and 30 mm in its last row.
fn with_width_column(table: &ModelStateTableView) -> SetModelStateTableArgs {
    let width = table.available_parameters.as_deref().unwrap_or_default();
    let width = width.iter().find(|choice| choice.name == "Width");
    let width = width.expect("the table offers Width").id;
    let row = table.rows.as_deref().unwrap_or_default().last();
    let cell = ModelStateTableParameterCell {
        row: row.expect("two states").ref_.clone(),
        expression: Some(Box::new("30 mm".into())),
    };
    SetModelStateTableArgs {
        expected_generation: table.generation,
        rows: table.rows.clone(),
        columns: Some(vec![ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_PARAMETER_COLUMN,
            parameter_id: width,
            ..Default::default()
        }]),
        parameters: Some(vec![ModelStateTableParameter {
            parameter_id: width,
            base: "20 mm".into(),
            cells: Some(vec![cell]),
        }]),
        ..Default::default()
    }
}

/// The number of columns and the text of each parameter cell.
fn shown(part: &mut TestPart) -> (usize, Vec<String>) {
    let table = table(part);
    let parameters = table.parameters.unwrap_or_default().into_iter();
    let cells = parameters.flat_map(|parameter| parameter.cells.unwrap_or_default());
    let texts = cells.filter_map(|cell| cell.expression.map(|text| *text));
    (table.columns.unwrap_or_default().len(), texts.collect())
}

#[test]
fn a_table_edit_is_one_undo_step_and_stays_after_a_reopen() {
    let mut part = part_with_two_states();
    let edit = with_width_column(&table(&mut part));
    part.workspace.set_model_state_table(&edit).unwrap();
    assert_eq!(shown(&mut part), (1, vec!["30 mm".to_owned()]));

    let document = part.document();
    part.workspace.undo(document).unwrap();
    assert_eq!(shown(&mut part), (0, vec![]));
    part.workspace.redo(document).unwrap();

    save_and_reopen(&mut part);
    assert_eq!(shown(&mut part), (1, vec!["30 mm".to_owned()]));
}

#[test]
fn a_refused_table_edit_changes_nothing() {
    let mut part = part_with_two_states();
    let edit = with_width_column(&table(&mut part));
    let mut unknown = edit.clone();
    unknown.columns.as_mut().unwrap()[0].parameter_id = 9_999;
    assert!(part.workspace.set_model_state_table(&unknown).is_err());
    assert_eq!(shown(&mut part), (0, vec![]));

    part.workspace.set_model_state_table(&edit).unwrap();
    let old = part.workspace.set_model_state_table(&edit).unwrap_err();
    assert!(old.to_string().contains("generation"), "{old}");
}

#[test]
fn a_read_of_the_table_is_no_change() {
    let mut part = part_with_two_states();
    let before = part.workspace.active_document().unwrap().generation();
    table(&mut part);
    let after = part.workspace.active_document().unwrap().generation();
    assert_eq!(after, before);
}

/// An assignment puts a copy of the project material in the document; the text is its identity.
fn part_with_material() -> (TestPart, String) {
    let mut part = part_mm();
    let host = part.host();
    let known = call(&host, METHOD_MATERIALS_LIST, json!({}));
    let base = &known["materials"][0]["id"];
    let copy = json!({"baseId": base, "name": "Hull steel"});
    call(&host, METHOD_MATERIALS_CREATE, copy);
    let known = call(&host, METHOD_MATERIALS_LIST, json!({}));
    let known = known["materials"].as_array().unwrap();
    let hull = known
        .iter()
        .find(|material| material["displayName"] == "Hull steel");
    let hull = hull.expect("the new material")["id"].as_str().unwrap();
    call(
        &host,
        METHOD_MODEL_ASSIGN_MATERIAL,
        json!({"materialId": hull}),
    );
    (part, hull.to_owned())
}

fn density_and_maker(part: &TestPart, id: &str) -> (f64, String) {
    let (info, more) = part.workspace.owned_material(id).expect("owned");
    (info.density, more.manufacturer)
}

#[test]
fn a_material_edit_is_one_undo_step_and_stays_after_a_reopen() {
    let (mut part, hull) = part_with_material();
    let first = density_and_maker(&part, &hull);
    let next = (first.0 + 0.5, "Foundry".to_owned());
    let edited = part.workspace.edit_owned_material(&hull, |steel, more| {
        steel.id = "other".into();
        steel.density = next.0;
        more.manufacturer = next.1.clone();
    });
    edited.unwrap();
    assert_eq!(density_and_maker(&part, &hull), next);
    assert!(part.workspace.owned_material("other").is_none());

    let document = part.document();
    part.workspace.undo(document).unwrap();
    assert_eq!(density_and_maker(&part, &hull), first);
    part.workspace.redo(document).unwrap();

    save_and_reopen(&mut part);
    assert_eq!(density_and_maker(&part, &hull), next);
}

#[test]
fn a_refused_material_edit_changes_nothing() {
    let (mut part, hull) = part_with_material();
    let first = density_and_maker(&part, &hull);
    let wrong = part.workspace.edit_owned_material(&hull, |steel, more| {
        steel.density = -1.0;
        more.manufacturer = "Foundry".into();
    });
    assert!(wrong.unwrap_err().contains("density"));
    assert_eq!(density_and_maker(&part, &hull), first);

    let unknown = part.workspace.edit_owned_material("no-brass", |_, _| ());
    assert!(unknown.unwrap_err().contains("\"no-brass\""));
}
