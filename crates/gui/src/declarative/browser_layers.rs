// SPDX-License-Identifier: GPL-2.0-only
//! The body collections of a part in the Model Browser (#4260, #4429).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiBrowserLayer, GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

pub(crate) const BRANCH: &str = "Collections / Layers";

/// Example: `LayerRows { ui, state }.draw(&browser.layers, actions)` below the open branch.
pub(crate) struct LayerRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
}

impl LayerRows<'_> {
    pub(crate) fn draw(&self, layers: &[GuiBrowserLayer], actions: &mut Vec<GuiShellAction>) {
        for layer in layers {
            let _id = self.ui.push_id(format!("layer-{}", layer.id));
            self.row(layer, actions);
        }
    }

    fn row(&self, layer: &GuiBrowserLayer, actions: &mut Vec<GuiShellAction>) {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let faded = (!layer.visible).then(|| self.ui.push_style_color(StyleColor::Text, color));
        self.ui.choice_row_config(&layer.name).build();
        drop(faded);
        crate::accessibility::record_tree_item(self.ui, &layer.name, true);
        if self.ui.is_item_hovered() {
            self.ui.tip_text(layer_facts(layer));
        }
        self.menu(layer, actions);
    }

    fn menu(&self, layer: &GuiBrowserLayer, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        for (label, checked, choice) in layer_choices(layer) {
            let row = self.ui.menu_row_config(label).selected(checked);
            if row.enabled(!self.state.transaction_open).build() {
                actions.push(GuiShellAction::BrowserChoice {
                    document: self.state.document.unwrap_or(0),
                    choice,
                });
            }
        }
    }
}

/// Example: `2 bodies, reference`.
fn layer_facts(layer: &GuiBrowserLayer) -> String {
    let noun = if layer.member_count == 1 {
        "body"
    } else {
        "bodies"
    };
    let lock = if layer.is_locked { ", reference" } else { "" };
    format!("{} {noun}{lock}", layer.member_count)
}

fn layer_choices(layer: &GuiBrowserLayer) -> [(&'static str, bool, GuiBrowserChoice); 3] {
    let id = || layer.id.clone();
    let (visible, locked) = (!layer.visible, !layer.is_locked);
    [
        (
            "Visibility",
            layer.visible,
            GuiBrowserChoice::LayerVisible { id: id(), visible },
        ),
        (
            "Reference",
            layer.is_locked,
            GuiBrowserChoice::LayerLocked { id: id(), locked },
        ),
        ("Delete", false, GuiBrowserChoice::DeleteLayer(id())),
    ]
}
