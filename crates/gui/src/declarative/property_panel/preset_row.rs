// SPDX-License-Identifier: GPL-2.0-only
//! The row of presets above the fields of a feature panel, with its menu (#4401).

use super::{PropertyPanelEvent, inputs::enter_pressed};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::panel_presets::{FirstSettings, PresetAction, PresetOrder, PresetRow};
use imgui::Ui;

const MENU: &str = "##preset-settings";
const ADVANCED: &str = "##panel-advanced";

/// The row that the host gave, and the name that the user types now.
#[derive(Default)]
pub(super) struct PresetControls {
    row: Option<PresetRow>,
    new_name: Option<String>,
    /// The field of the name just opened, and it must take the keyboard.
    takes_keys: bool,
}

impl super::GenericPropertyPanel {
    /// Show the presets of the command in the open panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::declarative::panel_presets::PresetRow;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Create.Extrude", "Extrude"));
    /// panel.offer_presets(PresetRow::default());
    /// assert!(panel.is_open());
    /// ```
    pub fn offer_presets(&mut self, row: PresetRow) {
        self.presets.row = Some(row);
    }
}

impl PresetControls {
    /// The menu of the panel itself; it brings a hidden row back and toggles single-Enter commit.
    pub(super) fn draw_advanced_menu(
        &self,
        ui: &Ui,
        disable_single_enter: &mut bool,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        let Some(row) = &self.row else {
            return;
        };
        ui.same_line();
        if ui.small_sign_button("=##panel-advanced-button", "Advanced Settings") {
            ui.open_popup(ADVANCED);
        }
        if let Some(_popup) = ui.popup_menu(ADVANCED) {
            draw_advanced_items(ui, row.is_hidden, disable_single_enter, events);
        }
    }

    /// `command` is the name of the feature in the title of the panel.
    pub(super) fn draw(&mut self, ui: &Ui, command: &str, events: &mut Vec<PropertyPanelEvent>) {
        if self.row.as_ref().is_none_or(|row| row.is_hidden) {
            return;
        }
        if self.draw_rename_input(ui, events) {
            return;
        }
        let Some(row) = &self.row else {
            return;
        };
        draw_preset_toolbar(ui, row, events);
        if let Some(_popup) = ui.popup_menu(MENU)
            && draw_menu(ui, row, command, events)
        {
            self.new_name.clone_from(&row.current);
            self.takes_keys = true;
        }
    }

    fn draw_rename_input(&mut self, ui: &Ui, events: &mut Vec<PropertyPanelEvent>) -> bool {
        let Some(name) = &mut self.new_name else {
            return false;
        };
        if std::mem::take(&mut self.takes_keys) {
            ui.set_keyboard_focus_here();
        }
        if draw_name_field(ui, name, events) {
            self.new_name = None;
        }
        true
    }
}

fn draw_advanced_items(
    ui: &Ui,
    is_hidden: bool,
    disable_single_enter: &mut bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if ui
        .menu_row_config("Hide Presets")
        .selected(is_hidden)
        .build()
    {
        push(events, PresetAction::Hide(!is_hidden));
    }
    let finish = ui
        .menu_row_config("Single ENTER to finish command")
        .selected(!*disable_single_enter);
    if finish.build() {
        *disable_single_enter = !*disable_single_enter;
    }
}

fn draw_preset_toolbar(ui: &Ui, row: &PresetRow, events: &mut Vec<PropertyPanelEvent>) {
    draw_list(ui, row, events);
    ui.same_line();
    if ui.small_sign_button("+##preset-add", "Add Preset") {
        push(events, PresetAction::SaveNew);
    }
    ui.same_line();
    if ui.small_sign_button("...##preset-menu", "Preset Settings") {
        ui.open_popup(MENU);
    }
}

fn push(events: &mut Vec<PropertyPanelEvent>, action: PresetAction) {
    events.push(PropertyPanelEvent::Preset(action));
}

fn draw_list(ui: &Ui, row: &PresetRow, events: &mut Vec<PropertyPanelEvent>) {
    let none = std::iter::once(PresetRow::NO_PRESET.to_owned());
    let options: Vec<_> = none.chain(row.names.iter().cloned()).collect();
    let current = row.current.as_ref();
    let at = options.iter().position(|name| Some(name) == current);
    let mut chosen = at.unwrap_or(0);
    ui.set_next_item_width(160.);
    let list = ui
        .drop_list("##preset-list", &options[chosen])
        .name("Preset");
    if list.choose(&mut chosen, &options) {
        let name = options[chosen..].first().filter(|_| chosen > 0);
        push(events, PresetAction::Select(name.cloned()));
    }
}

/// A new name for the preset; true when the user finished the input.
fn draw_name_field(ui: &Ui, name: &mut String, events: &mut Vec<PropertyPanelEvent>) -> bool {
    ui.set_next_item_width(160.);
    let field = ui.input_text("Preset Name##preset-name", name);
    field.auto_select_all(true).build();
    crate::accessibility::record_input(ui, "Preset Name", name, true);
    if enter_pressed(ui) {
        push(events, PresetAction::Rename(name.clone()));
        return true;
    }
    ui.is_item_deactivated()
}

/// True when the user wants to type a new name.
fn draw_menu(
    ui: &Ui,
    row: &PresetRow,
    command: &str,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let renames = draw_preset_actions(ui, row.current.is_some(), events);
    ui.separator();
    draw_orders(ui, row, events);
    ui.separator();
    ui.muted_text(format!("New {command} Default"));
    draw_first_settings(ui, row, events);
    renames
}

fn draw_preset_actions(ui: &Ui, has_current: bool, events: &mut Vec<PropertyPanelEvent>) -> bool {
    let action = |name: &str| ui.menu_row_config(name).enabled(has_current).build();
    if action("Save Current Preset") {
        push(events, PresetAction::SaveCurrent);
    }
    let renames = action("Rename Current Preset");
    if action("Delete Current Preset") {
        push(events, PresetAction::DeleteCurrent);
    }
    renames
}

fn draw_orders(ui: &Ui, row: &PresetRow, events: &mut Vec<PropertyPanelEvent>) {
    ui.muted_text("Sort Order");
    for (order, name) in PresetOrder::ALL {
        let entry = ui.menu_row_config(name).selected(row.order == order);
        if entry.build() {
            push(events, PresetAction::Sort(order));
        }
    }
}

fn draw_first_settings(ui: &Ui, row: &PresetRow, events: &mut Vec<PropertyPanelEvent>) {
    for (first, name) in FirstSettings::ALL {
        let is_usable = row.current.is_some() || first != FirstSettings::CurrentPreset;
        let is_chosen = row.first_settings == first;
        let entry = ui.menu_row_config(name).selected(is_chosen);
        if entry.enabled(is_usable).build() {
            push(events, PresetAction::StartWith(first));
        }
    }
}
