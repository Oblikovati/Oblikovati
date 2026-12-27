// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon command edits stay in a draft until Apply or OK.
mod builtin;
mod catalog_bridge;
mod category;
mod command;
pub(crate) mod interface_export;
mod keyboard;
mod keyboard_catalog;
mod layout;
mod list_controls;
mod locations;
mod marking_environment;
mod marking_menu;
mod marking_overflow;
mod panel;
mod settings_dialog;
mod settings_xml;
mod state;
mod store;
mod target_selector;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::ribbon::RibbonTab;
use category::Category;
use imgui::Ui;
use state::{Command, Draft};
pub use store::GuiRibbonSettingsStore;
#[derive(Clone, Copy)]
enum ListFocus {
    Source,
    Target,
}
#[derive(Default)]
pub(crate) struct RibbonCustomization {
    open: crate::dockable_lifecycle::DockableState,
    ribbon_press: crate::popup_press::PopupPress<RibbonTab>,
    draft: Draft,
    builtins: builtin::BuiltinLayout,
    appearance: crate::ribbon_command_layout::RibbonAppearance,
    staged_appearance: crate::ribbon_command_layout::RibbonAppearance,
    escape: crate::application::document_saving::folder_browser::DialogEscape,
    pub(crate) escape_consumed: bool,
    pub(crate) navigation_consumed: bool,
    /// The dialog is in front: a key selects a row and Escape closes the dialog.
    pub(crate) has_keyboard: bool,
    list_focus: Option<ListFocus>,
    source_focused: bool,
    target_focused: bool,
    category_open: bool,
    category_cursor: usize,
    target_selector_open: bool,
    target_cursor: usize,
    visible_source: Vec<Command>,
    visible_target_rows: usize,
    source_scroll_ratio: Option<f32>,
    source_sort_scroll_pending: bool,
    scroll_target_to_selection: bool,
    focus_add_after_option: bool,
    settings: settings_dialog::SettingsDialog,
    store: Option<Box<dyn GuiRibbonSettingsStore>>,
    settings_error: Option<String>,
    command_error: Option<String>,
    command_error_opening: bool,
    keyboard_search: String,
    keyboard_category: usize,
    keyboard_kind: usize,
    keyboard_draft: Option<oblikovati_command_core::Keymap>,
    keyboard_base: Option<oblikovati_command_core::KeymapPreferences>,
    keyboard_selected: Option<String>,
    keyboard_chord: String,
    keyboard_alias: String,
    keyboard_error: Option<String>,
    close_after_apply: bool,
    keyboard_conflict: bool,
    marking_draft: Option<oblikovati_command_core::MarkingMenus>,
    marking_base: Option<oblikovati_command_core::MarkingMenus>,
    marking_environment: Option<oblikovati_api::types::Environment>,
    marking_search: String,
    marking_display_draft: oblikovati_command_core::MarkingMenuDisplay,
    marking_display_base: oblikovati_command_core::MarkingMenuDisplay,
    marking_selector_open: bool,
    marking_conflict: bool,
    ribbon_tab_active: bool,
    pub(crate) pending_zoom: Option<crate::application::viewport_orientation::ZoomAction>,
}
impl DockableWindow for RibbonCustomization {}
impl RibbonCustomization {
    /// Open from the ribbon button, including a click that dismisses a popup.
    pub(crate) fn ribbon_button(&mut self, ui: &Ui, tab: RibbonTab, clicked: bool) {
        if self.ribbon_press.button(ui, tab, clicked) {
            self.open(tab);
        }
    }
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Customize", &self.open)
    }
    pub(crate) fn open(&mut self, tab: RibbonTab) {
        self.draft.open(tab);
        self.builtins.open();
        self.staged_appearance = self.appearance;
        self.reset_keyboard();
        self.close_after_apply = false;
        self.reset_marking();
        self.escape = Default::default();
        self.list_focus = None;
        self.focus_add_after_option = false;
        self.category_open = false;
        self.target_selector_open = false;
        self.source_scroll_ratio = None;
        self.scroll_target_to_selection = false;
        self.settings_error = None;
        self.open.set_open(true);
    }
    pub(crate) fn needs_frame(&self) -> bool {
        self.open.is_open()
            && self.ribbon_tab_active
            && (self.focus_add_after_option
                || self.navigation_consumed
                || self.source_sort_scroll_pending
                || self.source_scroll_ratio.is_some() && self.draft.source.is_some())
    }
    pub(crate) fn expanded_command_count(&self, tab: RibbonTab) -> usize {
        self.draft
            .applied(tab)
            .iter()
            .filter(|entry| entry.expanded)
            .count()
    }
    pub(crate) fn has_expanded(&self, tab: RibbonTab) -> bool {
        self.draft
            .applied(tab)
            .iter()
            .any(|entry| entry.expanded && entry.command != Command::Separator)
    }
    fn command_error_popup(&mut self, ui: &Ui) {
        let Some(error) = &self.command_error else {
            return;
        };
        if std::mem::take(&mut self.command_error_opening) {
            ui.open_popup("Ribbon Settings Error");
        }
        crate::application::document_saving::folder_browser::center_dialog(ui, [600., 160.]);
        let Some(_popup) = ui.modal_dialog("Ribbon Settings Error") else {
            return;
        };
        ui.plain_text_wrapped(error);
        if ui.push_button("Close") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            self.command_error = None;
            ui.close_current_popup();
        }
    }
    pub(crate) fn sync_before_docking(&mut self, commands: &crate::GuiCommandState) {
        if !self.open.is_open() {
            return;
        }
        self.sync_keyboard(commands);
        self.sync_marking(commands);
        self.finish_apply();
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        commands: &crate::GuiCommandState,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty_panels: bool,
        export: interface_export::InterfaceExport<'_>,
    ) {
        self.reset_frame_flags(ui);
        if !self.open.is_open() {
            return;
        }
        self.sync_before_docking(commands);
        if self.open.is_open() {
            self.draw_customize_window(ui, actions, retain_empty_panels);
            self.settings_file_picker(ui, || export.sections(commands));
        }
    }

    fn draw_customize_window(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty_panels: bool,
    ) {
        layout::fit_window(ui);
        let mut window_open = self.open.is_open();
        let selectors = (
            self.category_open,
            self.target_selector_open,
            self.marking_selector_open,
        );
        Self::dockable_window(ui, "Customize", &mut window_open)
            .build(|| self.panel_contents(ui, actions, retain_empty_panels, selectors));
        if !window_open {
            self.open.set_open(false);
        }
    }

    fn reset_frame_flags(&mut self, ui: &Ui) {
        self.escape_consumed = false;
        self.navigation_consumed = false;
        self.has_keyboard = false;
        self.source_sort_scroll_pending = false;
        self.command_error_popup(ui);
    }

    fn panel_contents(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty_panels: bool,
        selectors: (bool, bool, bool),
    ) {
        self.tabs(ui);
        self.draw_conflict_banners(ui);
        self.buttons(ui, actions, retain_empty_panels);
        let focused =
            ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS);
        self.has_keyboard = focused;
        if self.ribbon_tab_active {
            self.list_keyboard(ui, focused);
        }
        self.handle_panel_escape(ui, focused, selectors);
    }

    fn draw_conflict_banners(&self, ui: &Ui) {
        if let Some(error) = &self.settings_error {
            ui.plain_text_wrapped(error);
        }
        if self.keyboard_conflict {
            ui.plain_text_wrapped("Keyboard settings changed outside this dialog. Close and reopen Customize to edit the current settings.");
        }
        if self.marking_conflict {
            ui.plain_text_wrapped("Marking menu changed outside this dialog. Close and reopen Customize to edit the current menu.");
        }
    }

    fn handle_panel_escape(
        &mut self,
        ui: &Ui,
        focused: bool,
        (category_was_open, target_was_open, marking_was_open): (bool, bool, bool),
    ) {
        let selector_was_open = category_was_open || target_was_open;
        let close_dialog = self.escape.pressed(ui)
            || (selector_was_open && ui.is_key_pressed_no_repeat(imgui::Key::Escape));
        let dismiss_selector = marking_was_open || target_was_open && !self.has_pending_changes();
        if close_dialog && dismiss_selector {
            self.escape_consumed = true;
        } else if close_dialog && (focused || selector_was_open) {
            self.open.set_open(false);
            self.escape_consumed = true;
        }
    }
    fn transfer(&mut self, ui: &Ui) {
        ui.dummy([1., 55.]);
        let disabled = ui.begin_disabled(self.draft.source.is_none());
        if std::mem::take(&mut self.focus_add_after_option) && self.draft.source.is_some() {
            ui.set_keyboard_focus_here();
        } else {
            self.focus_add_from_source(ui);
        }
        if ui.sign_button(">##custom-add", "Add to panel", [0.; 2]) {
            self.transfer_source();
        }
        drop(disabled);
        let disabled = ui.begin_disabled(self.draft.selected.is_none());
        if ui.sign_button("<##custom-remove", "Remove from panel", [0.; 2]) {
            self.draft.remove();
        }
        drop(disabled);
    }
    fn reorder(&mut self, ui: &Ui) {
        ui.dummy([1., 55.]);
        let disabled = ui.begin_disabled(self.draft.selected.is_none());
        if ui.push_button("Up") {
            self.draft.move_selected(-1);
        }
        if ui.push_button("Down") {
            self.draft.move_selected(1);
        }
        drop(disabled);
    }
}
#[cfg(test)]
#[path = "store_tests.rs"]
mod store_tests;
