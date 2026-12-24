// SPDX-License-Identifier: GPL-2.0-only
//! The table panel changes the cells, the rows, and the order of a table that is on the sheet.

use super::tests::{set, started, text};
use crate::{
    model::{DrawingDocument, DrawingGeneralTableDefinition},
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, ToolPick, ToolStepOutcome,
};

fn expression(text: &str) -> PanelValue {
    PanelValue::Expression(text.into())
}

fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

/// A table of two columns and three rows with its upper left corner at (80, 220).
fn with_table() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.GeneralTable", &[[80.0, 220.0]]);
    set(&mut tool, "columns", expression("2"));
    set(&mut tool, "rows", expression("3"));
    ok(&mut doc, tool.as_ref()).unwrap();
    doc
}

fn ok(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) -> Result<String, String> {
    let done = DrawingCommandSlice::commit_panel(doc, tool, None);
    done.map_err(|cause| cause.to_string())
}

fn edit(doc: &DrawingDocument) -> Box<dyn InteractiveTool> {
    let tool = DrawingCommandSlice::table_tool_at(doc, [90.0, 215.0]);
    tool.unwrap().expect("a table at this point")
}

fn table(doc: &DrawingDocument) -> &DrawingGeneralTableDefinition {
    doc.general_tables_on_sheet(0)[0]
}

fn first_cells(doc: &DrawingDocument) -> Vec<&str> {
    let rows = table(doc).rows.iter();
    rows.map(|row| row.cells[0].as_str()).collect()
}

#[test]
fn the_panel_writes_cells_of_many_rows_and_sorts_them_as_numbers() {
    let mut doc = with_table();
    let mut tool = edit(&doc);
    set(&mut tool, "head:0", text("QTY"));
    set(&mut tool, "width:1", expression("40"));
    for (row, value) in ["10", "9", "2"].into_iter().enumerate() {
        set(&mut tool, "row", expression(&(row + 1).to_string()));
        set(&mut tool, &format!("cell:{row}:0"), text(value));
    }
    set(&mut tool, "sort", choice("1: QTY"));
    ok(&mut doc, tool.as_ref()).unwrap();
    assert_eq!(first_cells(&doc), ["2", "9", "10"]);
    let columns = &table(&doc).columns;
    assert_eq!(
        (columns[0].heading.as_str(), columns[1].width_mm),
        ("QTY", 40.0)
    );

    let mut tool = edit(&doc);
    set(&mut tool, "row", expression("2"));
    let spec = tool.panel_spec();
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let shows_nine = |control: &PanelControlSpec| matches!(control, PanelControlSpec::TextInput { id, value, .. } if id == "cell:1:0" && value == "9");
    assert!(controls.any(shows_nine), "{spec:?}");
    set(&mut tool, "row_action", choice("Delete Row"));
    ok(&mut doc, tool.as_ref()).unwrap();
    assert_eq!(first_cells(&doc), ["2", "10"]);
}

#[test]
fn an_insert_puts_an_empty_row_below_the_row_of_the_panel() {
    let mut doc = with_table();
    let mut tool = edit(&doc);
    set(&mut tool, "cell:0:0", text("A"));
    set(&mut tool, "row_action", choice("Insert Row Below"));
    set(&mut tool, "shown:2", PanelValue::Toggle(false));
    ok(&mut doc, tool.as_ref()).unwrap();
    assert_eq!(first_cells(&doc), ["A", "", "", ""]);
    let shown: Vec<_> = table(&doc).rows.iter().map(|row| row.visible).collect();
    assert_eq!(shown, [true, true, true, false]);
}

#[test]
fn a_row_of_a_source_file_keeps_its_place_and_a_changed_cell_stays() {
    let mut doc = DrawingDocument::new();
    let source = "NAME,QTY\nBOLT,4";
    let made = DrawingGeneralTableDefinition::from_csv("", [80.0, 220.0], "a.csv", source, true);
    doc.add_general_table(0, made.unwrap()).unwrap();
    let mut tool = edit(&doc);
    set(&mut tool, "row_action", choice("Delete Row"));
    let refused = ok(&mut doc, tool.as_ref()).unwrap_err();
    assert!(refused.contains("got row 1"), "{refused}");
    let mut tool = edit(&doc);
    set(&mut tool, "cell:0:1", text("5"));
    ok(&mut doc, tool.as_ref()).unwrap();
    let newer = "NAME,QTY\nBOLT,8";
    doc.update_general_tables_for_csv(0, "a.csv", newer)
        .unwrap();
    assert_eq!(table(&doc).rows[0].cells, ["BOLT", "5"]);
}

#[test]
fn wrong_input_is_refused_and_changes_nothing() {
    let doc = with_table();
    let mut tool = edit(&doc);
    for (field, value) in [
        ("row", "4"),
        ("row", "0"),
        ("width:0", "-1"),
        ("width:7", "10"),
        ("unknown", "1"),
    ] {
        let step = tool.on_panel_edit(field, expression(value));
        assert!(
            matches!(step, ToolStepOutcome::Rejected { .. }),
            "{field}={value}: {step:?}"
        );
    }
    let step = tool.on_viewport_pick(ToolPick::Point2D([0.0; 2]));
    assert!(matches!(step, ToolStepOutcome::Rejected { .. }));
    assert!(tool.commit_values().is_empty());
    let beside = DrawingCommandSlice::table_tool_at(&doc, [79.0, 215.0]);
    assert!(beside.unwrap().is_none());
}
