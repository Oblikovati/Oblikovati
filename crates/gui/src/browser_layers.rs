// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser `Collections / Layers` branch for Studio display layers (#4260).

use crate::{GuiAdvancedSurfacingAction, GuiBrowserLayer, GuiShellAction};
use imgui::Ui;

/// Render the `Collections / Layers` folder in the Model Browser when layers are present.
pub(crate) fn layers_folder(
    ui: &Ui,
    layers: &[GuiBrowserLayer],
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    if layers.is_empty() {
        return;
    }
    let label = format!("Collections / Layers ({})", layers.len());
    let node = ui.tree_node_config(&label).default_open(false);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    let Some(_folder) = token else {
        return;
    };
    for layer in layers {
        draw_layer_row(ui, layer, actions);
    }
}

fn draw_layer_row(ui: &Ui, layer: &GuiBrowserLayer, actions: &mut Vec<GuiShellAction>) {
    let _id = ui.push_id(format!("browser-layer-{}", layer.id));
    let vis_label = if layer.visible { "[V]" } else { "[ ]" };
    if ui.small_button(format!("{vis_label}##layer-vis-{}", layer.id)) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleBrowserLayerVisibility(layer.id),
        ));
    }
    ui.same_line();
    let lock_label = if layer.is_reference {
        "[Ref]"
    } else if layer.is_locked {
        "[Lock]"
    } else {
        "[Pick]"
    };
    if ui.small_button(format!("{lock_label}##layer-lock-{}", layer.id)) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CycleBrowserLayerLock(layer.id),
        ));
    }
    ui.same_line();
    let active_mark = if layer.active { "* " } else { "" };
    let count_suffix = if layer.member_count > 0 {
        format!(" ({})", layer.member_count)
    } else {
        String::new()
    };
    if layer.visible {
        ui.text(format!("{active_mark}{}{count_suffix}", layer.name));
    } else {
        ui.text_disabled(format!("{active_mark}{}{count_suffix}", layer.name));
    }
}
