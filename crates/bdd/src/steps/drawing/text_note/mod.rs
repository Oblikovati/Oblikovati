// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/text-note/text-note.feature`.

mod property_steps;
mod steps;

use crate::{
    steps::drawing::{
        canvas_coords::dismiss_widget_with_escape,
        helpers::{
            assert_widget_absent, click_widget_live, ensure_drawing_document, list_annotations,
            open_ribbon_tab, refresh_drawing_state, wait_for_widget,
        },
        helpers::{click_until_widget, sheet_mm_to_screen},
    },
    world::BddWorld,
};

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";
pub(super) const SHEET_NOTE_MM: [f64; 2] = [150.0, 150.0];

pub(super) fn text_note_count(world: &BddWorld) -> usize {
    list_annotations(world)
        .into_iter()
        .filter(|a| a.kind == "textNote")
        .count()
}

pub(super) fn start_text_note_ribbon(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "Text");
    let _ = wait_for_widget(world, "Specify a location or two corners");
}

pub(super) fn open_format_text_live(world: &mut BddWorld) {
    start_text_note_ribbon(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, SHEET_NOTE_MM),
        FORMAT_TEXT_DIALOG,
    );
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

pub(super) fn place_text_note_live(world: &mut BddWorld, text: &str) {
    open_format_text_live(world);
    let _ = click_widget_live(world, "Format Text Body");
    world.type_text(text).expect("type text note body");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    dismiss_widget_with_escape(world, "status bar", "Specify a location or two corners");
    assert_widget_absent(world, "Specify a location or two corners");
    refresh_drawing_state(world);
}
