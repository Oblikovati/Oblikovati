// SPDX-License-Identifier: GPL-2.0-only
//! Source/target command lists, keyboard navigation, and action buttons for Customize.
use super::{
    ListFocus, RibbonCustomization, category, keyboard, layout, locations, settings_dialog,
    target_selector,
};
use crate::accessible_controls::AccessibleControls;
use imgui::{FocusedWidget, Ui};

impl RibbonCustomization {
    pub(super) fn source_list(&mut self, ui: &Ui) {
        let size = layout::list_size(ui, 230., 150.);
        self.source_category_picker(ui, size[0]);
        let reverse = layout::source_sort_header(ui, size[0]);
        if reverse {
            self.draft.reverse_source_order();
            self.source_scroll_ratio = None;
        }
        ui.child_window("##custom-available")
            .size(size)
            .border(true)
            .build(|| self.source_list_rows(ui, reverse));
    }

    fn source_category_picker(&mut self, ui: &Ui, width: f32) {
        ui.plain_text("Available commands");
        ui.set_next_item_width(width);
        let list = ui.drop_list("##command-category", self.draft.category.label());
        let category = list.name("Available commands").open();
        if category.is_some() && !self.category_open {
            self.category_cursor = category::category_index(self.draft.category);
        }
        self.category_open = category.is_some();
        if let Some(_category) = category {
            self.category_menu(ui);
        }
    }

    fn source_list_rows(&mut self, ui: &Ui, reverse: bool) {
        self.source_sort_scroll_pending = reverse && ui.scroll_y() > 0.;
        if self.source_sort_scroll_pending {
            ui.set_scroll_y(0.);
        }
        self.visible_source.clear();
        let mut transfer = None;
        for command in self.draft.available_commands() {
            if self.draw_source_row(ui, command) {
                transfer = Some(command);
            }
        }
        self.source_focused = ui.is_window_focused();
        if let Some(command) = transfer {
            self.draft.reset_source_selection(command);
            self.transfer_source();
        }
    }

    fn draw_source_row(&mut self, ui: &Ui, command: super::Command) -> bool {
        let selected =
            self.draft.source == Some(command) || self.draft.source_extra.contains(&command);
        let clicked = ui
            .choice_row_config(command.label())
            .selected(selected)
            .build();
        if clicked || keyboard::secondary_select(ui) {
            self.draft.reset_source_selection(command);
            self.list_focus = Some(ListFocus::Source);
        }
        self.track_source_row_visibility(ui, command);
        let dbl = ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
        locations::show(ui, command);
        dbl
    }

    fn track_source_row_visibility(&mut self, ui: &Ui, command: super::Command) {
        if item_center_visible(ui) {
            self.visible_source.push(command);
        }
        if self.draft.source == Some(command)
            && let Some(ratio) = self.source_scroll_ratio.take()
        {
            ui.set_scroll_here_y_with_ratio(ratio);
        }
    }

    pub(super) fn target_list(&mut self, ui: &Ui) {
        let size = layout::list_size(ui, 245., 210.);
        self.target_panel_picker(ui, size[0]);
        layout::target_headings(ui);
        ui.child_window("##custom-selected")
            .size(size)
            .border(true)
            .build(|| self.target_list_rows(ui));
    }

    fn target_panel_picker(&mut self, ui: &Ui, width: f32) {
        ui.plain_text("Custom panel");
        let target = self.target_picker_caption();
        ui.set_next_item_width(width);
        let flags = imgui::ComboBoxFlags::HEIGHT_LARGEST;
        let targets = ui
            .drop_list("##custom-target", &target)
            .name("Custom panel")
            .flags(flags)
            .open();
        if targets.is_some() && !self.target_selector_open {
            self.target_cursor = target_selector::target_index(self.draft.target);
        }
        self.target_selector_open = targets.is_some();
        if let Some(_targets) = targets {
            self.target_menu(ui);
        }
    }

    fn target_picker_caption(&self) -> String {
        let suffix = if self.draft.target_changed() {
            " *"
        } else {
            ""
        };
        target_selector::target_caption(self.draft.target, suffix)
    }

    fn target_list_rows(&mut self, ui: &Ui) {
        self.visible_target_rows = 0;
        let mut edits = TargetRowEdits::new(self.draft.selected);
        for index in 0..self.draft.rows().len() {
            self.draw_target_row(ui, index, &mut edits);
        }
        self.target_focused = ui.is_window_focused();
        self.apply_target_edits(edits);
    }

    fn draw_target_row(&mut self, ui: &Ui, index: usize, edits: &mut TargetRowEdits) {
        let entry = self.draft.rows()[index].clone();
        let row_x = ui.cursor_pos()[0];
        let selected = edits.selected == Some(index) || self.draft.target_extra.contains(&index);
        let clicked = ui
            .choice_row_config(format!("{}##target-{index}", entry.command.label()))
            .size([126., 0.])
            .selected(selected)
            .build();
        self.visible_target_rows += usize::from(ui.is_item_visible());
        self.update_target_row_selection(ui, index, clicked, edits);
        self.draw_target_row_options(ui, index, row_x, entry, edits);
    }

    fn update_target_row_selection(
        &mut self,
        ui: &Ui,
        index: usize,
        clicked: bool,
        edits: &mut TargetRowEdits,
    ) {
        if self.scroll_target_to_selection && edits.selected == Some(index) {
            ui.set_keyboard_focus_here_with_offset(FocusedWidget::Previous);
            ui.set_scroll_here_y();
            self.scroll_target_to_selection = false;
        }
        if clicked || keyboard::secondary_select(ui) {
            (edits.selected, edits.clear_extra) = (Some(index), true);
            self.list_focus = Some(ListFocus::Target);
        }
        if ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
            (edits.selected, edits.clear_extra, edits.remove) = (Some(index), true, true);
        }
    }

    fn draw_target_row_options(
        &mut self,
        ui: &Ui,
        index: usize,
        row_x: f32,
        entry: super::state::Entry,
        edits: &mut TargetRowEdits,
    ) {
        let (mut large, mut text) = (entry.large, entry.text);
        let command = entry.command.label();
        let changed_large =
            layout::OptionCell::new("Large", index, command).draw(ui, row_x, &mut large);
        let changed_text =
            layout::OptionCell::new("Text", index, command).draw(ui, row_x, &mut text);
        if changed_large || changed_text {
            edits.options.push((index, large, text));
            self.focus_add_after_option |= ui.is_mouse_released(imgui::MouseButton::Left);
        }
    }

    fn apply_target_edits(&mut self, edits: TargetRowEdits) {
        self.draft.selected = edits.selected;
        if edits.clear_extra
            && let Some(index) = edits.selected
        {
            self.draft.reset_target_selection(index);
        }
        if edits.remove {
            self.draft.remove();
        } else {
            for (index, large, text) in edits.options {
                self.draft.set_options(index, large, text);
            }
        }
    }

    pub(super) fn list_keyboard(&mut self, ui: &Ui, focused: bool) {
        let Some(active) = self.active_list(focused) else {
            return;
        };
        if ui.io().key_ctrl && ui.is_key_pressed_no_repeat(imgui::Key::A) {
            self.select_all_in_list(active);
        } else if !ui.io().key_shift {
            let handled = match active {
                ListFocus::Source => self.navigate_source(ui),
                ListFocus::Target => self.navigate_target(ui),
            };
            self.navigation_consumed |= handled;
        } else {
            self.extend_list_selection(ui, active);
        }
    }

    fn active_list(&self, focused: bool) -> Option<ListFocus> {
        if !focused {
            return None;
        }
        match self.list_focus {
            Some(ListFocus::Source) if self.source_focused => Some(ListFocus::Source),
            Some(ListFocus::Target) if self.target_focused => Some(ListFocus::Target),
            _ => None,
        }
    }

    fn select_all_in_list(&mut self, active: ListFocus) {
        match active {
            ListFocus::Source => self.draft.select_visible_source(&self.visible_source),
            ListFocus::Target => self.draft.select_all_target(),
        }
        self.navigation_consumed = true;
    }

    fn extend_list_selection(&mut self, ui: &Ui, active: ListFocus) {
        let direction = if ui.is_key_pressed_no_repeat(imgui::Key::DownArrow) {
            1
        } else if ui.is_key_pressed_no_repeat(imgui::Key::UpArrow) {
            -1
        } else {
            return;
        };
        match active {
            ListFocus::Source => self.draft.extend_source(direction),
            ListFocus::Target => self.draft.extend_target(direction),
        }
        self.navigation_consumed = true;
    }

    pub(super) fn buttons(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty_panels: bool,
    ) {
        ui.separator();
        let changed = self.has_pending_changes();
        let blocked = !changed || self.keyboard_conflict || self.marking_conflict;
        self.ok_and_cancel_buttons(ui, actions, retain_empty_panels, (changed, blocked));
        self.apply_and_close_buttons(ui, actions, retain_empty_panels, blocked);
        for (label, mode) in settings_dialog::BUTTONS {
            ui.same_line();
            if ui.push_button(label) {
                self.settings.request(mode);
            }
        }
    }

    fn ok_and_cancel_buttons(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty: bool,
        (changed, blocked): (bool, bool),
    ) {
        let disabled = ui.begin_disabled(blocked);
        if ui.push_button("OK") {
            self.submit_dialog_ok(actions, retain_empty);
        }
        drop(disabled);
        ui.same_line();
        let cancel_disabled = ui.begin_disabled(!changed);
        if ui.push_button("Cancel") {
            self.open.set_open(false);
        }
        drop(cancel_disabled);
    }

    fn submit_dialog_ok(&mut self, actions: &mut Vec<crate::GuiShellAction>, retain_empty: bool) {
        match self.apply(retain_empty) {
            Ok(()) => {
                self.settings_error = None;
                let pending = self.submit_keyboard(actions) || self.submit_marking(actions);
                if pending {
                    self.close_after_apply = true;
                } else {
                    self.open.set_open(false);
                }
            }
            Err(error) => self.settings_error = Some(error),
        }
    }

    fn apply_and_close_buttons(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty: bool,
        blocked: bool,
    ) {
        ui.same_line();
        let disabled = ui.begin_disabled(blocked);
        if ui.push_button("Apply") {
            self.submit_dialog_apply(actions, retain_empty);
        }
        drop(disabled);
        ui.same_line();
        if ui.push_button("Close") {
            self.open.set_open(false);
        }
    }

    fn submit_dialog_apply(
        &mut self,
        actions: &mut Vec<crate::GuiShellAction>,
        retain_empty: bool,
    ) {
        self.settings_error = self.apply(retain_empty).err();
        if self.settings_error.is_none() {
            self.submit_keyboard(actions);
            self.submit_marking(actions);
        }
    }
}

struct TargetRowEdits {
    selected: Option<usize>,
    remove: bool,
    clear_extra: bool,
    options: Vec<(usize, bool, bool)>,
}

impl TargetRowEdits {
    fn new(selected: Option<usize>) -> Self {
        Self {
            selected,
            remove: false,
            clear_extra: false,
            options: Vec::new(),
        }
    }
}

fn item_center_visible(ui: &Ui) -> bool {
    let minimum = ui.item_rect_min();
    let maximum = ui.item_rect_max();
    let center = std::array::from_fn(|axis| minimum[axis].midpoint(maximum[axis]));
    ui.is_rect_visible(center, center.map(|coordinate| coordinate + 1.))
}
