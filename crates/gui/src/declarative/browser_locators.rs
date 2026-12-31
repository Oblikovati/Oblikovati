// SPDX-License-Identifier: GPL-2.0-only
//! The measurement locators of a part in the Model Browser (#4405).

use crate::accessibility::record_last_item_checked;
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::double_clicked;
use crate::{GuiAccessibleRole, GuiBrowserChoice, GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

pub(crate) const BRANCH: &str = "Locators";

/// One locator of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiBrowserLocator {
    pub id: u64,
    pub name: String,
    pub visible: bool,
    /// Its values, then its ends with their places.
    pub details: Vec<String>,
    /// Why it has no value now.
    pub problem: Option<String>,
    pub selected: bool,
}

/// Example: `LocatorRows { ui, state, name }.draw(&browser.locators, actions)` below the branch.
pub(crate) struct LocatorRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
    /// The name that the user types in the open menu.
    pub name: &'a mut String,
}

impl LocatorRows<'_> {
    pub(crate) fn draw(
        &mut self,
        locators: &[GuiBrowserLocator],
        actions: &mut Vec<GuiShellAction>,
    ) {
        for locator in locators {
            let _id = self.ui.push_id(format!("locator-{}", locator.id));
            self.row(locator, actions);
        }
    }

    fn row(&mut self, locator: &GuiBrowserLocator, actions: &mut Vec<GuiShellAction>) {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let faded = (!locator.visible).then(|| self.ui.push_style_color(StyleColor::Text, color));
        let label = format!("{}###locator", locator.name);
        let node = self.ui.tree_node_config(&label).default_open(true);
        let node = node.selected(locator.selected).push();
        drop(faded);
        self.report_row(locator);
        let is_opened = self.ui.is_item_hovered() && double_clicked(self.ui);
        if is_opened && !self.state.transaction_open {
            actions.push(self.action(GuiBrowserChoice::EditLocator(locator.id)));
        }
        self.menu(locator, actions);
        if node.is_some() {
            for detail in locator.details.iter().chain(&locator.problem) {
                self.ui.bullet_line(detail);
                crate::accessibility::record_tree_item(self.ui, detail, true);
            }
        }
    }

    /// Tell the name of the drawn row, and if the locator is selected.
    fn report_row(&self, locator: &GuiBrowserLocator) {
        let (role, picked) = (GuiAccessibleRole::TreeItem, Some(locator.selected));
        record_last_item_checked(self.ui, role, &locator.name, true, picked);
    }

    fn menu(&mut self, locator: &GuiBrowserLocator, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        let enabled = !self.state.transaction_open;
        self.visibility_row(locator, actions);
        if self.ui.menu_row_config("Edit").enabled(enabled).build() {
            actions.push(self.action(GuiBrowserChoice::EditLocator(locator.id)));
        }
        if self.ui.menu_row_config("Delete").enabled(enabled).build() {
            actions.push(self.action(GuiBrowserChoice::DeleteLocator(locator.id)));
        }
        if enabled {
            self.name_field(locator, actions);
        }
    }

    fn visibility_row(&self, locator: &GuiBrowserLocator, actions: &mut Vec<GuiShellAction>) {
        let row = self.ui.menu_row_config("Visibility");
        let row = row.enabled(!self.state.transaction_open);
        if row.selected(locator.visible).build() {
            let (id, visible) = (locator.id, !locator.visible);
            actions.push(self.action(GuiBrowserChoice::LocatorVisible { id, visible }));
        }
    }

    fn name_field(&mut self, locator: &GuiBrowserLocator, actions: &mut Vec<GuiShellAction>) {
        if self.ui.is_window_appearing() {
            locator.name.clone_into(self.name);
        }
        let field = self.ui.input_text("Rename", self.name);
        let entered = field.enter_returns_true(true).build();
        crate::accessibility::record_input(self.ui, "Rename", self.name, true);
        if !entered {
            return;
        }
        if *self.name != locator.name {
            let (id, name) = (locator.id, self.name.clone());
            actions.push(self.action(GuiBrowserChoice::RenameLocator { id, name }));
        }
        self.ui.close_current_popup();
    }

    fn action(&self, choice: GuiBrowserChoice) -> GuiShellAction {
        GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        }
    }
}
