// SPDX-License-Identifier: GPL-2.0-only
//! The constraints and joints of an assembly in the Model Browser, with their menu (#4433).

use super::browser_components::ComponentRows;
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiBrowserChoice, GuiBrowserRelationship, GuiRelationshipChoice,
    GuiShellAction,
};
use imgui::{MouseButton, StyleColor};

/// Commands that this version does not have; they stay visible and disabled.
const LATER_ROWS: [&str; 1] = ["Recover"];

impl ComponentRows<'_> {
    /// Constraints and joints; example: in the Relationships folder of an assembly.
    pub(crate) fn relationships(
        &self,
        rows: &[GuiBrowserRelationship],
        actions: &mut Vec<GuiShellAction>,
    ) {
        for row in rows {
            let _id = self.ui.push_id(format!("{:?}", row.id));
            self.relationship(row, actions);
        }
    }

    fn relationship(&self, row: &GuiBrowserRelationship, actions: &mut Vec<GuiShellAction>) {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let faded = row.suppressed || !row.healthy;
        let style = faded.then(|| self.ui.push_style_color(StyleColor::Text, color));
        let node = self.ui.tree_node_config(shown_text(row));
        drop(node.leaf(true).push());
        drop(style);
        crate::declarative::accessible_values::record_last_value(
            self.ui,
            GuiAccessibleRole::TreeItem,
            &row.name,
            &shown_value(row),
            !row.suppressed,
        );
        let is_double = self.ui.is_mouse_double_clicked(MouseButton::Left);
        if self.ui.is_item_hovered() && is_double {
            actions.push(self.relationship_action(row, GuiRelationshipChoice::Edit));
        }
        self.relationship_menu(row, actions);
        if row.shown {
            // The mark tells which relationship has its glyph in the view.
            self.ui.same_line();
            self.ui.plain_text("[V]");
        }
    }

    fn relationship_menu(&self, row: &GuiBrowserRelationship, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        let can_change = !self.state.transaction_open;
        let entries = change_entries(row, can_change).into_iter();
        let entries = entries.chain(joint_entries(row, can_change));
        let delete = entry("Delete", can_change, GuiRelationshipChoice::Delete);
        for entry in entries.chain([delete]) {
            let config = self.ui.menu_row_config(entry.label).selected(entry.checked);
            if config.enabled(entry.enabled).build() {
                actions.push(self.relationship_action(row, entry.choice));
            }
        }
        self.ui.separator();
        for label in LATER_ROWS {
            self.ui.menu_row_config(label).enabled(false).build();
        }
    }

    fn relationship_action(
        &self,
        row: &GuiBrowserRelationship,
        choice: GuiRelationshipChoice,
    ) -> GuiShellAction {
        self.action(GuiBrowserChoice::Relationship { id: row.id, choice })
    }
}

/// One row of the menu, with the choice that it sends.
struct MenuEntry {
    label: &'static str,
    checked: bool,
    enabled: bool,
    choice: GuiRelationshipChoice,
}

fn entry(label: &'static str, enabled: bool, choice: GuiRelationshipChoice) -> MenuEntry {
    switch(label, false, enabled, choice)
}

fn switch(
    label: &'static str,
    checked: bool,
    enabled: bool,
    choice: GuiRelationshipChoice,
) -> MenuEntry {
    MenuEntry {
        label,
        checked,
        enabled,
        choice,
    }
}

/// The rows that a constraint and a joint have.
fn change_entries(row: &GuiBrowserRelationship, can_change: bool) -> Vec<MenuEntry> {
    use GuiRelationshipChoice::{Drive, Edit, Modify, OtherHalf, Repeat, Show, Suppress};
    let (suppressed, shown, other) = (row.suppressed, row.shown, row.other_half);
    let mut entries = vec![entry("Edit", can_change, Edit)];
    // A joint without a motion has no Drive at all.
    if row.drives || row.guards.is_none() {
        let can_drive = can_change && !suppressed && row.drives;
        entries.push(entry("Drive", can_drive, Drive));
    }
    let repeat = match row.guards {
        Some(_) => "Repeat Joint",
        None => "Repeat Constraint",
    };
    let half = OtherHalf(other.unwrap_or_default());
    entries.extend([
        entry("Modify", can_change && row.moves, Modify),
        switch("Suppress", suppressed, can_change, Suppress(!suppressed)),
        switch("Visibility", shown, can_change, Show(!shown)),
        entry("Other Half", other.is_some(), half),
        entry(repeat, can_change, Repeat),
    ]);
    entries
}

/// Only a joint has guards.
fn joint_entries(row: &GuiBrowserRelationship, can_change: bool) -> Vec<MenuEntry> {
    use GuiRelationshipChoice::{Lock, Protect};
    let Some(guards) = row.guards else {
        return Vec::new();
    };
    let (locked, protected) = (guards.locked, guards.protected);
    let can_guard = can_change && !row.suppressed && guards.has_motion;
    vec![
        switch("Lock", locked, can_guard, Lock(!locked)),
        switch("Protect", protected, can_guard, Protect(!protected)),
    ]
}

fn shown_text(row: &GuiBrowserRelationship) -> String {
    if row.value.is_empty() {
        return format!("{}{}", row.name, shown_value(row));
    }
    let conflict = conflict_mark(row);
    format!("{} ({}){conflict}", row.name, row.value)
}

/// The value with the mark, because a reader does not see the color or the text of the row.
fn shown_value(row: &GuiBrowserRelationship) -> String {
    format!("{}{}", row.value, conflict_mark(row))
}

const fn conflict_mark(row: &GuiBrowserRelationship) -> &'static str {
    if row.healthy { "" } else { " (conflict)" }
}
