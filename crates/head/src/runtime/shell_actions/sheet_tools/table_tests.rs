// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a new table gives way to the click for its place, and only a file with rows is a
//! source (#4399).

use crate::runtime::shell_actions::sheet_tools::tests::{annotations, set_field};
use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::METHOD_DRAWING_ANNOTATIONS_LIST;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiShellAction, GuiTableAction, PropertyPanelEvent};
use serde_json::json;

const COMMAND: &str = "Drawing.GeneralTable";
const PLACE: &str = "Click a location on the sheet to place table";
const ROWS: &[u8] = b"Item,Length\nRail,40\nPost,90\n";

fn ok(rt: &mut Runtime) {
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
}

fn press_button(rt: &mut Runtime, field: &str) {
    set_field(rt, field, PanelValue::Toggle(true));
}

fn take_file(rt: &mut Runtime, path: &str) {
    press_button(rt, "browse");
    show(rt);
    assert!(rt.table_source_folder().is_some());
    let file = GuiTableAction::Source(Some(path.into()));
    assert!(rt.try_prompt_modal_shell_action(&GuiShellAction::Table(file)));
    assert!(rt.table_source_folder().is_none());
}

/// A drawing with a table of the file "cuts.csv" at (200, 250).
pub(in crate::runtime::shell_actions::sheet_tools) fn cuts_drawing() -> Runtime {
    let (mut rt, _) = block_drawing();
    let files = rt.workspace.files_mut();
    files.insert("cuts.csv", ROWS.to_vec()).unwrap();
    rt.start_command(COMMAND).unwrap();
    take_file(&mut rt, "cuts.csv");
    ok(&mut rt);
    // The file window and the panel go away in this frame, and a user clicks after that.
    show(&mut rt);
    assert_eq!(rt.status_message(), PLACE);
    click_sheet(&mut rt, [200.0, 250.0]);
    show(&mut rt);
    rt
}

#[test]
fn general_table_is_placed_by_a_click_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    click_sheet(&mut rt, [200.0, 250.0]);
    assert_eq!(annotations(&mut rt), 0, "the panel waits for OK");
    set_field(&mut rt, "columns", PanelValue::Expression("2".into()));
    let panel = rt.shell().property_panel().active_spec().expect("a panel");
    assert!(panel.is_valid(), "OK is ready before the click: {panel:?}");
    ok(&mut rt);
    show(&mut rt);
    assert_eq!(rt.status_message(), PLACE);
    assert!(!rt.shell().property_panel().is_open());
    assert_eq!(annotations(&mut rt), 0);
    click_sheet(&mut rt, [200.0, 250.0]);
    assert_eq!(annotations(&mut rt), 1, "{}", rt.status_message());
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.texts.iter().any(|text| text.text == "Column 2"));
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(annotations(&mut rt), 0);
}

#[test]
fn a_table_that_the_sheet_refuses_opens_the_panel_again() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    set_field(&mut rt, "source", PanelValue::Text("missing.csv".into()));
    ok(&mut rt);
    click_sheet(&mut rt, [200.0, 250.0]);
    assert!(rt.status_message().contains("missing.csv"));
    assert!(rt.shell().property_panel().is_open());
    // Escape and a new start begin with the values of the panel.
    rt.escape_active_interaction();
    rt.start_command(COMMAND).unwrap();
    show(&mut rt);
    assert!(rt.shell().property_panel().is_open());
    assert_eq!(annotations(&mut rt), 0);
}

#[test]
fn a_view_and_a_file_without_rows_give_a_notice() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    press_button(&mut rt, "select_view");
    click_sheet(&mut rt, [300.0, 50.0]);
    assert!(rt.frame.sheet_notice.is_none(), "there is no view");
    click_sheet(&mut rt, [100.0, 150.0]);
    let notice = rt.frame.sheet_notice.take().expect("a notice");
    assert!(notice.text.contains("select another file") || notice.text.contains("Select another"));
    take_file(&mut rt, "block.opd");
    let notice = rt.frame.sheet_notice.take().expect("a notice");
    assert!(notice.text.contains("block.opd"), "{}", notice.text);
    assert!(rt.shell().property_panel().is_open());
}

#[test]
fn a_file_gives_the_headings_and_the_rows() {
    let _lease = crate::test_context::acquire();
    let mut rt = cuts_drawing();
    let sheet = rt.active_sheet().expect("a sheet");
    for cell in ["Item", "Length", "Rail", "40", "Post", "90"] {
        let is_shown = sheet.texts.iter().any(|text| text.text == cell);
        assert!(is_shown, "{cell}: {}", rt.status_message());
    }
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(annotations(&mut rt), 0);
}

#[test]
fn general_table_keeps_columns_rows_and_title_and_undo_removes_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command(COMMAND).unwrap();
    set_field(&mut rt, "columns", PanelValue::Expression("3".into()));
    set_field(&mut rt, "rows", PanelValue::Expression("2".into()));
    set_field(&mut rt, "title", PanelValue::Text("CUT LIST".into()));
    ok(&mut rt);
    show(&mut rt);
    assert_eq!(rt.status_message(), PLACE);
    click_sheet(&mut rt, [200.0, 250.0]);
    let listed = call_wire(&mut rt, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    let t = &listed["annotations"][0];
    assert_eq!(
        (&t["kind"], &t["tag"]),
        (&json!("customTable"), &json!("CUT LIST"))
    );
    assert_eq!((&t["curveCount"], &t["rowCount"]), (&json!(3), &json!(2)));
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.texts.iter().any(|text| text.text == "CUT LIST"));
    assert!(sheet.texts.iter().any(|text| text.text == "Column 3"));
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(annotations(&mut rt), 0);
}
