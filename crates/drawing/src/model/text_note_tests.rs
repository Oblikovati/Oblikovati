// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::DrawingSheetRecipe;

#[test]
fn text_note_crud_rotation_and_tokens() {
    let mut doc = DrawingDocument::new();
    doc.add_sheet(DrawingSheetRecipe::a3_landscape("Sheet:2"))
        .expect("add second sheet");
    let sheet = doc.active_sheet();
    assert_eq!(sheet, 1);

    let mut note = DrawingTextNoteDefinition::new("", [120.0, 140.0], "<Sheet Number>");
    assert_eq!(note.resolved_text(&doc, sheet), "2");

    note.text = "Hull inspection note - revised".into();

    note.rotate_cw();
    assert_eq!(note.rotation_deg, 90);
    note.rotate_ccw();
    assert_eq!(note.rotation_deg, 0);

    let name = doc.add_text_note(sheet, note).expect("add text note");
    assert_eq!(name, "TEXT:1");
    assert_eq!(doc.text_notes_on_sheet(sheet).len(), 1);
    assert!(doc.delete_text_note(sheet, &name).expect("delete"));
    assert!(doc.text_notes_on_sheet(sheet).is_empty());
}
