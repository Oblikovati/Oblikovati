// SPDX-License-Identifier: GPL-2.0-only
//! The menu that creates an appearance of each kind; the editor can also copy its appearance.

use super::types::GuiAppearanceAction as Ask;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const MENU: &str = "##create-appearance";
const GENERIC: &str = "Generic";

pub(super) fn draw(
    ui: &Ui,
    button: &str,
    kinds: &[String],
    can_duplicate: bool,
    asked: &mut Vec<Ask>,
) {
    if ui.push_button(button) {
        ui.open_popup(MENU);
    }
    let Some(_menu) = ui.popup_menu(MENU) else {
        return;
    };
    draw_creation_rows(ui, kinds, can_duplicate, asked);
}

fn draw_creation_rows(ui: &Ui, kinds: &[String], can_duplicate: bool, asked: &mut Vec<Ask>) {
    if ui.menu_row("New Generic Appearance") {
        asked.push(Ask::Create(GENERIC.into()));
    }
    ui.separator();
    for kind in kinds.iter().filter(|kind| *kind != GENERIC) {
        if ui.menu_row(kind) {
            asked.push(Ask::Create(kind.clone()));
        }
    }
    if can_duplicate {
        ui.separator();
        duplicate_rows(ui, None, asked);
    }
}

/// Copy the appearance `id`, or the open one without an identity.
pub(super) fn duplicate_rows(ui: &Ui, id: Option<&str>, asked: &mut Vec<Ask>) {
    for (label, as_generic) in [("Duplicate", false), ("Duplicate as Generic", true)] {
        if ui.menu_row(label) {
            let id = id.map(str::to_owned);
            asked.push(Ask::Duplicate { id, as_generic });
        }
    }
}
