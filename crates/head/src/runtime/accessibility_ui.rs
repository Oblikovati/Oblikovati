// SPDX-License-Identifier: GPL-2.0-only
//! Map real rendered `GuiFrameOutput::accessible_widgets` into AccessKit `UiAccessibleNode`s (#4301).

use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget};
use std::collections::BTreeSet;

/// Upper bound on published UI accessibility nodes so AT-SPI updates remain responsive.
pub(crate) const MAX_UI_ACCESSIBLE_NODES: usize = 512;

pub(super) struct UiNodeCollector {
    nodes: Vec<UiAccessibleNode>,
    seen: BTreeSet<(String, [i32; 4])>,
}

impl UiNodeCollector {
    pub(super) fn new() -> Self {
        Self {
            nodes: Vec::new(),
            seen: BTreeSet::new(),
        }
    }

    pub(super) fn push(&mut self, name: &str, role: Role, bounds: [f64; 4]) {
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

    pub(super) fn finish(self) -> Vec<UiAccessibleNode> {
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
        GuiAccessibleRole::ListItem if checked.is_some() => Role::MenuItemCheckBox,
        GuiAccessibleRole::ListItem => Role::MenuItem,
        GuiAccessibleRole::StatusBar => Role::Status,
        GuiAccessibleRole::Toolbar => Role::Toolbar,
    }
}

fn quantize_bounds(bounds: [f64; 4]) -> [i32; 4] {
    bounds.map(|v| v.round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collector_filters_empty_deduplicates_and_caps_at_max_nodes() {
        let mut out = UiNodeCollector::new();
        out.push("   ", Role::Label, [0.0, 0.0, 20.0, 12.0]);
        out.push("Degenerate", Role::Label, [10.0, 10.0, 10.0, 20.0]);
        out.push("Apply", Role::Button, [10.0, 20.0, 50.0, 34.0]);
        out.push("Apply", Role::Button, [10.0, 20.0, 50.0, 34.0]);
        for i in 0..(MAX_UI_ACCESSIBLE_NODES + 20) {
            let y = (i as f64) * 10.0;
            out.push(&format!("Item{i}"), Role::Label, [0.0, y, 50.0, y + 8.0]);
        }
        let nodes = out.finish();
        assert_eq!(nodes.len(), MAX_UI_ACCESSIBLE_NODES);
        assert_eq!(nodes[0].name, "Apply");
        assert_eq!(nodes[0].role, Role::Button);
    }

    #[test]
    fn gui_widgets_map_real_bounds_and_roles_without_hardcoded_constants() {
        let widgets = vec![
            GuiAccessibleWidget {
                role: GuiAccessibleRole::Toolbar,
                label: "Ribbon".into(),
                bounds: [0.0, 0.0, 1280.0, 145.0],
                enabled: true,
                focused: false,
                checked: None,
            },
            GuiAccessibleWidget {
                role: GuiAccessibleRole::Dialog,
                label: "Extrude".into(),
                bounds: [42.0, 150.0, 352.0, 570.0],
                enabled: true,
                focused: true,
                checked: None,
            },
            GuiAccessibleWidget {
                role: GuiAccessibleRole::StatusBar,
                label: "Ready".into(),
                bounds: [0.0, 776.0, 1280.0, 800.0],
                enabled: true,
                focused: false,
                checked: None,
            },
        ];
        let nodes = collect_gui_widgets_ui_nodes(&widgets);
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[0].role, Role::Toolbar);
        assert_eq!(nodes[0].bounds, [0.0, 0.0, 1280.0, 145.0]);
        assert_eq!(nodes[1].role, Role::Dialog);
        assert_eq!(nodes[1].bounds, [42.0, 150.0, 352.0, 570.0]);
        assert_eq!(nodes[2].role, Role::Status);
        assert_eq!(nodes[2].bounds, [0.0, 776.0, 1280.0, 800.0]);
    }
}
