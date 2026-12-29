// SPDX-License-Identifier: GPL-2.0-only
//! The model states and the design views of a part in the Model Browser (#4308).

use super::browser_representations_dialogs::{
    PendingNewState, RepresentationKind, RepresentationRow as Row, RepresentationUiState,
    draw_annotation_scale_submenu, draw_camera_view_submenu, is_duplicate_view_name,
    record_lock_annotation, state_row, view_row,
};
use super::view_models::part_views::{GuiModelStateMembers, GuiPartDesignView};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{Condition, InputTextFlags, Key, MouseButton, Ui};

/// One frame of the two branches; `ui_state` holds transient selection, inline rename, and dialogs.
pub(crate) struct RepresentationRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
    pub expansion: Option<bool>,
    /// The View branch is open when it is drawn for the first time.
    pub views_open: bool,
    pub ui_state: &'a mut RepresentationUiState,
}

impl<'a> RepresentationRows<'a> {
    pub(crate) fn draw(&mut self, browser: &GuiModelBrowser, actions: &mut Vec<GuiShellAction>) {
        let document = self.state.document.unwrap_or(0);
        if let Some(states) = &browser.model_states {
            self.ui_state
                .resolve_pending_state(document, states.list(), actions);
            self.draw_model_states_branch(states, actions);
        }
        if !browser.ipart_members.is_empty() {
            self.ipart_table(&browser.ipart_members, actions);
        }
        if let Some(views) = &browser.part_design_views {
            self.ui_state.resolve_pending_view(views.list());
            self.draw_design_views_branch(browser, views.list(), actions);
        }
    }

    fn draw_model_states_branch(
        &mut self,
        states: &GuiModelStateMembers,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let active = states.active().map_or("Primary", |m| m.name.as_str());
        let label = format!("Model State: {active}");
        let local = self.ui_state.model_state_expansion.take();
        let branch = self.branch_with_id(&label, "Model State", false, local);
        self.model_state_branch_menu(states, active, actions);
        self.draw_edit_scope_control(states);
        if let Some(_branch) = branch {
            for member in states.list() {
                let row = state_row(member, member.id == states.active_id);
                self.row(&row, None, &[], &[], actions);
            }
        }
    }

    fn draw_edit_scope_control(&mut self, states: &GuiModelStateMembers) {
        if states.list().len() < 2 {
            return;
        }
        self.ui.same_line();
        if self
            .ui
            .small_toggle_button("Edit Scope###edit-scope", self.ui_state.edit_scope_all)
        {
            self.ui_state.edit_scope_all = !self.ui_state.edit_scope_all;
        }
        if self.ui.is_item_hovered() {
            let tip = if self.ui_state.edit_scope_all {
                "Edit Scope: All Members"
            } else {
                "Edit Scope: Single Member"
            };
            self.ui.tip_text(tip);
        }
    }

    fn model_state_branch_menu(
        &mut self,
        states: &GuiModelStateMembers,
        active_name: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        self.new_model_state_submenu(states, active_name, actions);
        if self.ui.menu_row("Expand All Children") {
            self.ui_state.model_state_expansion = Some(true);
        }
        if self.ui.menu_row("Collapse All Children") {
            self.ui_state.model_state_expansion = Some(false);
        }
    }

    fn new_model_state_submenu(
        &mut self,
        states: &GuiModelStateMembers,
        active_name: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let free = !self.state.transaction_open;
        let Some(_sub) = self.ui.sub_menu_enabled("New Model State", free) else {
            return;
        };
        if crate::accessibility::menu_item_enabled(self.ui, "New Model State", free) {
            self.queue_model_state_copy(states, true, actions);
        }
        let dup_label = format!("Duplicate {active_name}");
        if crate::accessibility::menu_item_enabled(self.ui, &dup_label, free) {
            self.queue_model_state_copy(states, false, actions);
        }
    }

    fn queue_model_state_copy(
        &mut self,
        states: &GuiModelStateMembers,
        activate: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let existing_ids = states.list().iter().map(|m| m.id).collect();
        self.ui_state.pending_new_state = Some(PendingNewState {
            existing_ids,
            activate,
        });
        actions.push(self.action(GuiBrowserChoice::CopyModelState(states.active_id)));
    }

    fn draw_design_views_branch(
        &mut self,
        browser: &GuiModelBrowser,
        views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let active = views
            .iter()
            .find(|v| v.active)
            .map(|v| v.name.as_str())
            .unwrap_or("Primary");
        let label = format!("View: {active}");
        if let Some(_branch) = self.branch_with_id(&label, "View", self.views_open, None) {
            for view in views {
                let row = view_row(view);
                self.row(&row, Some(view), &browser.bodies, views, actions);
            }
        }
    }

    /// The members of an iPart; the menu of the branch opens the table (#4424).
    fn ipart_table(&self, members: &[(u64, String, bool)], actions: &mut Vec<GuiShellAction>) {
        let branch = self.branch_with_id("Table", "Table", false, None);
        let free = !self.state.transaction_open;
        if let Some(_menu) = self.ui.item_menu(None)
            && crate::accessibility::menu_item_enabled(self.ui, "Edit Table", free)
        {
            actions.push(GuiShellAction::Command("Manage.CreateIPart"));
        }
        if branch.is_some() {
            for (id, name, active) in members {
                self.ipart_member_row(*id, name, (*active, free), actions);
            }
        }
    }

    fn ipart_member_row(
        &self,
        id: u64,
        name: &str,
        (active, free): (bool, bool),
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _id = self.ui.push_id(format!("ipart-member-{id}"));
        self.draw_selectable_row(name, active);
        let mut activate = self.double_clicked();
        if let Some(_menu) = self.ui.item_menu(None) {
            activate |=
                crate::accessibility::menu_item_enabled(self.ui, "Activate", free && !active);
        }
        if activate && !active {
            actions.push(self.action(GuiBrowserChoice::ActivateIpartMember(id)));
        }
    }

    fn draw_selectable_row(&self, name: &str, active: bool) {
        let mark = if active { " (Active)" } else { "" };
        self.ui
            .choice_row_config(format!("{name}{mark}###row"))
            .selected(active)
            .build();
    }

    fn double_clicked(&self) -> bool {
        self.ui.is_item_hovered() && self.ui.is_mouse_double_clicked(MouseButton::Left)
    }

    fn branch_with_id(
        &self,
        display: &str,
        stable_id: &str,
        default_open: bool,
        local_expansion: Option<bool>,
    ) -> Option<imgui::TreeNodeToken<'a>> {
        let label = format!("{display}###{stable_id}");
        let node = self.ui.tree_node_config(&label).default_open(default_open);
        let token = match local_expansion.or(self.expansion) {
            Some(open) => node.opened(open, Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, display, true);
        token
    }

    fn row(
        &mut self,
        row: &Row<'_>,
        view: Option<&GuiPartDesignView>,
        bodies: &[crate::GuiBrowserBody],
        all_views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _id = self.ui.push_id(format!("representation-{}", row.id));
        if self.is_inline_renaming(row) {
            return self.draw_inline_rename(row, all_views, actions);
        }
        self.draw_live_row(row, actions);
        self.row_context_menu(row, view, bodies, all_views, actions);
    }

    fn draw_live_row(&mut self, row: &Row<'_>, actions: &mut Vec<GuiShellAction>) {
        if self.draw_representation_item(row) {
            self.select_row(row);
        }
        if self.double_clicked() && !row.active {
            actions.push(self.action(row.activate.clone()));
        }
        self.maybe_start_f2_rename(row);
    }

    fn row_context_menu(
        &mut self,
        row: &Row<'_>,
        view: Option<&GuiPartDesignView>,
        bodies: &[crate::GuiBrowserBody],
        all_views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        self.select_row(row);
        self.menu(row, all_views, actions);
        if let Some(view) = view {
            self.view_menu(view, bodies, actions);
        }
    }

    fn is_inline_renaming(&self, row: &Row<'_>) -> bool {
        self.ui_state
            .inline_rename
            .as_ref()
            .is_some_and(|r| r.kind == row.kind && r.id == row.id)
    }

    fn select_row(&mut self, row: &Row<'_>) {
        let id = row.renamable.then_some(row.id);
        match row.kind {
            RepresentationKind::PartView => self.ui_state.selected_view = id,
            RepresentationKind::ModelState => self.ui_state.selected_state = id,
        }
    }

    fn is_row_selected(&self, row: &Row<'_>) -> bool {
        match row.kind {
            RepresentationKind::PartView => self.ui_state.selected_view == Some(row.id),
            RepresentationKind::ModelState => self.ui_state.selected_state == Some(row.id),
        }
    }

    fn maybe_start_f2_rename(&mut self, row: &Row<'_>) {
        let free = !self.state.transaction_open;
        if free
            && row.renamable
            && self.is_row_selected(row)
            && self.ui_state.inline_rename.is_none()
            && self.ui_state.duplicate_prompt.is_none()
            && self.ui.is_key_pressed_no_repeat(Key::F2)
        {
            self.ui_state
                .start_inline_rename(row.kind, row.id, row.label);
        }
    }

    fn draw_inline_rename(
        &mut self,
        row: &Row<'_>,
        views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let escape = self.ui.is_key_pressed_no_repeat(Key::Escape);
        let entered = self.draw_inline_rename_input();
        self.finish_inline_rename(escape, entered, row, views, actions);
    }

    fn draw_inline_rename_input(&mut self) -> bool {
        let Some(rename) = self.ui_state.inline_rename.as_mut() else {
            return false;
        };
        if std::mem::take(&mut rename.focus_next) {
            self.ui.set_keyboard_focus_here();
        } else {
            rename.settle_frames = rename.settle_frames.saturating_sub(1);
        }
        let flags = InputTextFlags::AUTO_SELECT_ALL | InputTextFlags::ENTER_RETURNS_TRUE;
        let entered = self
            .ui
            .input_text("##inline-rep-rename", &mut rename.buffer)
            .flags(flags)
            .build();
        crate::accessibility::record_input(self.ui, "Inline Name", &rename.buffer, true);
        entered
    }

    fn finish_inline_rename(
        &mut self,
        escape: bool,
        entered: bool,
        row: &Row<'_>,
        all_views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        if escape || self.ui.is_key_pressed_no_repeat(Key::Escape) {
            self.ui_state.inline_rename = None;
        } else if entered {
            self.commit_inline_rename(row, all_views, actions);
        }
    }

    fn commit_inline_rename(
        &mut self,
        row: &Row<'_>,
        all_views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(rename) = self.ui_state.inline_rename.take() else {
            return;
        };
        let candidate = rename.buffer.trim().to_owned();
        if candidate.is_empty() || candidate == rename.original {
            return;
        }
        if is_duplicate_view_name(row, all_views, &candidate) {
            self.ui_state
                .prompt_duplicate(row.kind, row.id, rename.original, candidate);
            return;
        }
        actions.push(self.action((row.rename)(row.id, candidate)));
    }

    fn draw_representation_item(&self, row: &Row<'_>) -> bool {
        let mark = if row.active { " (Active)" } else { "" };
        let lock = if row.locked { " (Locked)" } else { "" };
        let clicked = self
            .ui
            .choice_row_config(format!("{}{mark}{lock}###row", row.label))
            .selected(row.active || self.is_row_selected(row))
            .build();
        crate::accessibility::record_last_item_checked(
            self.ui,
            crate::GuiAccessibleRole::TreeItem,
            row.label,
            true,
            Some(row.active),
        );
        if row.locked {
            record_lock_annotation(self.ui, row.label);
        }
        clicked
    }

    fn menu(
        &mut self,
        row: &Row<'_>,
        views: &[GuiPartDesignView],
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.ui.is_window_appearing() {
            row.label.clone_into(&mut self.ui_state.rename_buffer);
        }
        let free = !self.state.transaction_open;
        if crate::accessibility::menu_item_enabled(self.ui, "Activate", free && !row.active) {
            actions.push(self.action(row.activate.clone()));
        }
        if crate::accessibility::menu_item_enabled(self.ui, row.copy_label, free) {
            self.arm_copy_rename(row, views);
            actions.push(self.action(row.copy.clone()));
        }
        self.menu_extras(row, free, actions);
    }

    fn menu_extras(&mut self, row: &Row<'_>, free: bool, actions: &mut Vec<GuiShellAction>) {
        if row.kind == RepresentationKind::PartView {
            crate::accessibility::menu_item_enabled(self.ui, "Edit View", false);
        }
        if row.renamable && free {
            self.rename_field(row, actions);
        }
    }

    fn arm_copy_rename(&mut self, row: &Row<'_>, all_views: &[GuiPartDesignView]) {
        if row.kind == RepresentationKind::PartView {
            self.ui_state.pending_new_view_ids = Some(all_views.iter().map(|v| v.id).collect());
        }
    }

    fn rename_field(&mut self, row: &Row<'_>, actions: &mut Vec<GuiShellAction>) {
        let entered = self
            .ui
            .input_text("Rename", &mut self.ui_state.rename_buffer)
            .enter_returns_true(true)
            .build();
        crate::accessibility::record_input(self.ui, "Rename", &self.ui_state.rename_buffer, true);
        if !entered {
            return;
        }
        if self.ui_state.rename_buffer != row.label {
            let name = self.ui_state.rename_buffer.clone();
            actions.push(self.action((row.rename)(row.id, name)));
        }
        self.ui.close_current_popup();
    }

    fn view_menu(
        &mut self,
        view: &GuiPartDesignView,
        bodies: &[crate::GuiBrowserBody],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let free = !self.state.transaction_open;
        let document = self.state.document.unwrap_or(0);
        if crate::accessibility::menu_item_enabled(self.ui, "Save Camera", free && !view.locked) {
            actions.push(self.action(GuiBrowserChoice::SavePartViewCamera(view.id)));
        }
        draw_camera_view_submenu(self.ui, document, view, free, actions);
        draw_annotation_scale_submenu(self.ui, view, free, self.ui_state);
        self.view_option_items(view, free, actions);
        self.view_bulk_visibility_items(view, bodies, free, actions);
    }

    fn view_option_items(
        &self,
        view: &GuiPartDesignView,
        free: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let lock_item = self.ui.menu_row_config("Lock").selected(view.locked);
        if lock_item.enabled(free && view.id != 1).build() {
            actions.push(self.action(GuiBrowserChoice::LockPartView {
                id: view.id,
                locked: !view.locked,
            }));
        }
        self.ui
            .menu_row_config("Publish")
            .selected(view.published)
            .enabled(free)
            .build();
    }

    fn view_bulk_visibility_items(
        &self,
        view: &GuiPartDesignView,
        bodies: &[crate::GuiBrowserBody],
        free: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        for (label, visible) in [("All Visible", true), ("All Hidden", false)] {
            if crate::accessibility::menu_item_enabled(self.ui, label, free && view.active) {
                for body in bodies {
                    actions.push(self.action(GuiBrowserChoice::BodyVisible {
                        key: body.key.clone(),
                        visible,
                    }));
                }
            }
        }
    }

    fn action(&self, choice: GuiBrowserChoice) -> GuiShellAction {
        GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        }
    }
}
