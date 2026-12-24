// SPDX-License-Identifier: GPL-2.0-only
//! The model states and the design views of a part in the Model Browser (#4308).

use super::view_models::part_views::{GuiModelStateMember, GuiPartDesignView};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{Condition, MouseButton, Ui};

/// One frame of the two branches; `name` is the text in the Rename field of the open menu.
pub(crate) struct RepresentationRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
    pub expansion: Option<bool>,
    /// The View branch is open when it is drawn for the first time.
    pub views_open: bool,
    pub name: &'a mut String,
}

/// What one row shows and what its commands ask for.
struct Row<'a> {
    label: &'a str,
    active: bool,
    /// The host keeps the names of the rows that each part has.
    renamable: bool,
    activate: GuiBrowserChoice,
    copy: GuiBrowserChoice,
    rename: fn(u64, String) -> GuiBrowserChoice,
    id: u64,
}

impl<'a> RepresentationRows<'a> {
    pub(crate) fn draw(&mut self, browser: &GuiModelBrowser, actions: &mut Vec<GuiShellAction>) {
        if let Some(states) = &browser.model_states
            && let Some(_branch) = self.branch("Model State", false)
        {
            for member in states.list() {
                let active = member.id == states.active_id;
                self.row(&state_row(member, active), None, actions);
            }
        }
        if !browser.ipart_members.is_empty() {
            self.ipart_table(&browser.ipart_members, actions);
        }
        if let Some(views) = &browser.part_design_views
            && let Some(_branch) = self.branch("View", self.views_open)
        {
            for view in views.list() {
                self.row(&view_row(view), Some(view), actions);
            }
        }
    }

    /// The members of an iPart; the menu of the branch opens the table (#4424).
    fn ipart_table(&self, members: &[(u64, String, bool)], actions: &mut Vec<GuiShellAction>) {
        let ui = self.ui;
        let branch = self.branch("Table", false);
        let free = !self.state.transaction_open;
        if let Some(_menu) = ui.begin_popup_context_item()
            && crate::accessibility::menu_item_enabled(ui, "Edit Table", free)
        {
            actions.push(GuiShellAction::Command("Manage.CreateIPart"));
        }
        if branch.is_none() {
            return;
        }
        for (id, name, active) in members {
            let _id = ui.push_id(format!("ipart-member-{id}"));
            let mark = if *active { " (Active)" } else { "" };
            let row = ui.choice_row_config(format!("{name}{mark}###row"));
            row.selected(*active).build();
            let mut activate =
                ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left);
            if let Some(_menu) = ui.begin_popup_context_item() {
                activate |=
                    crate::accessibility::menu_item_enabled(ui, "Activate", free && !active);
            }
            if activate && !active {
                actions.push(self.action(GuiBrowserChoice::ActivateIpartMember(*id)));
            }
        }
    }

    fn branch(&self, label: &str, open: bool) -> Option<imgui::TreeNodeToken<'a>> {
        let ui: &'a Ui = self.ui;
        let node = ui.tree_node_config(label).default_open(open);
        let token = match self.expansion {
            Some(open) => node.opened(open, Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, label, true);
        token
    }

    fn row(
        &mut self,
        row: &Row<'_>,
        view: Option<&GuiPartDesignView>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ui = self.ui;
        let _id = ui.push_id(format!("representation-{}", row.id));
        let mark = if row.active { " (Active)" } else { "" };
        let text = format!("{}{mark}###row", row.label);
        ui.choice_row_config(text).selected(row.active).build();
        crate::accessibility::record_tree_item(ui, row.label, true);
        let opened = ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left);
        if opened && !row.active {
            actions.push(self.action(row.activate.clone()));
        }
        if let Some(_menu) = ui.begin_popup_context_item() {
            self.menu(row, actions);
            if let Some(view) = view {
                self.view_menu(view, actions);
            }
        }
    }

    fn menu(&mut self, row: &Row<'_>, actions: &mut Vec<GuiShellAction>) {
        if self.ui.is_window_appearing() {
            row.label.clone_into(self.name);
        }
        let free = !self.state.transaction_open;
        if crate::accessibility::menu_item_enabled(self.ui, "Activate", free && !row.active) {
            actions.push(self.action(row.activate.clone()));
        }
        if crate::accessibility::menu_item_enabled(self.ui, "Duplicate", free) {
            actions.push(self.action(row.copy.clone()));
        }
        if row.renamable && free {
            self.rename_field(row, actions);
        }
    }

    fn rename_field(&mut self, row: &Row<'_>, actions: &mut Vec<GuiShellAction>) {
        let entered = self
            .ui
            .input_text("Rename", self.name)
            .enter_returns_true(true)
            .build();
        crate::accessibility::record_input(self.ui, "Rename", self.name, true);
        if !entered {
            return;
        }
        if self.name != row.label {
            actions.push(self.action((row.rename)(row.id, self.name.clone())));
        }
        self.ui.close_current_popup();
    }

    fn view_menu(&self, view: &GuiPartDesignView, actions: &mut Vec<GuiShellAction>) {
        let free = !self.state.transaction_open;
        if crate::accessibility::menu_item_enabled(self.ui, "Save Camera", free && !view.locked) {
            actions.push(self.action(GuiBrowserChoice::SavePartViewCamera(view.id)));
        }
        let item = self.ui.menu_row_config("Lock").selected(view.locked);
        let chosen = item.enabled(free).build();
        crate::accessibility::record_list_item(self.ui, "Lock", free);
        if chosen {
            actions.push(self.action(GuiBrowserChoice::LockPartView {
                id: view.id,
                locked: !view.locked,
            }));
        }
    }

    fn action(&self, choice: GuiBrowserChoice) -> GuiShellAction {
        GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        }
    }
}

fn state_row(member: &GuiModelStateMember, active: bool) -> Row<'_> {
    Row {
        label: &member.name,
        active,
        renamable: !member.primary,
        activate: GuiBrowserChoice::ActivateModelState(member.id),
        copy: GuiBrowserChoice::CopyModelState(member.id),
        rename: |id, name| GuiBrowserChoice::RenameModelState { id, name },
        id: member.id,
    }
}

fn view_row(view: &GuiPartDesignView) -> Row<'_> {
    Row {
        label: &view.name,
        active: view.active,
        renamable: !view.built_in,
        activate: GuiBrowserChoice::ActivatePartView(view.id),
        copy: GuiBrowserChoice::CopyPartView(view.id),
        rename: |id, name| GuiBrowserChoice::RenamePartView { id, name },
        id: view.id,
    }
}
