// SPDX-License-Identifier: GPL-2.0-only
//! The features of an assembly in the Model Browser, with their menu (#4428).

use super::browser_components::{ComponentRows, PROBLEM};
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiAssemblyFeature, GuiAssemblyFeatureChoice, GuiBrowserChoice,
    GuiShellAction,
};
use imgui::{MouseButton, StyleColor};

impl ComponentRows<'_> {
    pub(crate) fn assembly_features(
        &self,
        rows: &[GuiAssemblyFeature],
        actions: &mut Vec<GuiShellAction>,
    ) {
        for row in rows {
            let _id = self.ui.push_id(format!("assembly-feature-{}", row.id));
            self.assembly_feature(row, actions);
        }
    }

    fn assembly_feature(&self, row: &GuiAssemblyFeature, actions: &mut Vec<GuiShellAction>) {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let style = row
            .suppressed
            .then(|| self.ui.push_style_color(StyleColor::Text, color));
        drop(self.ui.tree_node_config(&row.name).leaf(true).push());
        drop(style);
        let state = if row.suppressed { "suppressed" } else { "" };
        crate::declarative::accessible_values::record_last_value(
            self.ui,
            GuiAccessibleRole::TreeItem,
            &row.name,
            state,
            true,
        );
        self.handle_feature_row(row, actions);
    }

    fn handle_feature_row(&self, row: &GuiAssemblyFeature, actions: &mut Vec<GuiShellAction>) {
        if self.ui.is_item_hovered() && self.ui.is_mouse_double_clicked(MouseButton::Left) {
            actions.push(self.feature_action(row, GuiAssemblyFeatureChoice::Edit));
        }
        self.assembly_feature_menu(row, actions);
        if let Some(problem) = &row.problem {
            self.ui.same_line();
            self.ui.colored_text(PROBLEM, problem);
        }
    }

    fn assembly_feature_menu(&self, row: &GuiAssemblyFeature, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        let can_change = !self.state.transaction_open;
        let edit = self.ui.menu_row_config("Edit Feature");
        if edit.enabled(can_change).build() {
            actions.push(self.feature_action(row, GuiAssemblyFeatureChoice::Edit));
        }
        let suppress = self.ui.menu_row_config("Suppress").selected(row.suppressed);
        if suppress.enabled(can_change).build() {
            let choice = GuiAssemblyFeatureChoice::Suppress(!row.suppressed);
            actions.push(self.feature_action(row, choice));
        }
    }

    fn feature_action(
        &self,
        row: &GuiAssemblyFeature,
        choice: GuiAssemblyFeatureChoice,
    ) -> GuiShellAction {
        let id = row.id;
        self.action(GuiBrowserChoice::AssemblyFeature { id, choice })
    }
}
