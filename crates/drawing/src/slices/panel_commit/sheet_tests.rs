// SPDX-License-Identifier: GPL-2.0-only
//! The sheet panel makes a sheet, and it changes the paper of a sheet that has views.

use super::tests::{set, started, text};
use crate::{model::DrawingDocument, slices::DrawingCommandSlice};
use oblikovati_api::types::{SHEET_LANDSCAPE, SHEET_SIZE_ANSI_B, TOP_LEFT_TITLE_BLOCK};
use oblikovati_command_core::{InteractiveTool, PanelValue};

fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

fn commit(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) -> Result<String, String> {
    let done = DrawingCommandSlice::commit_panel(doc, tool, None);
    done.map_err(|cause| cause.to_string())
}

#[test]
fn a_new_sheet_has_the_paper_and_a_free_name() {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.AddSheet", &[]);
    set(&mut tool, "size", choice("ANSI B"));
    set(&mut tool, "corner", choice("Top Left"));
    commit(&mut doc, tool.as_ref()).unwrap();
    let sheet = &doc.sheets()[1];
    assert_eq!((sheet.name.as_str(), doc.active_sheet()), ("Sheet:2", 1));
    assert_eq!(sheet.size, SHEET_SIZE_ANSI_B);
    assert_eq!(sheet.orientation, SHEET_LANDSCAPE);
    assert_eq!(sheet.title_block_at, TOP_LEFT_TITLE_BLOCK);
}

#[test]
fn an_edit_changes_the_paper_and_keeps_the_items_of_the_sheet() {
    let mut doc = DrawingDocument::new();
    let mut table = started("Drawing.GeneralTable", &[[80.0, 220.0]]);
    set(&mut table, "title", text("CUTS"));
    commit(&mut doc, table.as_ref()).unwrap();
    let before = doc.sheets()[0].clone();

    let same = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
    commit(&mut doc, same.as_ref()).unwrap();
    assert_eq!(doc.sheets(), std::slice::from_ref(&before));

    let mut tool = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
    set(&mut tool, "size", choice("Custom"));
    set(&mut tool, "width", PanelValue::Expression("500".into()));
    set(&mut tool, "height", PanelValue::Expression("700".into()));
    set(&mut tool, "revision", text("C"));
    set(&mut tool, "no_count", PanelValue::Toggle(true));
    commit(&mut doc, tool.as_ref()).unwrap();
    let sheet = &doc.sheets()[0];
    assert_eq!(sheet.dimensions_mm(), Ok([700.0, 500.0]));
    assert_eq!(
        (sheet.revision.as_str(), sheet.exclude_from_count),
        ("C", true)
    );
    assert_eq!(sheet.annotations, before.annotations);
}

#[test]
fn a_custom_sheet_without_a_size_and_a_missing_sheet_are_refused() {
    let mut doc = DrawingDocument::new();
    let mut tool = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
    set(&mut tool, "size", choice("Custom"));
    set(&mut tool, "width", PanelValue::Expression("0".into()));
    let refused = commit(&mut doc, tool.as_ref()).unwrap_err();
    assert!(
        refused.contains("width") && refused.contains('0'),
        "{refused}"
    );
    let missing = DrawingCommandSlice::sheet_tool(&doc, 2).err().unwrap();
    assert!(missing.to_string().contains("one of 1 sheets"), "{missing}");
}
