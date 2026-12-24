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
    assert!((note.text_height_mm() - 3.048).abs() < 1e-12); // tol:length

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

#[test]
fn a_change_in_the_middle_keeps_the_styles_before_and_after_it() {
    let bold = |text: &str| DrawingTextStyleRun {
        bold: true,
        ..DrawingTextStyleRun::plain(text)
    };
    let runs = [
        bold("Hull"),
        DrawingTextStyleRun::plain(" note "),
        bold("A"),
    ];
    let changed = sync_runs_with_text(&runs, "Hull check note A");
    assert_eq!(
        changed,
        [
            bold("Hull"),
            DrawingTextStyleRun::plain(" check note "),
            bold("A")
        ]
    );
    assert!(sync_runs_with_text(&runs, "").is_empty());
    assert_eq!(
        sync_runs_with_text(&[], "new"),
        [DrawingTextStyleRun::plain("new")]
    );
}

#[test]
fn a_note_refuses_a_height_that_is_not_a_length() {
    let mut note = DrawingTextNoteDefinition::new("TEXT:1", [1.0, 2.0], "note");
    note.text_height_label = "large".into();
    let refusal = note.validate().unwrap_err().to_string();
    assert!(refusal.contains("\"large\""), "{refusal}");
}
