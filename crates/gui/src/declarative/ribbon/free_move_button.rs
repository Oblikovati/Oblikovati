// SPDX-License-Identifier: GPL-2.0-only
//! The Free Move button of the Assemble ribbon: it stays lit while the command is active, and its
//! tooltip gives the shortcut (#4433).

use crate::accessible_controls::AccessibleControls;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{GuiAccessibleRole, GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};
use oblikovati_command_core::Keymap;

const COMMAND: &str = "Assembly.FreeMove";
const NAME: &str = "Free Move";
const HELP: &str = "Moves a component without its constraints. An elastic band shows each \
                    relationship dependency during the move.";

pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
) -> Option<GuiShellAction> {
    let active = state.free_move_active;
    let lit = ui.style_color(StyleColor::ButtonActive);
    let highlight = active.then(|| ui.push_style_color(StyleColor::Button, lit));
    let pressed = icons.button(ui, NAME, IconGlyph::FreeMove, size);
    drop(highlight);
    let role = GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, NAME, true, Some(active));
    if ui.is_item_hovered() {
        draw_tooltip(ui, state);
    }
    pressed.then_some(GuiShellAction::Command(COMMAND))
}

fn draw_tooltip(ui: &Ui, state: &GuiCommandState) {
    ui.tooltip(|| {
        ui.plain_text(title(state));
        ui.plain_text(HELP);
    });
}

fn title(state: &GuiCommandState) -> String {
    let rows = state.keymap.as_ref().map(|keymap| keymap.catalog());
    let id = Keymap::action_of(COMMAND);
    let row = rows.into_iter().flatten().find(|row| row.action_id == id);
    match row.filter(|row| !row.chord.is_empty()) {
        Some(row) => format!("{NAME} ({})", typed_key(&row.chord)),
        None => NAME.to_owned(),
    }
}

/// Shift with a letter types the capital letter, thus the tooltip shows the letter only.
fn typed_key(chord: &str) -> &str {
    match chord.strip_prefix("Shift+") {
        Some(key) if key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() => key,
        _ => chord,
    }
}
