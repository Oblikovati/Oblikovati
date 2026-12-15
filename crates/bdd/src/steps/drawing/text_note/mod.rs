// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/text-note/text-note.feature`.

mod property_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_drawing_document, get_kv, record_wire, refresh_drawing_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddDrawingNoteArgs, DeleteAnnotationArgs};

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";

pub(super) fn place_text_note_wire(world: &mut BddWorld, text: &str) -> String {
    ensure_drawing_document(world);
    let seq = world
        .drawing
        .counters
        .get("text_note.seq")
        .copied()
        .unwrap_or(0)
        + 1;
    world.drawing.counters.insert("text_note.seq".into(), seq);
    let name = format!("TextNote{seq}");
    record_wire(world, "drawingAnnotations.addNote");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            name: name.clone(),
            xmm: 150.0,
            ymm: 150.0,
            text: text.into(),
            leader_xmm: 0.0,
            leader_ymm: 0.0,
        });
    refresh_drawing_state(world);
    let count = world
        .drawing
        .counters
        .get("text_note.count")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .drawing
        .counters
        .insert("text_note.count".into(), count);
    set_kv(world, "text_note.name", &name);
    set_kv(world, "text_note.text", text);
    set_kv(world, "text_note.rotation_deg", "0");
    world.drawing.selected_entity = Some(name.clone());
    name
}

pub(super) fn update_text_note_wire(world: &mut BddWorld, new_text: &str) {
    let name = get_kv(world, "text_note.name")
        .unwrap_or("TextNote1")
        .to_string();
    record_wire(world, "drawingAnnotations.delete");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .delete(&DeleteAnnotationArgs { name: name.clone() });
    record_wire(world, "drawingAnnotations.addNote");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            name,
            xmm: 150.0,
            ymm: 150.0,
            text: new_text.into(),
            leader_xmm: 0.0,
            leader_ymm: 0.0,
        });
    refresh_drawing_state(world);
    set_kv(world, "text_note.text", new_text);
}

pub(super) fn text_note_count(world: &BddWorld) -> usize {
    world
        .drawing
        .counters
        .get("text_note.count")
        .copied()
        .unwrap_or(0)
}

pub(super) fn open_format_text_editor(world: &mut BddWorld, initial: &str) {
    ensure_drawing_document(world);
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "text_note.format_open", true);
    set_kv(world, "text_note.draft", initial);
}
