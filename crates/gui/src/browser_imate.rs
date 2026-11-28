// SPDX-License-Identifier: GPL-2.0-only
//! Model Browser `iMates` folder for Part Author iMate features (#3918).
use crate::application::workspace_layout::{browser_feature, browser_view::BrowserView};
use crate::{GuiBrowserFeature, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::{Condition, Ui};

/// Render the collapsible `iMates` folder listing iMate features in program order.
pub(crate) fn imates_folder(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let imates: Vec<&GuiBrowserFeature> = browser
        .features
        .iter()
        .filter(|feature| feature.kind == "iMate")
        .collect();
    if imates.is_empty() {
        return;
    }
    let node = ui.tree_node_config("iMates").default_open(true);
    let token = match expansion {
        Some(open) => node.opened(open, Condition::Always).push(),
        None => node.push(),
    };
    if let Some(_folder) = token {
        for feature in imates {
            let _id = ui.push_id(format!("imate-row-{}", feature.id.0));
            let _row =
                browser_feature::feature_row(ui, state, browser, feature, expansion, view, actions);
        }
    }
}
