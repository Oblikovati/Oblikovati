// SPDX-License-Identifier: GPL-2.0-only
//! The placed components of an assembly in the Model Browser (#4308).

use crate::accessible_controls::AccessibleControls;
use crate::browser::browser_art;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{
    GuiBrowserChoice, GuiBrowserOccurrence, GuiCommandState, GuiModelBrowser, GuiShellAction,
};
use imgui::{Condition, MouseButton, StyleColor, Ui};

/// The accessible name of the picture of a component without a file.
pub(crate) const VIRTUAL_COMPONENT: &str = "Virtual Component";
pub(super) const PROBLEM: [f32; 4] = [0.95, 0.60, 0.15, 1.0];

/// One frame of the component rows.
pub(crate) struct ComponentRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
    pub browser: &'a GuiModelBrowser,
    /// Set for the one frame after Expand All or Collapse All.
    pub expansion: Option<bool>,
    pub icons: Option<&'a GuiRibbonIcons>,
}

/// The space before the name of a row for its picture.
const ICON_SPACE: &str = "    ";

impl ComponentRows<'_> {
    pub(crate) fn draw(&self, rows: &[GuiBrowserOccurrence], actions: &mut Vec<GuiShellAction>) {
        self.draw_where(rows, |_| true, actions);
    }

    /// The rows whose place in `rows` the caller wants.
    pub(super) fn draw_where(
        &self,
        rows: &[GuiBrowserOccurrence],
        is_wanted: impl Fn(usize) -> bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let rows = rows.iter().enumerate();
        for (index, row) in rows.filter(|(index, _)| is_wanted(*index)) {
            // Each document has its own open branches; a document that opens again has none.
            let document = row.path.first().map_or(0, |(document, ..)| *document);
            let _id = self.ui.push_id(format!("component-{document}-{index}"));
            self.row(row, actions);
        }
    }

    fn push_row_node(
        &self,
        row: &GuiBrowserOccurrence,
        selected: bool,
    ) -> Option<imgui::TreeNodeToken<'_>> {
        let faded = row.suppressed || row.hidden || row.disabled;
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let _style = faded.then(|| self.ui.push_style_color(StyleColor::Text, color));
        let space = if row.virtual_ { ICON_SPACE } else { "" };
        let node = self
            .ui
            .tree_node_config(format!("{space}{}", row.name))
            .open_on_arrow(true)
            .leaf(is_leaf(row))
            .selected(selected);
        match self.expansion {
            Some(open) => node.opened(open, Condition::Always).push(),
            None => node.push(),
        }
    }

    fn row(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let selected = self.browser.selected_occurrence.as_ref() == Some(&row.path);
        let token = self.push_row_node(row, selected);
        crate::accessibility::record_last_item_checked(
            self.ui,
            crate::GuiAccessibleRole::TreeItem,
            &row.name,
            true,
            Some(selected),
        );
        if self.ui.is_item_clicked() && !self.ui.is_item_toggled_open() {
            actions.push(self.action(self.clicked(row)));
        }
        self.draw_row_decorations(row, actions);
        if let Some(_children) = token {
            self.draw_row_children(row, actions);
        }
    }

    fn draw_row_children(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        if !row.model_state.is_empty() {
            self.document_branches(row, actions);
        }
        self.ucs_rows(row, actions);
        self.relationships(&row.relationships, actions);
        self.draw(&row.children, actions);
    }

    fn draw_row_decorations(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        self.virtual_icon(row);
        self.menu(row, actions);
        if let Some(problem) = &row.error {
            self.ui.same_line();
            self.ui.colored_text(PROBLEM, problem);
        }
    }

    /// A component without a file has a picture, because its name looks as the one of a part.
    fn virtual_icon(&self, row: &GuiBrowserOccurrence) {
        let (true, Some(icons)) = (row.virtual_, self.icons) else {
            return;
        };
        let [x, y] = browser_art::tree_label_anchor(self.ui);
        browser_art::row_icon(self.ui, icons, IconGlyph::VirtualComponent, [x, y]);
        let bounds = [x, y, x + 16., self.ui.item_rect_max()[1]];
        let role = crate::GuiAccessibleRole::StaticText;
        crate::accessibility::record_widget(role, VIRTUAL_COMPONENT, bounds, true, false);
    }

    /// The branches of the document of a component. The model state only shows, because it changes
    /// with the document itself.
    fn document_branches(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        if let Some(_states) = self.branch("Representations") {
            let state = format!("Model State: {}", row.model_state);
            let _disabled = self.ui.begin_disabled(true);
            drop(self.ui.tree_node_config(&state).leaf(true).push());
            crate::accessibility::record_tree_item(self.ui, &state, false);
        }
        if let Some(_origin) = self.branch("Origin") {
            self.origin_rows(row, actions);
        }
    }

    /// The origin of a component is geometry for a constraint. The API has no path into a
    /// subassembly, thus only a component of the open assembly gives it.
    fn origin_rows(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let owned = row.path.len() == 1;
        for item in oblikovati_command_core::OriginItem::ALL {
            let name = item.label();
            let _disabled = self.ui.begin_disabled(!owned);
            drop(self.ui.tree_node_config(name).leaf(true).push());
            let pressed = owned && self.ui.is_item_clicked();
            let label = format!("{name} ({})", row.name);
            crate::accessibility::record_tree_item(self.ui, &label, owned);
            if pressed {
                let path = row.path.clone();
                actions.push(self.action(GuiBrowserChoice::OccurrenceOrigin { path, item }));
            }
        }
    }

    /// User Coordinate Systems authored in a component's part document (#4433).
    fn ucs_rows(&self, row: &GuiBrowserOccurrence, actions: &mut Vec<GuiShellAction>) {
        let owned = row.path.len() == 1;
        for (id, name) in &row.ucs {
            let _id = self.ui.push_id(format!("ucs-{}", id.0));
            let _disabled = self.ui.begin_disabled(!owned);
            drop(self.ui.tree_node_config(name).leaf(true).push());
            let pressed = owned && self.ui.is_item_clicked();
            crate::accessibility::record_tree_item(self.ui, name, owned);
            if pressed {
                let path = row.path.clone();
                actions.push(self.action(GuiBrowserChoice::OccurrenceUcs { path, id: *id }));
            }
        }
    }

    fn branch(&self, name: &str) -> Option<imgui::TreeNodeToken<'_>> {
        let is_state = name == "Representations";
        let node = self.ui.tree_node_config(name).default_open(is_state);
        let token = match self.expansion {
            Some(open) => node.opened(open, Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(self.ui, name, true);
        token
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

fn is_leaf(row: &GuiBrowserOccurrence) -> bool {
    row.model_state.is_empty()
        && row.ucs.is_empty()
        && row.children.is_empty()
        && row.relationships.is_empty()
}
