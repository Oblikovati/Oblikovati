// SPDX-License-Identifier: GPL-2.0-only
//! The Model State Table shows the table of the part and stores the accepted rows (#4429).

use super::*;
use crate::runtime::tests::call_wire;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_MODEL_STATES_CREATE, METHOD_MODEL_STATES_LIST,
};
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

/// A part with the member "Capture", and the open table.
fn open_table() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Hull"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, part);
    call_wire(
        &mut desktop,
        METHOD_MODEL_STATES_CREATE,
        json!({"name": "Capture"}),
    );
    ask(&mut desktop, Ask::Open).unwrap();
    desktop
}

fn ask(desktop: &mut Desktop, request: Ask) -> Result<(), String> {
    let document = desktop.active_document_number().unwrap();
    desktop.run_action(&GuiShellAction::ModelStateTable { document, request })
}

fn shown(desktop: &Desktop) -> Option<Arc<GuiModelStateTable>> {
    desktop.build_frame_commands().model_state_table
}

/// The shown table with a new name for its last row.
fn renamed(desktop: &Desktop, name: &str) -> SetModelStateTableArgs {
    let view = shown(desktop).unwrap().view.clone();
    let mut rows = view.rows.unwrap();
    rows.last_mut().unwrap().name = name.into();
    SetModelStateTableArgs {
        expected_generation: view.generation,
        rows: Some(rows),
        columns: view.columns,
        properties: view.properties,
        suppressions: view.suppressions,
        parameters: view.parameters,
    }
}

#[test]
fn ok_stores_the_new_name_and_closes_the_window() {
    let _lease = crate::test_context::acquire();
    let mut desktop = open_table();
    let table = renamed(&desktop, "Bare");
    ask(&mut desktop, Ask::Apply(Box::new(table))).unwrap();
    assert!(shown(&desktop).is_none());
    let listed = call_wire(&mut desktop, METHOD_MODEL_STATES_LIST, json!({}));
    assert!(listed.to_string().contains("\"Bare\""), "{listed}");
}

#[test]
fn a_refused_table_keeps_the_window_with_the_cause() {
    let _lease = crate::test_context::acquire();
    let mut desktop = open_table();
    let table = renamed(&desktop, "");
    let cause = ask(&mut desktop, Ask::Apply(Box::new(table))).unwrap_err();
    let table = shown(&desktop).unwrap();
    assert_eq!(table.refusal, cause);
    assert_eq!(table.view.rows.as_ref().map(Vec::len), Some(2));
}

#[test]
fn verify_tells_about_two_equal_names_and_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut desktop = open_table();
    let first = shown(&desktop).unwrap().view.rows.as_ref().unwrap()[0]
        .name
        .clone();
    let table = renamed(&desktop, &first);
    ask(&mut desktop, Ask::Verify(Box::new(table))).unwrap();
    let shown = shown(&desktop).unwrap();
    assert!(!shown.check.as_ref().unwrap().valid);
    assert_eq!(shown.view.rows.as_ref().unwrap()[1].name, "Capture");
}

#[test]
fn close_ends_the_window_and_a_late_request_for_another_document_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut desktop = open_table();
    ask(&mut desktop, Ask::Close).unwrap();
    assert!(shown(&desktop).is_none());
    let late = GuiShellAction::ModelStateTable {
        document: 99,
        request: Ask::Open,
    };
    assert!(desktop.run_action(&late).unwrap_err().contains("99"));
}
