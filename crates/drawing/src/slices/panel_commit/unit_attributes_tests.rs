// SPDX-License-Identifier: GPL-2.0-only
//! The user gives a text its own notation for values (#4434).

use super::tests::set;
use crate::{
    model::{DrawingDocument, DrawingTextNoteDefinition},
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{InteractiveTool, PanelValue};

fn noted() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    let note = DrawingTextNoteDefinition::new("TEXT:1", [50.0, 60.0], "Hull");
    doc.add_text_note(0, note).unwrap();
    doc
}

fn enabled(tool: &dyn InteractiveTool, field: &str) -> bool {
    !tool.panel_spec().disabled_fields.contains(field)
}

#[test]
fn the_notation_of_the_standard_locks_each_unit_field() {
    let doc = noted();
    let mut tool = DrawingCommandSlice::unit_attributes_tool(&doc, "TEXT:1").unwrap();
    for field in ["linear", "decimal", "alternate", "display_style"] {
        assert!(!enabled(tool.as_ref(), field), "{field}");
    }
    set(&mut tool, "standards", PanelValue::Toggle(false));
    assert!(enabled(tool.as_ref(), "linear") && enabled(tool.as_ref(), "alternate"));
    assert!(!enabled(tool.as_ref(), "display_style"));
    set(&mut tool, "alternate", PanelValue::Toggle(true));
    assert!(enabled(tool.as_ref(), "display_style"));
}

#[test]
fn ok_keeps_the_notation_with_the_text() {
    let mut doc = noted();
    let mut tool = DrawingCommandSlice::unit_attributes_tool(&doc, "TEXT:1").unwrap();
    set(&mut tool, "standards", PanelValue::Toggle(false));
    set(&mut tool, "linear", PanelValue::Choice("in".into()));
    set(&mut tool, "unit_string", PanelValue::Toggle(true));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let own = doc.unit_attributes_of(0).unwrap();
    assert!(!own.use_standards_notation && own.primary_unit_string);
    assert_eq!(own.primary_linear_units, "in");
    assert_eq!(doc.text_notes_on_sheet(0)[0].text, "Hull");
    assert!(DrawingCommandSlice::unit_attributes_tool(&doc, "TEXT:2").is_err());
}
