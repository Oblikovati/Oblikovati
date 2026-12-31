// SPDX-License-Identifier: GPL-2.0-only
//! Dear ImGui controls that also tell screen readers and UI tests what they show (#4308).
//!
//! A raw `Ui` control draws only pixels: nothing outside the window knows its name or state.

use crate::GuiAccessibleRole as Role;
use crate::accessibility::{record_input, record_last_item, record_last_item_checked};
use crate::declarative::accessible_values::{
    ShownValue, record_last_value, record_menu, record_modal, record_tip, record_value,
    record_value_checked,
};
use crate::widget_abi::window_draw_clip;
use imgui::{
    ComboBoxFlags, ComboBoxToken, MenuToken, PopupToken, SelectableFlags, TabItemToken, Ui,
};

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
    /// Text of low contrast, such as a hint; example: `ui.muted_text("No results")`.
    fn muted_text(&self, text: impl AsRef<str>);
    /// Example: `ui.colored_text(crate::theme::error_accent(ui), cause)`.
    fn colored_text(&self, color: [f32; 4], text: impl AsRef<str>);
    /// A dialog that stops the rest of the window; example: `let _dialog = ui.modal_dialog("Save As")?;`.
    fn modal_dialog(&self, title: &str) -> Option<PopupToken<'_>>;
    /// A menu at the pointer after `open_popup(id)`; example: `let _menu = ui.popup_menu("##row")?;`.
    fn popup_menu(&self, id: impl AsRef<str>) -> Option<PopupToken<'_>>;
    /// The menu of a right-click on the last item; example: `let _menu = ui.item_menu(None)?;`.
    fn item_menu(&self, id: Option<&str>) -> Option<PopupToken<'_>>;
    /// The text beside the pointer; example: `ui.tip_text("Finish the sketch")`.
    fn tip_text(&self, text: impl AsRef<str>);
    /// A menu row that opens more rows; example: `if let Some(_rows) = ui.sub_menu("Size") { … }`.
    fn sub_menu(&self, label: impl AsRef<str>) -> Option<MenuToken<'_>>;
    /// A menu row that can be unavailable; example: `ui.sub_menu_enabled("Save As", has_document)`.
    fn sub_menu_enabled(&self, label: impl AsRef<str>, enabled: bool) -> Option<MenuToken<'_>>;
    /// A menu-bar tab that stays checked while its overlay is open; example: `ui.menu_tab("File")`.
    fn menu_tab(&self, label: impl AsRef<str>) -> Option<MenuToken<'_>>;
    /// Example: `ui.plain_text_wrapped("Save changes to Part1?")`.
    fn plain_text_wrapped(&self, text: impl AsRef<str>);
    /// A bulleted line of text; example: `ui.bullet_line("d0 = 10 mm")`.
    fn bullet_line(&self, text: impl AsRef<str>);
    /// A collapsible section header; example: `ui.section_header("Parameter Groups", flags)`.
    fn section_header(&self, label: impl AsRef<str>, flags: imgui::TreeNodeFlags) -> bool;
    /// Example: `if ui.push_button("OK") { … }`.
    fn push_button(&self, label: impl AsRef<str>) -> bool;
    /// A button without frame padding; example: `ui.small_push_button("Clear")`.
    fn small_push_button(&self, label: impl AsRef<str>) -> bool;
    /// A button that shows a sign; example: `ui.sign_button("×##clear", "Clear search", [0.; 2])`.
    fn sign_button(&self, label: impl AsRef<str>, name: &str, size: [f32; 2]) -> bool;
    /// A sign button without frame padding; example: `ui.small_sign_button("x##close", "Close")`.
    fn small_sign_button(&self, label: impl AsRef<str>, name: &str) -> bool;
    /// A small button that stays pressed; example: `ui.small_toggle_button("Pin##area", pinned)`.
    fn small_toggle_button(&self, label: impl AsRef<str>, on: bool) -> bool;
    /// Example: `if let Some(_rows) = ui.drop_list("Environment", "Part").open() { … }`.
    fn drop_list(&self, label: impl AsRef<str>, shown: impl AsRef<str>) -> DropList<'_>;
    /// Tell the text of the field that was drawn last; example: `ui.tell_field("Name", &name)`.
    fn tell_field(&self, name: &str, value: &str);
    /// Tell the number of the slider that was drawn last; example: `ui.tell_slider("Tension", "50")`.
    fn tell_slider(&self, name: &str, value: &str);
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
            role: Role::ListItem,
            spoken: None,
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

    fn muted_text(&self, text: impl AsRef<str>) {
        self.text_disabled(text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }

    fn colored_text(&self, color: [f32; 4], text: impl AsRef<str>) {
        self.text_colored(color, text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }

    fn modal_dialog(&self, title: &str) -> Option<PopupToken<'_>> {
        let dialog = self.begin_modal_popup(title)?;
        record_modal(self, title);
        Some(dialog)
    }

    fn popup_menu(&self, id: impl AsRef<str>) -> Option<PopupToken<'_>> {
        let menu = self.begin_popup(id)?;
        record_menu(self);
        Some(menu)
    }

    fn item_menu(&self, id: Option<&str>) -> Option<PopupToken<'_>> {
        let menu = match id {
            Some(id) => self.begin_popup_context_with_label(id),
            None => self.begin_popup_context_item(),
        }?;
        record_menu(self);
        Some(menu)
    }

    fn tip_text(&self, text: impl AsRef<str>) {
        self.tooltip_text(text.as_ref());
        record_tip(self, text.as_ref());
    }

    fn sub_menu(&self, label: impl AsRef<str>) -> Option<MenuToken<'_>> {
        self.sub_menu_enabled(label, true)
    }

    fn sub_menu_enabled(&self, label: impl AsRef<str>, enabled: bool) -> Option<MenuToken<'_>> {
        let [x, y] = self.cursor_screen_pos();
        let width = self.content_region_avail()[0].max(self.calc_text_size(label.as_ref())[0]);
        let clip = window_draw_clip(self);
        let menu = self.begin_menu_with_enabled(label.as_ref(), enabled);
        // The last item of an open menu is its popup, thus the row gives the position.
        let value = ShownValue {
            role: Role::ListItem,
            label: label.as_ref(),
            value: "",
            bounds: [x, y, x + width, y + self.text_line_height()],
            clip,
        };
        record_value(self, value, enabled);
        if menu.is_some() {
            record_menu(self);
        }
        menu
    }

    fn menu_tab(&self, label: impl AsRef<str>) -> Option<MenuToken<'_>> {
        let [x, y] = self.cursor_screen_pos();
        let width = self.content_region_avail()[0].max(self.calc_text_size(label.as_ref())[0]);
        let clip = window_draw_clip(self);
        let menu = self.begin_menu_with_enabled(label.as_ref(), true);
        let value = ShownValue {
            role: Role::Tab,
            label: label.as_ref(),
            value: "",
            bounds: [x, y, x + width, y + self.text_line_height()],
            clip,
        };
        record_value_checked(self, value, true, Some(menu.is_some()));
        if menu.is_some() {
            record_menu(self);
        }
        menu
    }

    fn plain_text_wrapped(&self, text: impl AsRef<str>) {
        self.text_wrapped(text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }

    fn bullet_line(&self, text: impl AsRef<str>) {
        self.bullet_text(text.as_ref());
        record_last_item(self, Role::StaticText, text.as_ref(), true);
    }

    fn section_header(&self, label: impl AsRef<str>, flags: imgui::TreeNodeFlags) -> bool {
        let open = self.collapsing_header(label.as_ref(), flags);
        record_last_item_checked(self, Role::TreeItem, label.as_ref(), true, Some(open));
        open
    }

    fn push_button(&self, label: impl AsRef<str>) -> bool {
        let clicked = self.button(label.as_ref());
        record_last_item(self, Role::Button, label.as_ref(), true);
        clicked
    }

    fn small_push_button(&self, label: impl AsRef<str>) -> bool {
        let clicked = self.small_button(label.as_ref());
        record_last_item(self, Role::Button, label.as_ref(), true);
        clicked
    }

    fn small_toggle_button(&self, label: impl AsRef<str>, on: bool) -> bool {
        let clicked = self.small_button(label.as_ref());
        record_last_item_checked(self, Role::Button, label.as_ref(), true, Some(on));
        clicked
    }

    fn sign_button(&self, label: impl AsRef<str>, name: &str, size: [f32; 2]) -> bool {
        let clicked = self.button_with_size(label.as_ref(), size);
        record_last_item(self, Role::Button, name, true);
        clicked
    }

    fn small_sign_button(&self, label: impl AsRef<str>, name: &str) -> bool {
        let clicked = self.small_button(label.as_ref());
        record_last_item(self, Role::Button, name, true);
        clicked
    }

    fn drop_list(&self, label: impl AsRef<str>, shown: impl AsRef<str>) -> DropList<'_> {
        DropList {
            ui: self,
            label: label.as_ref().to_owned(),
            name: label.as_ref().to_owned(),
            shown: shown.as_ref().to_owned(),
            flags: ComboBoxFlags::empty(),
            enabled: true,
        }
    }

    fn tell_field(&self, name: &str, value: &str) {
        record_input(self, name, value, true);
    }

    fn tell_slider(&self, name: &str, value: &str) {
        record_last_value(self, Role::Slider, name, value, true);
    }
}

/// A closed list that shows the chosen row, and opens to let a person choose a different one.
#[must_use]
pub(crate) struct DropList<'ui> {
    ui: &'ui Ui,
    label: String,
    name: String,
    shown: String,
    flags: ComboBoxFlags,
    enabled: bool,
}

impl<'ui> DropList<'ui> {
    /// Tell that a disabled block has the list; the block itself is of the caller.
    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The name of a list whose label is hidden, or is a separate text.
    pub(crate) fn name(mut self, name: impl AsRef<str>) -> Self {
        self.name = name.as_ref().to_owned();
        self
    }

    pub(crate) fn flags(mut self, flags: ComboBoxFlags) -> Self {
        self.flags = flags;
        self
    }

    pub(crate) fn open(self) -> Option<ComboBoxToken<'ui>> {
        let [x, y] = self.ui.cursor_screen_pos();
        let (width, height) = (self.ui.calc_item_width(), self.ui.frame_height());
        let clip = window_draw_clip(self.ui);
        let list = self
            .ui
            .begin_combo_with_flags(&self.label, &self.shown, self.flags);
        // The last item of an open list is its popup, thus the frame gives the position.
        let value = ShownValue {
            role: Role::ListItem,
            label: &self.name,
            value: &self.shown,
            bounds: [x, y, x + width, y + height],
            clip,
        };
        record_value(self.ui, value, self.enabled);
        list
    }

    /// Draw one row for each entry of `rows`; true when a person chose a different one.
    pub(crate) fn choose(self, chosen: &mut usize, rows: &[impl AsRef<str>]) -> bool {
        let (ui, before) = (self.ui, *chosen);
        let Some(_list) = self.open() else {
            return false;
        };
        for (index, row) in rows.iter().enumerate() {
            if ui.choice_row_config(row).selected(index == before).build() {
                *chosen = index;
            }
        }
        *chosen != before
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
    role: Role,
    spoken: Option<[String; 2]>,
}

impl ChoiceRow<'_> {
    /// The name and the value for a screen reader, when the text of the row alone has no meaning,
    /// as in the cell of a table.
    pub(crate) fn spoken(mut self, name: &str, value: &str) -> Self {
        self.spoken = Some([name, value].map(str::to_owned));
        self
    }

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

    /// The row shows a page, as a tab in a column does.
    pub(crate) fn tab_role(mut self) -> Self {
        self.role = Role::Tab;
        self
    }

    pub(crate) fn build(self) -> bool {
        let row = self.ui.selectable_config(&self.label).flags(self.flags);
        let chosen = self.selected.unwrap_or(false);
        let clicked = row.selected(chosen).size(self.size).build();
        let enabled = !self.flags.contains(SelectableFlags::DISABLED);
        if let Some([name, value]) = &self.spoken {
            record_last_value(self.ui, self.role, name, value, enabled);
            return clicked;
        }
        record_last_item_checked(self.ui, self.role, &self.label, enabled, self.selected);
        clicked
    }
}

#[cfg(test)]
#[path = "accessible_controls_tests.rs"]
mod tests;
