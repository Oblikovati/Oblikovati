// SPDX-License-Identifier: GPL-2.0-only
//! The Parameters editor shows and changes the parameters of the live document (#4308).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_gui::{
    GuiParameterAction, GuiParameterCreation, GuiParameterGroupAction, GuiParameterInitialValue,
    GuiParameterRow, GuiParameterRowOperation, GuiParameterTextEdit, GuiParameterTextField,
    GuiParameterTextTarget, GuiParameterToggleField, GuiShellAction,
};

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

pub(super) fn runtime_with_part() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    rt
}

pub(super) fn document(rt: &Runtime) -> u64 {
    rt.workspace().active_document_id().unwrap().raw()
}

pub(super) fn add(
    rt: &mut Runtime,
    name: &str,
    value: GuiParameterInitialValue,
) -> GuiParameterRow {
    let creation = GuiParameterCreation {
        document: document(rt),
        request: 1,
        name: name.into(),
        value,
    };
    rt.handle_parameter_action(&GuiParameterAction::Add(creation));
    row(rt, name)
}

pub(super) fn add_width(rt: &mut Runtime) -> GuiParameterRow {
    add(
        rt,
        "width",
        GuiParameterInitialValue::Numeric("20 mm".into()),
    )
}

pub(super) fn rows(rt: &Runtime) -> Vec<GuiParameterRow> {
    rt.parameter_snapshot().unwrap().unwrap().rows
}

pub(super) fn row(rt: &Runtime, name: &str) -> GuiParameterRow {
    let named = |row: &GuiParameterRow| row.detail.parameter_info.name == name;
    let found = rows(rt).into_iter().find(named);
    found.unwrap_or_else(|| panic!("no parameter {name:?}: {}", rt.status_message()))
}

pub(super) fn edit_text(
    rt: &mut Runtime,
    parameter: u64,
    field: GuiParameterTextField,
    value: &str,
) {
    let target = GuiParameterTextTarget {
        document: document(rt),
        parameter,
        field,
    };
    let edit = GuiParameterTextEdit {
        target,
        request: 1,
        value: value.into(),
    };
    rt.handle_parameter_action(&GuiParameterAction::Text(edit));
}

pub(super) fn operate(rt: &mut Runtime, parameter: u64, operation: GuiParameterRowOperation) {
    let document = document(rt);
    rt.handle_parameter_action(&GuiParameterAction::Row {
        document,
        parameter,
        operation,
    });
}

#[test]
fn the_open_editor_gets_new_rows_after_a_change() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    rt.shell_mut().set_parameters_open(true);
    for _ in 0..2 {
        rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    }
    let first = rt.frame.parameter_rows_key;
    assert!(first.is_some(), "{}", rt.status_message());
    add(&mut rt, "on", GuiParameterInitialValue::Boolean(true));
    rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_ne!(rt.frame.parameter_rows_key, first);
}

#[test]
fn name_equation_and_comment_edits_are_single_undo_steps() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    edit_text(&mut rt, id, GuiParameterTextField::Equation, "2 * 15 mm");
    edit_text(&mut rt, id, GuiParameterTextField::Name, "span");
    edit_text(&mut rt, id, GuiParameterTextField::Comment, "outer");
    let span = row(&rt, "span");
    assert_eq!(
        (span.model_value_text.as_str(), span.is_length),
        ("30.000000 mm", true)
    );
    assert_eq!(span.detail.comment, "outer");
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(row(&rt, "span").detail.comment, "");
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(row(&rt, "width").model_value_text, "30.000000 mm");
}

#[test]
fn a_wrong_equation_and_an_unknown_name_are_refused() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    edit_text(&mut rt, id, GuiParameterTextField::Equation, "2 * (");
    let status = rt.status_message();
    assert!(status.contains("expected a number"), "{status}");
    let healthy = row(&rt, "width").detail.parameter_info;
    assert_eq!(healthy.expression, "20 mm");
    edit_text(
        &mut rt,
        id,
        GuiParameterTextField::Equation,
        "missing + 1 mm",
    );
    let status = rt.status_message();
    assert!(status.contains("width = missing + 1 mm"), "{status}");
    assert_eq!(row(&rt, "width").detail.parameter_info, healthy);
}

#[test]
fn rows_can_be_copied_marked_and_deleted() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    let toggle = GuiParameterAction::Toggle {
        document: document(&rt),
        parameter: id,
        field: GuiParameterToggleField::Key,
        value: true,
    };
    rt.handle_parameter_action(&toggle);
    operate(&mut rt, id, GuiParameterRowOperation::CopyToUser);
    assert!(row(&rt, "width_copy").detail.is_key);
    operate(&mut rt, id, GuiParameterRowOperation::Delete);
    let names: Vec<_> = rows(&rt)
        .into_iter()
        .map(|row| row.detail.parameter_info.name)
        .collect();
    assert_eq!(names, ["width_copy"]);
}

#[test]
fn a_group_has_its_members_until_they_leave() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    let document = document(&rt);
    let create = GuiParameterGroupAction::Create {
        document,
        internal_name: "frame".into(),
        display_name: "Frame".into(),
        client_id: String::new(),
    };
    rt.handle_parameter_action(&GuiParameterAction::GroupManagement(create));
    let member = json!({"internalName": "frame", "parameter": "width"});
    call_wire(&mut rt, METHOD_PARAMETERS_GROUPS_ADD_MEMBER, member);
    let groups = rt.parameter_snapshot().unwrap().unwrap().groups;
    assert_eq!(
        (groups[0].display_name.as_str(), &groups[0].members),
        ("Frame", &vec![id])
    );
    operate(&mut rt, id, GuiParameterRowOperation::RemoveFromGroups);
    assert!(!row(&rt, "width").has_groups);
}

#[test]
fn a_feature_is_listed_as_a_consumer_of_its_parameter() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    let sketch = call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let circle = json!({
        "sketchIndex": sketch["sketchIndex"], "kind": "circle",
        "points": [[0.0, 0.0]], "radius": "10 mm"
    });
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    let extrude = json!({
        "kind": "extrude", "args": {"sketchIndex": sketch["sketchIndex"], "distance": "width"}
    });
    call_wire(&mut rt, METHOD_FEATURES_ADD, extrude);
    let readers = row(&rt, "width").feature_consumers;
    assert_eq!(readers.len(), 1, "{readers:?}");
}

#[test]
fn an_export_writes_only_key_parameters_with_escaped_text() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    let text = GuiParameterInitialValue::Text("a<b & \"c\"".into());
    let label = add(&mut rt, "label", text).parameter;
    let folder = std::env::temp_dir().join(format!("obk-parameters-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let target = folder.join("parameters.xml");
    let document = document(&rt);
    rt.handle_parameter_action(&GuiParameterAction::Toggle {
        document,
        parameter: label,
        field: GuiParameterToggleField::Key,
        value: true,
    });
    rt.handle_parameter_action(&GuiParameterAction::ExportXml {
        document,
        filename: target.to_string_lossy().into_owned(),
        key_only: true,
    });
    let xml = std::fs::read_to_string(&target).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(xml.contains("a&lt;b &amp; "), "{xml}");
    assert!(!xml.contains("width"), "{xml}");
}

#[test]
fn an_exported_file_gets_the_name_of_the_document() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let path = SaveDocumentAsArgs {
        document: document(&rt),
        new_full_document_name: "/work/bracket.opd".into(),
    };
    rt.handle_shell_action(&GuiShellAction::SaveDocumentAs(path));
    let snapshot = rt.parameter_snapshot().unwrap().unwrap();
    assert_eq!(snapshot.document_name, "bracket");
}

#[test]
fn the_picker_links_a_parameter_of_another_document_and_the_table_deletes_it() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let width = add_width(&mut rt).parameter;
    let source_document = document(&rt);
    rt.handle_shell_action(&GuiShellAction::NewPart);
    let document = document(&rt);
    let offered = rt.parameter_snapshot().unwrap().unwrap().link_sources;
    assert_eq!(offered[0].document, source_document);
    assert_eq!(offered[0].parameters[0].name, "width");
    let link = |parameter| {
        GuiParameterAction::Link(oblikovati_gui::GuiParameterLinkEdit {
            document,
            source_document,
            request: 1,
            linked: vec![parameter],
        })
    };
    rt.handle_parameter_action(&link(9999));
    assert!(
        rt.status_message().contains("9999"),
        "{}",
        rt.status_message()
    );
    rt.handle_parameter_action(&link(width));
    assert_eq!(row(&rt, "width").detail.parameter_info.kind, "derived");
    let table = rt.parameter_snapshot().unwrap().unwrap().linked_tables[0].id;
    rt.handle_parameter_action(&GuiParameterAction::DeleteLinkedTable { document, table });
    let left = rt.parameter_snapshot().unwrap().unwrap();
    assert!(left.linked_tables.is_empty() && left.rows.is_empty());
}

#[test]
fn a_value_list_a_tolerance_and_a_group_change_the_row() {
    use oblikovati_api::types::{MODEL_VALUE_UPPER, TOLERANCE_SYMMETRIC, Tolerance};
    use oblikovati_gui::{
        GuiParameterChoiceEdit, GuiParameterGroupEdit, GuiParameterToleranceEdit,
    };
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    let target = |field| GuiParameterTextTarget {
        document: document(&rt),
        parameter: id,
        field,
    };
    let equation = target(GuiParameterTextField::Equation);
    let name = target(GuiParameterTextField::Name);
    let choices = ExpressionListInfo {
        expressions: Some(vec!["20 mm".into(), "30 mm".into()]),
        ..Default::default()
    };
    rt.handle_parameter_action(&GuiParameterAction::Choices(GuiParameterChoiceEdit {
        target: equation,
        request: 1,
        choices,
    }));
    let info = row(&rt, "width").detail;
    assert!(
        serde_json::to_string(&info).unwrap().contains("30 mm"),
        "{}",
        rt.status_message()
    );
    rt.handle_parameter_action(&GuiParameterAction::Tolerance(GuiParameterToleranceEdit {
        target: equation,
        request: 1,
        tolerance: Tolerance {
            type_: TOLERANCE_SYMMETRIC,
            upper: 0.01,
            lower: -0.01,
            ..Default::default()
        },
        selection: MODEL_VALUE_UPPER,
        precision: Some(3),
    }));
    let shown = row(&rt, "width");
    assert!(shown.detail.tolerance.is_some(), "{}", rt.status_message());
    assert!((shown.detail.model_value - 2.01).abs() < 1e-12);
    rt.handle_parameter_action(&GuiParameterAction::Group(GuiParameterGroupEdit {
        target: name,
        request: 1,
        key: oblikovati_api::types::ParameterGroupKey("frame".into()),
    }));
    assert!(row(&rt, "width").has_groups, "{}", rt.status_message());
    let document = document(&rt);
    for edit in [
        GuiParameterGroupAction::Rename {
            document,
            internal_name: "frame".into(),
            display_name: "Outer".into(),
        },
        GuiParameterGroupAction::RemoveMember {
            document,
            internal_name: "frame".into(),
            parameter: id,
        },
        GuiParameterGroupAction::Delete {
            document,
            internal_name: "frame".into(),
            delete_parameters: false,
        },
    ] {
        rt.handle_parameter_action(&GuiParameterAction::GroupManagement(edit));
    }
    let left = rt.parameter_snapshot().unwrap().unwrap();
    assert!(
        left.groups.is_empty() && left.rows.len() == 1,
        "{}",
        rt.status_message()
    );
}
