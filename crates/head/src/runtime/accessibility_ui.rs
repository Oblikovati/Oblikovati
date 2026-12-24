// SPDX-License-Identifier: GPL-2.0-only
//! Map real rendered `GuiFrameOutput::accessible_widgets` into AccessKit `UiAccessibleNode`s (#4301).

use crate::accessibility::frame::UiAccessibleNode;
use accesskit::Role;
use oblikovati_gui::{GuiAccessibleRole, GuiAccessibleWidget};
use std::collections::BTreeSet;

/// Upper bound of the rows outside the visible part of their lists, so that AT-SPI stays responsive.
///
/// A widget on the screen has no limit: a long list must not remove the buttons below it (#4404).
pub(crate) const MAX_HIDDEN_NODES: usize = 512;

pub(crate) struct UiNodeCollector {
    nodes: Vec<UiAccessibleNode>,
    seen: BTreeSet<(String, [i32; 4])>,
    hidden: usize,
}

impl UiNodeCollector {
    pub(crate) fn new() -> Self {
        Self {
            nodes: Vec::new(),
            seen: BTreeSet::new(),
            hidden: 0,
        }
    }

    pub(crate) fn push(&mut self, name: &str, role: Role, bounds: [f64; 4]) {
        if is_hidden(bounds) {
            return;
        }
        self.push_node(UiAccessibleNode {
            name: name.to_owned(),
            role,
            bounds,
            enabled: true,
            checked: None,
            value: None,
            focused: false,
            modal: false,
        });
    }

    fn push_node(&mut self, mut node: UiAccessibleNode) {
        let bounds = node.bounds;
        node.name = node.name.trim().to_owned();
        let hidden = is_hidden(bounds);
        if node.name.is_empty() || (hidden && self.hidden >= MAX_HIDDEN_NODES) {
            return;
        }
        if self
            .seen
            .insert((node.name.clone(), quantize_bounds(bounds)))
        {
            self.hidden += usize::from(hidden);
            self.nodes.push(node);
        }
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
        out.push_node(UiAccessibleNode {
            name: widget.label.clone(),
            role: map_accessible_role(widget.role, widget.checked),
            bounds: widget.bounds.map(f64::from),
            enabled: widget.enabled,
            checked: widget.checked,
            value: widget.value.clone(),
            focused: widget.focused,
            modal: widget.role == GuiAccessibleRole::ModalDialog,
        });
    }
    out.finish()
}

fn map_accessible_role(role: GuiAccessibleRole, checked: Option<bool>) -> Role {
    match role {
        GuiAccessibleRole::Button => Role::Button,
        GuiAccessibleRole::Tab => Role::Tab,
        GuiAccessibleRole::TreeItem => Role::TreeItem,
        GuiAccessibleRole::Dialog | GuiAccessibleRole::ModalDialog => Role::Dialog,
        GuiAccessibleRole::StaticText => Role::Label,
        GuiAccessibleRole::TextInput => Role::TextInput,
        GuiAccessibleRole::CheckBox => Role::CheckBox,
        GuiAccessibleRole::RadioButton => Role::RadioButton,
        GuiAccessibleRole::ListItem if checked.is_some() => Role::MenuItemCheckBox,
        GuiAccessibleRole::ListItem => Role::MenuItem,
        GuiAccessibleRole::StatusBar => Role::Status,
        GuiAccessibleRole::Toolbar => Role::Toolbar,
        GuiAccessibleRole::Menu => Role::Menu,
    }
}

fn is_hidden(bounds: [f64; 4]) -> bool {
    bounds[2] <= bounds[0] || bounds[3] <= bounds[1]
}

fn quantize_bounds(bounds: [f64; 4]) -> [i32; 4] {
    bounds.map(|v| v.round() as i32)
}
