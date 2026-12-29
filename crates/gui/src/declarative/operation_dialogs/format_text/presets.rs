// SPDX-License-Identifier: GPL-2.0-only
//! The list of presets, the field for a name, and the menu with the settings (#4429).

use super::GuiTextEdit;
use super::sketch_controls::{
    GuiNewTextPreset as NewText, GuiSketchTextChoice as Choice, GuiTextPresetOrder as Order,
    GuiTextPresets, LAST_USED, NO_PRESET,
};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const SETTINGS_MENU: &str = "##text-preset-settings";
const LIST_WIDTH: f32 = 170.;
/// A name from the content must fit into the list.
const LONGEST_PROPOSAL: usize = 24;

/// The name that the user types in the place of the list.
struct PresetNaming {
    /// The choice that takes the name.
    choice: &'static str,
    name: String,
    takes_focus: bool,
}

#[derive(Default)]
pub(super) struct PresetUi {
    naming: Option<PresetNaming>,
}

impl PresetUi {
    /// Stop to type a name; `false` when there was no name.
    pub(super) fn cancel_name(&mut self) -> bool {
        self.naming.take().is_some()
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        presets: &GuiTextPresets,
        content: &str,
    ) -> Option<GuiTextEdit> {
        ui.set_next_item_width(LIST_WIDTH);
        let chosen = match self.naming.is_some() {
            true => self.name_field(ui),
            false => preset_list(ui, presets),
        };
        ui.same_line();
        self.buttons(ui, content);
        if presets.is_last_used {
            ui.same_line();
            ui.muted_text(LAST_USED);
        }
        chosen.or_else(|| self.settings(ui, presets))
    }

    fn buttons(&mut self, ui: &Ui, content: &str) {
        if ui.sign_button("+##new-preset", "New Preset", [0.; 2]) {
            self.start(Choice::NEW_PRESET, proposed_name(content));
        }
        ui.same_line();
        if ui.push_button("Preset Settings") {
            ui.open_popup(SETTINGS_MENU);
        }
    }

    fn start(&mut self, choice: &'static str, name: String) {
        self.naming = Some(PresetNaming {
            choice,
            name,
            takes_focus: true,
        });
    }

    fn name_field(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let naming = self.naming.as_mut()?;
        if std::mem::take(&mut naming.takes_focus) {
            ui.set_keyboard_focus_here();
        }
        naming.name.reserve(super::value_field::FIELD_ROOM);
        let field = ui.input_text("##preset-name", &mut naming.name);
        let entered = field.auto_select_all(true).enter_returns_true(true).build();
        ui.tell_field("Preset Name", &naming.name);
        let name = naming.name.trim().to_owned();
        if !entered || name.is_empty() {
            return None;
        }
        let choice = naming.choice;
        self.naming = None;
        Some(GuiTextEdit::Choose(choice, name))
    }

    fn settings(&mut self, ui: &Ui, presets: &GuiTextPresets) -> Option<GuiTextEdit> {
        let _menu = ui.popup_menu(SETTINGS_MENU)?;
        let edit = self.changes(ui, presets);
        ui.separator();
        let edit = edit.or(order_rows(ui, presets));
        ui.separator();
        edit.or(new_text_rows(ui, presets))
    }

    fn changes(&mut self, ui: &Ui, presets: &GuiTextPresets) -> Option<GuiTextEdit> {
        let has_preset = !presets.selected.is_empty();
        let row = |label| ui.menu_row_config(label).enabled(has_preset).build();
        let is_saved = row("Save Current");
        if row("Rename Current") {
            self.start(Choice::RENAME_PRESET, presets.selected.clone());
        }
        let is_deleted = row("Delete Current");
        let edit = |choice| GuiTextEdit::Choose(choice, String::new());
        let saved = is_saved.then(|| edit(Choice::SAVE_PRESET));
        saved.or(is_deleted.then(|| edit(Choice::DELETE_PRESET)))
    }
}

fn proposed_name(content: &str) -> String {
    let first = content.lines().map(str::trim).find(|line| !line.is_empty());
    let name = first.unwrap_or("Preset");
    name.chars().take(LONGEST_PROPOSAL).collect()
}

fn preset_list(ui: &Ui, presets: &GuiTextPresets) -> Option<GuiTextEdit> {
    let flags = imgui::ComboBoxFlags::HEIGHT_LARGEST;
    let list = ui.drop_list("##preset", presets.shown()).name("Preset");
    let _list = list.flags(flags).open()?;
    let rows = [NO_PRESET, LAST_USED].into_iter().chain(presets.in_order());
    let current = match presets.selected.as_str() {
        "" => NO_PRESET,
        name => name,
    };
    choose_row(rows, |row| {
        ui.choice_row_config(row).selected(row == current).build()
    })
    .map(|row| GuiTextEdit::Choose(Choice::PRESET, row))
}

fn choose_row<'a>(
    rows: impl Iterator<Item = &'a str>,
    draw: impl Fn(&str) -> bool,
) -> Option<String> {
    let clicked: Vec<&str> = rows.filter(|row| draw(row)).collect();
    clicked.first().map(|row| (*row).to_owned())
}

fn order_rows(ui: &Ui, presets: &GuiTextPresets) -> Option<GuiTextEdit> {
    let rows = [
        ("Recently Used", presets.order == Order::RecentlyUsed),
        ("Name", presets.order == Order::Name),
    ];
    marked_rows(ui, rows, true).map(|row| GuiTextEdit::Choose(Choice::PRESET_ORDER, row))
}

fn new_text_rows(ui: &Ui, presets: &GuiTextPresets) -> Option<GuiTextEdit> {
    let start = &presets.new_text;
    let current = matches!(start, NewText::Named(name) if *name == presets.selected);
    let fixed = [
        (NO_PRESET, *start == NewText::NoPreset),
        (LAST_USED, *start == NewText::LastUsed),
    ];
    let row = marked_rows(ui, fixed, true);
    let has_preset = !presets.selected.is_empty();
    let row = row.or(marked_rows(
        ui,
        [("Use Current Preset", current)],
        has_preset,
    ));
    row.map(|row| GuiTextEdit::Choose(Choice::NEW_TEXT_PRESET, row))
}

fn marked_rows<const N: usize>(ui: &Ui, rows: [(&str, bool); N], enabled: bool) -> Option<String> {
    let mark = |label: &str| rows.iter().any(|(row, on)| *row == label && *on);
    choose_row(rows.iter().map(|(label, _)| *label), |label| {
        let row = ui.menu_row_config(label).selected(mark(label));
        row.enabled(enabled).build()
    })
}
