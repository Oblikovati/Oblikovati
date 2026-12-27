// SPDX-License-Identifier: GPL-2.0-only
//! Notes and leader texts from the values of the Format Text window (#4434).

use super::*;
use crate::slices::{
    DrawingCommandSlice,
    panel_commit::tests::{set, started, text},
};

const HULL: &str = r#"[{"text":"Hull","italic":true},{"text":" note"}]"#;

fn placed_note() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.AddNote", &[[50.0, 60.0]]);
    set(&mut tool, "text", text("Hull note"));
    set(&mut tool, "runs", text(HULL));
    set(&mut tool, "height", PanelValue::Choice("5.00 mm".into()));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    doc
}

#[test]
fn a_note_has_the_place_the_height_and_the_format_of_the_window() {
    let doc = placed_note();
    let note = doc.text_notes_on_sheet(0)[0];
    assert_eq!(
        (note.text.as_str(), note.position_mm),
        ("Hull note", [50.0, 60.0])
    );
    assert_eq!(note.text_height_mm(), 5.0);
    assert_eq!(
        (note.runs[0].text.as_str(), note.runs[0].italic),
        ("Hull", true)
    );
    assert!(!note.runs[1].italic);
}

#[test]
fn two_corners_give_a_note_a_box_that_an_edit_keeps() {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.AddNote", &[[50.0, 60.0], [90.0, 100.0]]);
    set(&mut tool, "text", text("Hull note"));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let before = doc.text_notes_on_sheet(0)[0].clone();
    assert_eq!(before.box_corner_mm, Some([90.0, 60.0]));
    let tool = note_tool(&doc, "TEXT:1").unwrap();
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    assert_eq!(*doc.text_notes_on_sheet(0)[0], before);
}

#[test]
fn ok_without_a_change_keeps_the_note_and_an_edit_keeps_its_turn() {
    let mut doc = placed_note();
    turn_note(&mut doc, "TEXT:1", true).unwrap();
    let before = doc.text_notes_on_sheet(0)[0].clone();
    let tool = note_tool(&doc, "TEXT:1").unwrap();
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    assert_eq!(*doc.text_notes_on_sheet(0)[0], before);
    let mut tool = note_tool(&doc, "TEXT:1").unwrap();
    set(&mut tool, "text", text("Hull note - revised"));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let note = doc.text_notes_on_sheet(0)[0];
    assert_eq!(
        (note.text.as_str(), note.rotation_deg),
        ("Hull note - revised", 90)
    );
    assert!(note.runs[0].italic, "the first word stays italic");
    turn_note(&mut doc, "TEXT:1", false).unwrap();
    assert_eq!(doc.text_notes_on_sheet(0)[0].rotation_deg, 0);
}

#[test]
fn a_leader_text_has_each_point_that_the_user_clicked() {
    let mut doc = DrawingDocument::new();
    let clicks = [[50.0, 60.0], [90.0, 100.0], [120.0, 100.0]];
    let mut tool = started("Drawing.LeaderText", &clicks);
    set(&mut tool, "text", text("DEBURR"));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let leader = doc.leader_texts_on_sheet(0)[0].clone();
    assert_eq!(
        (leader.points_mm.len(), leader.text.as_str()),
        (3, "DEBURR")
    );
    let tool = note_tool(&doc, &leader.name).unwrap();
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    assert_eq!(*doc.leader_texts_on_sheet(0)[0], leader);
    let found = |at| doc.leader_text_at(at, 2.0);
    assert_eq!(found([70.0, 81.0]), Some(leader.name.as_str()));
    assert_eq!(found([70.0, 90.0]), None, "too far from each line");
    assert_eq!(
        found([125.0, 100.0]),
        None,
        "after the end of the last line"
    );
}

#[test]
fn faults_have_a_name() {
    let mut doc = DrawingDocument::new();
    let empty = started("Drawing.AddNote", &[[50.0, 60.0]]);
    let refusal = DrawingCommandSlice::commit_panel(&mut doc, empty.as_ref(), None);
    assert!(refusal.unwrap_err().to_string().contains("not empty"));
    assert!(note_tool(&doc, "TEXT:7").is_err());
    assert!(turn_note(&mut doc, "TEXT:7", true).is_err());
}
