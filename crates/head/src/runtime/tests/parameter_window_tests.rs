// SPDX-License-Identifier: GPL-2.0-only
//! The tool bar of the Parameters window: filter, purge, XML files, sizes, and formats (#4429).

use super::parameter_editor_tests::{
    Runtime, add, add_width, document, edit_text, operate, row, rows, runtime_with_part,
};
use super::part_panel_picks_tests::frame;
use super::ribbon_area_tests::{bounds, click_on};
use super::sketch_tool_input_tests::press;
use super::*;
use oblikovati_api::types::{MODEL_VALUE_UPPER, TOLERANCE_SYMMETRIC, Tolerance};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_SAVE_AS, OpenDocumentArgs};
use oblikovati_foundation::Dimension;
use oblikovati_gui::{
    GuiModelUpdate, GuiParameterAction, GuiParameterInitialValue, GuiParameterPropertyFormatEdit,
    GuiParameterRowOperation, GuiParameterTextField, GuiParameterTextTarget,
    GuiParameterToggleField, GuiParameterToleranceEdit, GuiParameterValueType,
    GuiParameterWindowTool, GuiShellAction,
};
use oblikovati_viewport::ViewportPhysicalKey;

fn names(rt: &Runtime) -> Vec<String> {
    let rows = rows(rt).into_iter();
    rows.map(|row| row.detail.parameter_info.name).collect()
}

fn open_window(rt: &mut Runtime) {
    rt.shell_mut().set_parameters_open(true);
    // The window asks for the rows in its first frame, and draws them in a later one.
    for _ in 0..4 {
        frame(rt);
    }
}

fn add_number(rt: &mut Runtime, name: &str, source: &str) -> u64 {
    add(rt, name, GuiParameterInitialValue::Numeric(source.into())).parameter
}

#[test]
fn purge_unused_deletes_the_unread_parameters_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    add_number(&mut rt, "depth", "width / 2");
    add_number(&mut rt, "spare", "4 mm");
    open_window(&mut rt);
    click_on(&mut rt, "Purge Unused...");
    assert!(bounds(&rt, "Purge Unused Parameters").is_some());
    click_on(&mut rt, "depth");
    click_on(&mut rt, "OK");
    assert_eq!(names(&rt), ["width", "depth"], "{}", rt.status_message());
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(names(&rt), ["width", "depth", "spare"]);
}

#[test]
fn escape_closes_the_question_and_then_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    open_window(&mut rt);
    click_on(&mut rt, "Purge Unused...");
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    frame(&mut rt);
    assert!(bounds(&rt, "Purge Unused Parameters").is_none());
    assert!(bounds(&rt, "Purge Unused...").is_some());
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    frame(&mut rt);
    assert!(bounds(&rt, "Purge Unused...").is_none());
}

#[test]
fn the_open_window_shows_the_rows_of_a_new_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    open_window(&mut rt);
    assert!(bounds(&rt, "20.000000 mm").is_some());
    rt.handle_shell_action(&GuiShellAction::NewPart);
    for _ in 0..3 {
        frame(&mut rt);
    }
    assert!(bounds(&rt, "20.000000 mm").is_none());
    assert!(bounds(&rt, "Purge Unused...").is_some());
}

#[test]
fn a_text_is_shown_and_edited_without_quotes() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let steel = GuiParameterInitialValue::Text("Steel".into());
    let material = add(&mut rt, "material", steel);
    assert_eq!(material.detail.parameter_info.expression, "Steel");
    let equation = GuiParameterTextField::Equation;
    edit_text(&mut rt, material.parameter, equation, "Brass 2");
    let shown = row(&rt, "material").detail.parameter_info;
    assert_eq!(shown.expression, "Brass 2", "{}", rt.status_message());
}

#[test]
fn the_filter_hides_the_key_parameters() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let width = add_width(&mut rt).parameter;
    add_number(&mut rt, "depth", "4 mm");
    rt.handle_parameter_action(&GuiParameterAction::Toggle {
        document: document(&rt),
        parameter: width,
        field: GuiParameterToggleField::Key,
        value: true,
    });
    open_window(&mut rt);
    assert!(bounds(&rt, "4.000000 mm").is_some());
    click_on(&mut rt, "Filter");
    click_on(&mut rt, "Non-Key");
    assert!(bounds(&rt, "20.000000 mm").is_none());
    assert!(bounds(&rt, "4.000000 mm").is_some());
}

#[test]
fn a_used_parameter_is_not_deleted_and_a_cycle_is_refused() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let width = add_width(&mut rt).parameter;
    add_number(&mut rt, "depth", "width / 2");
    operate(&mut rt, width, GuiParameterRowOperation::Delete);
    assert_eq!(
        rt.status_message(),
        "width is not deleted: it is used by depth"
    );
    edit_text(&mut rt, width, GuiParameterTextField::Equation, "2 * depth");
    let status = rt.status_message();
    assert!(status.ends_with("width cannot use depth"), "{status}");
    assert_eq!(row(&rt, "width").detail.parameter_info.expression, "20 mm");
    assert_eq!(row(&rt, "depth").model_value_text, "10.000000 mm");
}

#[test]
fn a_new_number_has_the_unit_type_that_the_user_selected() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let value = |source: &str| GuiParameterInitialValue::Quantity {
        source: source.into(),
        dimension: Dimension::Length,
    };
    let height = add(&mut rt, "height", value("7"));
    assert_eq!(height.detail.parameter_info.expression, "7 mm");
    let refused = oblikovati_gui::GuiParameterCreation {
        document: document(&rt),
        request: 2,
        name: "tilt".into(),
        value: value("7 deg"),
    };
    rt.handle_parameter_action(&GuiParameterAction::Add(refused));
    assert!(rt.status_message().contains("expected length"));
    assert_eq!(names(&rt), ["height"]);
}

#[test]
fn an_exported_file_can_be_imported_in_a_different_part() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    let text = GuiParameterInitialValue::Text("steel".into());
    add(&mut rt, "material", text);
    let folder = tempfile::tempdir().unwrap();
    let filename = folder
        .path()
        .join("part.xml")
        .to_string_lossy()
        .into_owned();
    rt.handle_parameter_action(&GuiParameterAction::ExportXml {
        document: document(&rt),
        filename: filename.clone(),
        key_only: false,
    });
    rt.handle_shell_action(&GuiShellAction::NewPart);
    let document = document(&rt);
    let import = |filename| GuiParameterAction::ImportXml { document, filename };
    rt.handle_parameter_action(&import(format!("{filename}.missing")));
    assert!(rt.status_message().contains("part.xml.missing"));
    rt.handle_parameter_action(&import(filename));
    let status = rt.status_message();
    assert_eq!(status, "Parameters imported: 2 added, 0 changed");
    assert_eq!(row(&rt, "material").detail.units, "text");
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert!(rows(&rt).is_empty());
}

#[test]
fn all_values_and_the_property_format_change_the_rows() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    let document = document(&rt);
    let target = GuiParameterTextTarget {
        document,
        parameter: id,
        field: GuiParameterTextField::Equation,
    };
    rt.handle_parameter_action(&GuiParameterAction::Tolerance(GuiParameterToleranceEdit {
        target,
        request: 1,
        tolerance: Tolerance {
            type_: TOLERANCE_SYMMETRIC,
            upper: 0.01,
            lower: -0.01,
            ..Default::default()
        },
        selection: oblikovati_api::types::MODEL_VALUE_NOMINAL,
        precision: None,
    }));
    rt.handle_parameter_action(&GuiParameterAction::SetAllValues {
        document,
        selection: MODEL_VALUE_UPPER,
    });
    let shown = row(&rt, "width");
    assert_eq!(shown.model_value_text, "20.100000 mm");
    assert_eq!(shown.detail.parameter_info.value, "20.000000 mm");
    let mut format = *shown.detail.custom_property_format.unwrap();
    format.units = "in".into();
    let edit = GuiParameterPropertyFormatEdit {
        target,
        request: 1,
        format,
    };
    rt.handle_parameter_action(&GuiParameterAction::PropertyFormat(edit));
    let stored = row(&rt, "width").detail.custom_property_format.unwrap();
    assert_eq!(stored.units, "in", "{}", rt.status_message());
}

#[test]
fn the_switch_of_immediate_update_tells_about_a_waiting_change() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let id = add_width(&mut rt).parameter;
    open_window(&mut rt);
    let state = |rt: &Runtime| rt.parameter_snapshot().unwrap().unwrap().update;
    assert_eq!(state(&rt), GuiModelUpdate::Immediate);
    click_on(&mut rt, "Immediate Update");
    assert_eq!(state(&rt), GuiModelUpdate::Deferred);
    edit_text(&mut rt, id, GuiParameterTextField::Equation, "30 mm");
    frame(&mut rt);
    frame(&mut rt);
    assert!(bounds(&rt, "The model needs an update").is_some());
    rt.handle_shell_action(&GuiShellAction::UpdatePart);
    assert_eq!(state(&rt), GuiModelUpdate::Deferred);
}

#[test]
fn a_changed_type_shows_in_the_row_and_a_refusal_names_the_parameter() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let parameter = add_width(&mut rt).parameter;
    let document = document(&rt);
    let change = |target| GuiParameterAction::Row {
        document,
        parameter,
        operation: GuiParameterRowOperation::ChangeType(target),
    };
    rt.handle_parameter_action(&change(GuiParameterValueType::Boolean));
    let status = rt.status_message();
    assert!(
        status.contains("width") && status.contains("true or false"),
        "{status}"
    );
    rt.handle_parameter_action(&change(GuiParameterValueType::Numeric(Dimension::Angle)));
    assert_eq!(row(&rt, "width").detail.parameter_info.expression, "20 deg");
    rt.handle_parameter_action(&change(GuiParameterValueType::Text));
    assert_eq!(
        row(&rt, "width").detail.units,
        "text",
        "{}",
        rt.status_message()
    );
}

#[test]
fn browse_gives_the_parameters_of_a_file_and_cancel_gives_none() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    add_width(&mut rt);
    let name = json!({"newFullDocumentName": "/sizes.opd"});
    call_wire(&mut rt, METHOD_DOCUMENTS_SAVE_AS, name);
    let closed = json!({"id": document(&rt), "force": true});
    call_wire(&mut rt, METHOD_DOCUMENTS_CLOSE, closed);
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Case"}),
    );
    let browse = GuiParameterAction::Window {
        document: document(&rt),
        tool: GuiParameterWindowTool::BrowseLinkSource,
    };
    rt.handle_parameter_action(&browse);
    assert!(rt.build_frame_commands().chooses_model_file);
    rt.handle_shell_action(&GuiShellAction::CancelModelFile);
    assert!(!rt.build_frame_commands().chooses_model_file);
    rt.handle_parameter_action(&browse);
    rt.handle_shell_action(&GuiShellAction::OpenDocument(OpenDocumentArgs {
        full_document_name: kept_path("/sizes.opd"),
        ..Default::default()
    }));
    let sources = rt.parameter_snapshot().unwrap().unwrap().link_sources;
    assert_eq!(sources.len(), 1, "{}", rt.status_message());
    assert_eq!(sources[0].parameters[0].name, "width");
}
