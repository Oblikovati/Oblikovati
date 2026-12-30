// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/text-note/text-note.feature` (#4434).

mod format_steps;
mod property_steps;
mod steps;

use super::text_ui::{FORMAT_TEXT, write_text};
use crate::{
    steps::{
        drawing::{
            helpers::{
                click_until_widget, open_ribbon_tab, refresh_drawing_state, sheet_mm_to_screen,
            },
            view_ui::click_button_of,
        },
        expect,
        shell::shared::tap_live_key,
    },
    world::BddWorld,
};

/// A free place of the sheet that the window does not cover.
const NOTE_MM: [f64; 2] = [230.0, 235.0];
pub(super) const PROMPT: &str = "Select a location";

fn start_text(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    let clicked = world.click_widget_with_role("Text", "button");
    clicked.unwrap_or_else(|cause| panic!("ribbon command Text: {cause}"));
    expect::status(world, &[PROMPT]);
}

fn open_new_note(world: &mut BddWorld) {
    start_text(world);
    let place = sheet_mm_to_screen(world, NOTE_MM);
    click_until_widget(world, place, FORMAT_TEXT);
}

fn accept(world: &mut BddWorld) {
    click_button_of(world, FORMAT_TEXT, "OK");
    expect::panel_open(world, &[FORMAT_TEXT], false);
}

fn place_note(world: &mut BddWorld, text: &str) {
    open_new_note(world);
    write_text(world, text);
    accept(world);
    tap_live_key(world, "Escape");
    refresh_drawing_state(world);
}
