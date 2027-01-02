// SPDX-License-Identifier: GPL-2.0-only
//! The lists above the table: what a column can show, and what the columns show now (#4429).

use super::columns::ColumnKey;
use super::{OpenTable, TableTab};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use imgui::Ui;

const LIST_SIZE: [f32; 2] = [290., 150.];
const TRANSFER_SIZE: [f32; 2] = [96., 150.];
const TRANSFER_BUTTON: [f32; 2] = [88., 0.];
/// The host gives no property when it cannot store one for each member.
pub(super) const NO_PROPERTIES: &str = "The document properties are not available.";
/// Parameters that belong to no feature are in this group.
const NO_FEATURE: (u64, &str) = (0, "Part Parameters");
const TABS: [(TableTab, &str, &str); 3] = [
    (TableTab::Parameters, "Parameters", "Chosen Parameters"),
    (TableTab::Properties, "Properties", "Chosen Properties"),
    (TableTab::Suppression, "Suppression", "Chosen Features"),
];

impl TableTab {
    fn has(self, column: &ColumnKey) -> bool {
        match column {
            ColumnKey::Parameter(_) => self == Self::Parameters,
            ColumnKey::Property { .. } => self == Self::Properties,
            ColumnKey::Suppression(_) => self == Self::Suppression,
        }
    }
}

impl OpenTable {
    pub(super) fn panes(&mut self, ui: &Ui) {
        self.tabs(ui);
        ui.separator();
        ui.child_window("##table-available")
            .size(LIST_SIZE)
            .border(true)
            .build(|| self.available_list(ui));
        ui.same_line();
        ui.child_window("##table-transfer")
            .size(TRANSFER_SIZE)
            .build(|| self.transfer_buttons(ui));
        ui.same_line();
        ui.child_window("##table-chosen")
            .size(LIST_SIZE)
            .border(true)
            .build(|| self.chosen_list(ui));
    }

    fn tabs(&mut self, ui: &Ui) {
        for (index, (tab, label, _)) in TABS.into_iter().enumerate() {
            if index > 0 {
                ui.same_line();
            }
            if ui.small_toggle_button(label, self.tab == tab) && self.tab != tab {
                self.tab = tab;
                (self.available, self.chosen) = (None, None);
            }
        }
    }

    fn available_list(&mut self, ui: &Ui) {
        match self.tab {
            TableTab::Properties => self.property_choices(ui),
            TableTab::Suppression => self.feature_choices(ui),
            TableTab::Parameters => self.parameter_choices(ui),
        }
    }

    fn property_choices(&mut self, ui: &Ui) {
        if self
            .draft
            .table
            .available_properties
            .iter()
            .flatten()
            .count()
            == 0
        {
            return ui.muted_text(NO_PROPERTIES);
        }
        ui.plain_text("Summary");
        let chosen = self.draft.columns();
        let choices = self.draft.table.available_properties.iter().flatten();
        let keys = choices.map(|choice| ColumnKey::property(&choice.property));
        for key in keys.filter(|key| !chosen.contains(key)).collect::<Vec<_>>() {
            self.choice(ui, &key, "");
        }
    }

    fn feature_choices(&mut self, ui: &Ui) {
        let features = self.draft.table.available_features.iter().flatten();
        let ids: Vec<u64> = features.map(|feature| feature.id).collect();
        if ids.is_empty() {
            ui.muted_text("The part has no features");
        }
        for id in ids {
            let key = ColumnKey::Suppression(id);
            let shown = self.draft.cell(&self.draft.active_row(), &key);
            self.choice(ui, &key, &shown);
        }
    }

    /// Each feature has its parameters below it, with the values of the active member.
    fn parameter_choices(&mut self, ui: &Ui) {
        let features = self.draft.table.available_features.iter().flatten();
        let mut groups: Vec<(u64, String)> = features.map(|it| (it.id, it.name.clone())).collect();
        groups.push((NO_FEATURE.0, NO_FEATURE.1.to_owned()));
        let known: Vec<u64> = groups.iter().map(|group| group.0).collect();
        for (feature, name) in groups {
            let parameters = self.draft.table.available_parameters.iter().flatten();
            let is_in_group = |id: u64| match feature {
                0 => id == 0 || !known.contains(&id),
                feature => id == feature,
            };
            let own = parameters.filter(|it| is_in_group(it.feature_id));
            let own: Vec<u64> = own.map(|it| it.id).collect();
            if !own.is_empty() {
                self.parameter_group(ui, (feature, &name), &own);
            }
        }
    }

    fn parameter_group(&mut self, ui: &Ui, (feature, name): (u64, &str), parameters: &[u64]) {
        let node = ui.tree_node_config(format!("{name}##table-feature-{feature}"));
        let node = node.default_open(true).push();
        crate::accessibility::record_tree_item(ui, name, true);
        let Some(_node) = node else {
            return;
        };
        for id in parameters {
            let key = ColumnKey::Parameter(*id);
            let value = self.draft.cell(&self.draft.active_row(), &key);
            self.choice(ui, &key, &value);
        }
    }

    /// A row of the list; its value is the one of the active member.
    fn choice(&mut self, ui: &Ui, key: &ColumnKey, value: &str) {
        let name = key.title(&self.draft.table);
        let is_selected = self.available.as_ref() == Some(key);
        let gap = if value.is_empty() { "" } else { "   " };
        let row = ui.choice_row_config(format!("{name}{gap}{value}###available-{key:?}"));
        if row.selected(is_selected).build() {
            self.available = Some(key.clone());
        }
        if !value.is_empty() {
            record_last_value(ui, Role::ListItem, &name, value, true);
        }
    }

    fn transfer_buttons(&mut self, ui: &Ui) {
        let columns = self.draft.columns();
        let new = self.available.clone().filter(|key| !columns.contains(key));
        if gated_button(ui, "Add >>", TRANSFER_BUTTON, new.is_some())
            && let Some(key) = new
        {
            self.draft.add_column(&key);
            self.available = None;
        }
        let is_chosen = self.chosen.is_some();
        if gated_button(ui, "<< Remove", TRANSFER_BUTTON, is_chosen)
            && let Some(key) = self.chosen.take()
        {
            self.draft.remove_column(&key);
        }
    }

    fn chosen_list(&mut self, ui: &Ui) {
        let tab = TABS.into_iter().find(|tab| tab.0 == self.tab);
        ui.plain_text(tab.map_or("", |tab| tab.2));
        let columns = self.draft.columns().into_iter();
        for key in columns.filter(|key| self.tab.has(key)) {
            let name = key.title(&self.draft.table);
            let row = ui.choice_row_config(format!("Chosen: {name}###chosen-{key:?}"));
            if row.selected(self.chosen.as_ref() == Some(&key)).build() {
                self.chosen = Some(key);
            }
        }
    }
}

/// A button that a screen reader also knows as not available.
pub(super) fn gated_button(ui: &Ui, label: &str, size: [f32; 2], enabled: bool) -> bool {
    let pressed = {
        let _disabled = ui.begin_disabled(!enabled);
        crate::widget_abi::button(ui, label, size)
    };
    crate::accessibility::record_last_item(ui, Role::Button, label, enabled);
    pressed && enabled
}
