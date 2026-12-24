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
    set(&mut tool, "size", choice("B"));
    set(&mut tool, "corner", choice("Upper Left"));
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
    set(&mut tool, "size", choice("Custom Size (mm)"));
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
    set(&mut tool, "size", choice("Custom Size (mm)"));
    set(&mut tool, "width", PanelValue::Expression("0".into()));
    let refused = commit(&mut doc, tool.as_ref()).unwrap_err();
    assert!(
        refused.contains("width") && refused.contains('0'),
        "{refused}"
    );
    let missing = DrawingCommandSlice::sheet_tool(&doc, 2).err().unwrap();
    assert!(missing.to_string().contains("one of 1 sheets"), "{missing}");
}

fn shown(tool: &dyn InteractiveTool, field: &str) -> String {
    match tool.commit_values().remove(field) {
        Some(PanelValue::Expression(text)) => text,
        other => panic!("{field}: expected a length, got {other:?}"),
    }
}

/// The lengths follow the size and the orientation, and only a custom size unlocks them.
#[test]
fn the_size_gives_the_lengths_and_a_custom_size_keeps_them() {
    let doc = DrawingDocument::new();
    let mut tool = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
    let lengths = |tool: &dyn InteractiveTool| [shown(tool, "height"), shown(tool, "width")];
    assert_eq!(lengths(tool.as_ref()), ["297 mm", "420 mm"]);
    set(&mut tool, "size", choice("A4"));
    assert_eq!(lengths(tool.as_ref()), ["210 mm", "297 mm"]);
    set(&mut tool, "orientation", choice("Portrait"));
    assert_eq!(lengths(tool.as_ref()), ["297 mm", "210 mm"]);
    let locked = tool.panel_spec().disabled_fields;
    assert!(locked.contains("height") && locked.contains("width"));
    set(&mut tool, "size", choice("Custom Size (mm)"));
    assert_eq!(lengths(tool.as_ref()), ["297 mm", "210 mm"]);
    assert!(tool.panel_spec().disabled_fields.is_empty());
    set(&mut tool, "size", choice("Custom Size (in)"));
    assert_eq!(lengths(tool.as_ref()), ["11.6929 in", "8.2677 in"]);
    set(&mut tool, "size", choice("D"));
    assert_eq!(lengths(tool.as_ref()), ["34 in", "22 in"]);
}

#[test]
fn a_paper_without_a_name_in_the_api_keeps_its_label() {
    for (label, sides) in [("F", [1016.0, 711.2]), ("Custom Size (in)", [508.0, 254.0])] {
        let mut doc = DrawingDocument::new();
        let mut tool = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
        set(&mut tool, "size", choice(label));
        if label != "F" {
            set(&mut tool, "width", PanelValue::Expression("20".into()));
            set(&mut tool, "height", PanelValue::Expression("254 mm".into()));
        }
        commit(&mut doc, tool.as_ref()).unwrap();
        let got = doc.sheets()[0].dimensions_mm().unwrap();
        assert!(
            [0, 1].iter().all(|k| (got[*k] - sides[*k]).abs() < 0.01),
            "{label}: {got:?}"
        );
        assert_eq!(doc.sheets()[0].display_size_label(), label);
        let again = DrawingCommandSlice::sheet_tool(&doc, 1).unwrap();
        assert_eq!(again.commit_values()["size"], choice(label));
    }
}

#[test]
fn a_format_needs_a_new_name_and_gives_its_paper_to_a_sheet() {
    let mut doc = DrawingDocument::new();
    let mut tool = DrawingCommandSlice::sheet_format_tool(&doc, 1).unwrap();
    assert_eq!(tool.panel_spec().title, "Create Sheet Format");
    assert!(!tool.panel_spec().is_valid(), "OK waits for a name");
    set(&mut tool, "name", text("Shop A3"));
    commit(&mut doc, tool.as_ref()).unwrap();
    let refused = commit(&mut doc, tool.as_ref()).unwrap_err();
    assert!(
        refused.contains("a new name") && refused.contains("Shop A3"),
        "{refused}"
    );
    doc.add_sheet_using_format("Sheet:2", "Shop A3").unwrap();
    assert_eq!(doc.sheets()[1].display_size_label(), "A3");
}
