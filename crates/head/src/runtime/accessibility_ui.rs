// SPDX-License-Identifier: GPL-2.0-only
//! Map real rendered `GuiFrameOutput::accessible_widgets` into AccessKit `UiAccessibleNode`s (#4301).

use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget};
use std::collections::BTreeSet;

/// Upper bound on published UI accessibility nodes so AT-SPI updates remain responsive.
pub(crate) const MAX_UI_ACCESSIBLE_NODES: usize = 512;

pub(crate) struct UiNodeCollector {
    nodes: Vec<UiAccessibleNode>,
    seen: BTreeSet<(String, [i32; 4])>,
}

impl UiNodeCollector {
    pub(crate) fn new() -> Self {
        Self {
            nodes: Vec::new(),
            seen: BTreeSet::new(),
        }
    }

    pub(crate) fn push(&mut self, name: &str, role: Role, bounds: [f64; 4]) {
        self.push_with_state(name, role, bounds, true, None);
    }

    pub(super) fn push_with_state(
        &mut self,
        name: &str,
        role: Role,
        bounds: [f64; 4],
        enabled: bool,
        checked: Option<bool>,
    ) {
        let trimmed = name.trim();
        if trimmed.is_empty() || self.nodes.len() >= MAX_UI_ACCESSIBLE_NODES {
            return;
        }
        if bounds[2] <= bounds[0] || bounds[3] <= bounds[1] {
            return;
        }
        if !self
            .seen
            .insert((trimmed.to_owned(), quantize_bounds(bounds)))
        {
            return;
        }
        self.nodes.push(UiAccessibleNode {
            name: trimmed.to_owned(),
            role,
            bounds,
            enabled,
            checked,
        });
    }

    pub(crate) fn finish(self) -> Vec<UiAccessibleNode> {
        self.nodes
    }
}

/// Convert real rendered [`GuiAccessibleWidget`] bounds from `GuiFrameOutput` into AccessKit nodes.
pub(crate) fn collect_gui_widgets_ui_nodes(
    widgets: &[GuiAccessibleWidget],
) -> Vec<UiAccessibleNode> {
    let mut out = UiNodeCollector::new();
    for widget in widgets {
        out.push_with_state(
            &widget.label,
            map_accessible_role(widget.role, widget.checked),
            widget.bounds.map(f64::from),
            widget.enabled,
            widget.checked,
        );
    }
    out.finish()
}

fn map_accessible_role(role: GuiAccessibleRole, checked: Option<bool>) -> Role {
    match role {
        GuiAccessibleRole::Button => Role::Button,
        GuiAccessibleRole::Tab => Role::Tab,
        GuiAccessibleRole::TreeItem => Role::TreeItem,
        GuiAccessibleRole::Dialog => Role::Dialog,
        GuiAccessibleRole::StaticText => Role::Label,
        GuiAccessibleRole::TextInput => Role::TextInput,
        GuiAccessibleRole::CheckBox => Role::CheckBox,
        GuiAccessibleRole::RadioButton => Role::RadioButton,
        GuiAccessibleRole::ListItem if checked.is_some() => Role::MenuItemCheckBox,
        GuiAccessibleRole::ListItem => Role::MenuItem,
        GuiAccessibleRole::StatusBar => Role::Status,
        GuiAccessibleRole::Toolbar => Role::Toolbar,
    }
}

fn quantize_bounds(bounds: [f64; 4]) -> [i32; 4] {
    bounds.map(|v| v.round() as i32)
}
