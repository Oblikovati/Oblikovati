// SPDX-License-Identifier: GPL-2.0-only
//! Dear ImGui controls that also tell screen readers and UI tests what they show (#4308).
//!
//! A raw `Ui` control draws only pixels: nothing outside the window knows its name or state.

use crate::GuiAccessibleRole as Role;
use crate::accessibility::{record_last_item, record_last_item_checked};
use imgui::{SelectableFlags, TabItemToken, Ui};

/// The accessible twins of the raw `Ui` controls; the source guard refuses the raw ones.
pub(crate) trait AccessibleControls {
    /// Example: `if ui.menu_row("Close") { … }`.
    fn menu_row(&self, label: impl AsRef<str>) -> bool;
    /// Example: `ui.menu_row_config("Save").shortcut("Ctrl+S").build()`.
    fn menu_row_config(&self, label: impl AsRef<str>) -> MenuRow<'_>;
    /// Example: `ui.check_row("Status Bar", &mut shown)`.
    fn check_row(&self, label: impl AsRef<str>, value: &mut bool) -> bool;
    /// Example: `ui.radio_row("Automatic", chosen)`.
    fn radio_row(&self, label: impl AsRef<str>, active: bool) -> bool;
    /// Example: `ui.choice_row("Metric")`.
    fn choice_row(&self, label: impl AsRef<str>) -> bool;
    /// Example: `ui.choice_row_config("Metric").selected(true).build()`.
    fn choice_row_config(&self, label: impl AsRef<str>) -> ChoiceRow<'_>;
    /// Example: `if let Some(_page) = ui.page_tab("General") { … }`.
    fn page_tab(&self, label: impl AsRef<str>) -> Option<TabItemToken<'_>>;
    /// Example: `ui.plain_text("Size: 12 bytes")`.
    fn plain_text(&self, text: impl AsRef<str>);
    /// Example: `ui.plain_text_wrapped("Save changes to Part1?")`.
    fn plain_text_wrapped(&self, text: impl AsRef<str>);
}

impl AccessibleControls for Ui {
    fn menu_row(&self, label: impl AsRef<str>) -> bool {
        self.menu_row_config(label).build()
    }

    fn menu_row_config(&self, label: impl AsRef<str>) -> MenuRow<'_> {
        MenuRow {
            ui: self,
            label: label.as_ref().to_owned(),
            shortcut: None,
            selected: None,
            enabled: true,
        }
    }

    fn check_row(&self, label: impl AsRef<str>, value: &mut bool) -> bool {
        let label = label.as_ref();
        let changed = self.checkbox(label, value);
        record_last_item_checked(self, Role::CheckBox, label, true, Some(*value));
        changed
    }

    fn radio_row(&self, label: impl AsRef<str>, active: bool) -> bool {
        let label = label.as_ref();
        let clicked = self.radio_button_bool(label, active);
        let chosen = Some(active || clicked);
        record_last_item_checked(self, Role::RadioButton, label, true, chosen);
        clicked
    }

    fn choice_row(&self, label: impl AsRef<str>) -> bool {
        self.choice_row_config(label).build()
    }

    fn choice_row_config(&self, label: impl AsRef<str>) -> ChoiceRow<'_> {
        ChoiceRow {
            ui: self,
            label: label.as_ref().to_owned(),
            selected: None,
            flags: SelectableFlags::empty(),
            size: [0., 0.],
        }
    }

    fn page_tab(&self, label: impl AsRef<str>) -> Option<TabItemToken<'_>> {
        let label = label.as_ref();
        let page = self.tab_item(label);
        record_last_item_checked(self, Role::Tab, label, true, Some(page.is_some()));
        page
    }

    fn plain_text(&self, text: impl AsRef<str>) {
        self.text(text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }

    fn plain_text_wrapped(&self, text: impl AsRef<str>) {
        self.text_wrapped(text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }
}

/// One menu row with its shortcut text, check mark, and enabled state.
#[must_use]
pub(crate) struct MenuRow<'ui> {
    ui: &'ui Ui,
    label: String,
    shortcut: Option<String>,
    /// `None` for a command; a row with a check mark tells its state.
    selected: Option<bool>,
    enabled: bool,
}

impl MenuRow<'_> {
    pub(crate) fn shortcut(mut self, shortcut: impl AsRef<str>) -> Self {
        self.shortcut = Some(shortcut.as_ref().to_owned());
        self
    }

    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub(crate) fn build(self) -> bool {
        let row = self.ui.menu_item_config(&self.label).enabled(self.enabled);
        let row = row.selected(self.selected.unwrap_or(false));
        let clicked = match &self.shortcut {
            Some(shortcut) => row.shortcut(shortcut).build(),
            None => row.build(),
        };
        self.record();
        clicked
    }

    pub(crate) fn build_with_ref(self, selected: &mut bool) -> bool {
        let clicked = self.selected(*selected).build();
        *selected ^= clicked;
        clicked
    }

    fn record(&self) {
        let (ui, enabled) = (self.ui, self.enabled);
        record_last_item_checked(ui, Role::ListItem, &self.label, enabled, self.selected);
        if let Some(shortcut) = &self.shortcut {
            // The row shows the keys at its right end as text of their own.
            record_last_item(ui, Role::StaticText, shortcut, enabled);
        }
    }
}

/// One row of a list from which a person chooses.
#[must_use]
pub(crate) struct ChoiceRow<'ui> {
    ui: &'ui Ui,
    label: String,
    selected: Option<bool>,
    flags: SelectableFlags,
    size: [f32; 2],
}

impl ChoiceRow<'_> {
    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Replaces the flags, as the raw control does; set `disabled` after it.
    pub(crate) fn flags(mut self, flags: SelectableFlags) -> Self {
        self.flags = flags;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.flags.set(SelectableFlags::DISABLED, disabled);
        self
    }

    pub(crate) fn size(mut self, size: [f32; 2]) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn build(self) -> bool {
        let row = self.ui.selectable_config(&self.label).flags(self.flags);
        let chosen = self.selected.unwrap_or(false);
        let clicked = row.selected(chosen).size(self.size).build();
        let enabled = !self.flags.contains(SelectableFlags::DISABLED);
        record_last_item_checked(self.ui, Role::ListItem, &self.label, enabled, self.selected);
        clicked
    }
}

#[cfg(test)]
#[path = "accessible_controls_tests.rs"]
mod tests;
