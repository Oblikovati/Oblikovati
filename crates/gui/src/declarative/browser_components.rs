// SPDX-License-Identifier: GPL-2.0-only
//! The placed components of an assembly in the Model Browser (#4308).

use crate::{
    GuiBrowserChoice, GuiBrowserOccurrence, GuiCommandState, GuiModelBrowser, GuiShellAction,
};
use imgui::{Condition, MouseButton, StyleColor, Ui};

/// One frame of the component rows.
pub(crate) struct ComponentRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
    pub browser: &'a GuiModelBrowser,
    /// Set for the one frame after Expand All or Collapse All.
    pub expansion: Option<bool>,
}

impl ComponentRows<'_> {
    pub(crate) fn draw(&self, rows: &[GuiBrowserOccurrence], actions: &mut Vec<GuiShellAction>) {
        for (index, row) in rows.iter().enumerate() {
            let _id = self.ui.push_id(format!("component-{index}"));
            self.row(row, actions);
        }
    }

    fn row(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let faded = row.suppressed || row.hidden || row.disabled;
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let style = faded.then(|| self.ui.push_style_color(StyleColor::Text, color));
        let node = self
            .ui
            .tree_node_config(&row.name)
            .open_on_arrow(true)
            .leaf(row.children.is_empty() && row.relationships.is_empty())
            .selected(self.browser.selected_occurrence.as_ref() == Some(&row.path));
        let token = match self.expansion {
            Some(open) => node.opened(open, Condition::Always).push(),
            None => node.push(),
        };
        drop(style);
        crate::accessibility::record_tree_item(self.ui, &row.name, true);
        if self.ui.is_item_clicked() && !self.ui.is_item_toggled_open() {
            actions.push(self.action(self.clicked(row)));
        }
        self.menu(row, actions);
        if let Some(_children) = token {
            relationship_rows(self.ui, &row.relationships);
            self.draw(&row.children, actions);
        }
    }

    /// The second press of a double click edits the component; the first one selected it.
    fn clicked(&self, row: &GuiBrowserOccurrence) -> GuiBrowserChoice {
        let path = row.path.clone();
        if self.ui.is_mouse_double_clicked(MouseButton::Left) {
            GuiBrowserChoice::EditOccurrence(path)
        } else {
            GuiBrowserChoice::Occurrence(path)
        }
    }

    pub(super) fn action(&self, choice: GuiBrowserChoice) -> GuiShellAction {
        GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        }
    }
}

/// Constraints and joints by name; example: in the Relationships folder of an assembly.
pub(crate) fn relationship_rows(ui: &Ui, names: &[String]) {
    for name in names {
        ui.bullet_text(name);
        crate::accessibility::record_tree_item(ui, name, true);
    }
}
