// SPDX-License-Identifier: GPL-2.0-only
//! The component patterns of an assembly in the Model Browser, with the menu of an element (#4433).

use super::browser_components::ComponentRows;
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiBrowserChoice, GuiComponentPattern, GuiPatternChoice, GuiPatternElement,
    GuiShellAction,
};
use imgui::{MouseButton, StyleColor, TreeNodeToken};

impl ComponentRows<'_> {
    /// The components that no pattern owns, and then the patterns with their components.
    pub(crate) fn components_and_patterns(&self, actions: &mut Vec<GuiShellAction>) {
        let patterns = &self.browser.component_patterns;
        let elements = patterns.iter().flat_map(|pattern| &pattern.elements);
        let owned = elements.filter(|element| !element.independent);
        let owned: Vec<usize> = owned
            .flat_map(|element| element.occurrences.iter().copied())
            .collect();
        self.draw_where(
            &self.browser.occurrences,
            |index| !owned.contains(&index),
            actions,
        );
        for pattern in patterns {
            let _id = self.ui.push_id(format!("component-pattern-{}", pattern.id));
            self.component_pattern(pattern, actions);
        }
    }

    fn component_pattern(&self, row: &GuiComponentPattern, actions: &mut Vec<GuiShellAction>) {
        let token = self.pattern_node(&row.name, (false, !row.lost.is_empty()));
        let is_double = self.ui.is_mouse_double_clicked(MouseButton::Left);
        let on_arrow = self.ui.is_item_toggled_open();
        if self.ui.is_item_hovered() && is_double && !on_arrow {
            actions.push(self.pattern_action(row.id, GuiPatternChoice::Edit));
        }
        if !row.lost.is_empty() {
            self.ui.muted_text(&row.lost);
        }
        if let Some(_elements) = token {
            for element in &row.elements {
                let _id = self.ui.push_id(format!("element-{}", element.index));
                self.pattern_element(row.id, element, actions);
            }
        }
    }

    fn pattern_element(
        &self,
        pattern: u64,
        element: &GuiPatternElement,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let name = format!("Element:{}", element.index + 1);
        let token = self.pattern_node(&name, (element.independent, element.suppressed));
        self.pattern_element_menu(pattern, element, actions);
        let Some(_components) = token.filter(|_| !element.independent) else {
            return;
        };
        for index in &element.occurrences {
            if let Some(own) = self.browser.occurrences.get(*index) {
                self.draw(std::slice::from_ref(own), actions);
            }
        }
    }

    fn pattern_node(
        &self,
        name: &str,
        (is_leaf, faded): (bool, bool),
    ) -> Option<TreeNodeToken<'_>> {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let style = faded.then(|| self.ui.push_style_color(StyleColor::Text, color));
        let node = self.ui.tree_node_config(name).open_on_arrow(true);
        let node = node.leaf(is_leaf);
        let token = match self.expansion {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        };
        drop(style);
        crate::accessibility::record_last_item(self.ui, GuiAccessibleRole::TreeItem, name, !faded);
        token
    }

    /// The first element is the component that the user selected; it does not leave its pattern.
    fn pattern_element_menu(
        &self,
        pattern: u64,
        element: &GuiPatternElement,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        let can_change = !self.state.transaction_open && element.index > 0;
        let sup_ok = can_change && !element.independent;
        if self
            .ui
            .menu_row_config("Suppress")
            .selected(element.suppressed)
            .enabled(sup_ok)
            .build()
        {
            actions.push(self.pattern_action(
                pattern,
                GuiPatternChoice::Suppress(element.index, !element.suppressed),
            ));
        }
        if !element.suppressed
            && self
                .ui
                .menu_row_config("Independent")
                .selected(element.independent)
                .enabled(can_change)
                .build()
        {
            actions.push(self.pattern_action(
                pattern,
                GuiPatternChoice::Independent(element.index, !element.independent),
            ));
        }
    }

    fn pattern_action(&self, id: u64, choice: GuiPatternChoice) -> GuiShellAction {
        self.action(GuiBrowserChoice::ComponentPattern { id, choice })
    }
}
