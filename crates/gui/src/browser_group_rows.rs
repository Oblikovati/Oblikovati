// SPDX-License-Identifier: GPL-2.0-only
//! The groups of bodies in the Model Browser (#4405).

use super::BrowserTree;
use crate::{
    GuiBrowserChoice, GuiShellAction, application::workspace_layout::browser_view::BrowserView,
};

impl BrowserTree<'_> {
    /// A click on the row of a group picks its members; a click on the arrow only opens the row.
    pub(super) fn groups(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        for group in &self.browser.groups {
            let _id = self.ui.push_id(format!("group-{}", group.name));
            let node = self.branch(&group.name, true);
            if self.ui.is_item_clicked() && !self.ui.is_item_toggled_open() {
                actions.push(GuiShellAction::BrowserChoice {
                    document: self.state.document.unwrap_or(0),
                    choice: GuiBrowserChoice::Group(group.name.clone()),
                });
            }
            let Some(_members) = node else {
                continue;
            };
            for body in &group.members {
                self.body(body, self.expansion, view, actions);
            }
        }
    }
}
