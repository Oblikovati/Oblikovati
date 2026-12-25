// SPDX-License-Identifier: GPL-2.0-only
//! The formatted text of a note on the sheet (#4434).

use crate::model::{
    DrawingArrowheadStyle, DrawingDocument, DrawingLeaderTextDefinition, DrawingTextNoteDefinition,
    DrawingTextStyleRun,
};
use crate::slices::{DrawingCommandSlice, DrawingSheetModel};
use oblikovati_foundation::{SheetScene, SheetText};

fn italic(text: &str) -> DrawingTextStyleRun {
    DrawingTextStyleRun {
        italic: true,
        ..DrawingTextStyleRun::plain(text)
    }
}

fn scene_of(note: DrawingTextNoteDefinition) -> SheetScene {
    let mut doc = DrawingDocument::new();
    doc.add_text_note(0, note).unwrap();
    DrawingCommandSlice::sheet_scene(&doc, &DrawingSheetModel::default()).unwrap()
}

fn texts_of<'a>(scene: &'a SheetScene, item: &str) -> Vec<&'a SheetText> {
    let texts = scene.texts.iter();
    texts.filter(|text| text.item == item).collect()
}

#[test]
fn each_line_keeps_the_pieces_that_are_bold_or_italic() {
    let mut note = DrawingTextNoteDefinition::new("", [50.0, 60.0], "Hull inspection\nnote");
    note.runs = vec![
        italic("Hull"),
        DrawingTextStyleRun::plain(" inspection\nnote"),
    ];
    let scene = scene_of(note);
    let [first, second] = texts_of(&scene, "TEXT:1")[..] else {
        panic!("two lines");
    };
    assert_eq!(first.text, "Hull inspection");
    assert_eq!(first.styles, [(4, false, true), (11, false, false)]);
    assert_eq!((second.text.as_str(), second.styles.len()), ("note", 0));
    assert!(second.position_mm[1] < first.position_mm[1]);
}

#[test]
fn the_second_line_of_a_note_that_reads_downward_is_to_the_left() {
    let mut note = DrawingTextNoteDefinition::new("", [50.0, 60.0], "one\ntwo");
    note.rotate_cw();
    let scene = scene_of(note);
    let [first, second] = texts_of(&scene, "TEXT:1")[..] else {
        panic!("two lines");
    };
    assert_eq!(first.clockwise_deg, 90.0);
    assert!(second.position_mm[0] < first.position_mm[0]);
    assert!((second.position_mm[1] - first.position_mm[1]).abs() < 1e-9); // tol:length
}

#[test]
fn a_note_in_a_box_starts_below_its_upper_side_and_breaks_its_lines() {
    let mut note = DrawingTextNoteDefinition::new("", [0.0; 2], "Hull inspection note");
    note.place_in_box([90.0, 40.0], [50.0, 80.0]);
    assert_eq!(note.position_mm, [50.0, 80.0 - note.text_height_mm()]);
    assert_eq!(note.box_width_mm(), Some(40.0));
    note.place_in_box([50.0, 40.0], [70.0, 80.0]);
    let scene = scene_of(note);
    let lines = texts_of(&scene, "TEXT:1");
    let lines: Vec<_> = lines.iter().map(|line| line.text.trim_end()).collect();
    assert_eq!(lines, ["Hull", "inspection", "note"]);
}

#[test]
fn a_leader_has_its_arrowhead_and_no_arrowhead_when_the_user_selects_none() {
    let strokes = |style| {
        let mut doc = DrawingDocument::new();
        let points = vec![[50.0, 60.0], [80.0, 90.0]];
        let mut leader = DrawingLeaderTextDefinition::new("", None, points, "DEBURR");
        leader.arrowhead_style = style;
        doc.add_leader_text(0, leader).unwrap();
        let model = DrawingSheetModel::default();
        let scene = DrawingCommandSlice::sheet_scene(&doc, &model).unwrap();
        scene.strokes.len()
    };
    let with = strokes(DrawingArrowheadStyle::ByStyle);
    assert_eq!(with, strokes(DrawingArrowheadStyle::None) + 1);
}
