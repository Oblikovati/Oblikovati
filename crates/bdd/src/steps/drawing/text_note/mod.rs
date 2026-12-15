// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/text-note/text-note.feature`.

mod property_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        click_widget_live, ensure_drawing_document, list_annotations, record_wire,
        refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddDrawingNoteArgs;

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";
pub(super) const SHEET_NOTE_POS: [i16; 2] = [500, 320];

pub(super) fn place_text_note_wire(world: &mut BddWorld, text: &str) -> String {
    ensure_drawing_document(world);
    let seq = list_annotations(world).len() + 1;
    let name = format!("TextNote{seq}");
    record_wire(world, "drawingAnnotations.addNote");
    world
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
        })
        .expect("drawingAnnotations.addNote should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.clone());
    name
}

pub(super) fn start_text_note_ribbon(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "Annotate");
    let _ = click_widget_live(world, "Text");
}

pub(super) fn open_format_text_live(world: &mut BddWorld) {
    start_text_note_ribbon(world);
    world
        .click_at(SHEET_NOTE_POS)
        .expect("click sheet location to open Format Text");
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}
