// SPDX-License-Identifier: GPL-2.0-only
//! The cameras of a document in the Model Browser (#4405).

use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::double_clicked;
use crate::{GuiBrowserChoice, GuiCommandState, GuiModelBrowser, GuiShellAction};
use imgui::Ui;

const BRANCH: &str = "Cameras";

/// Example: `browser_cameras::draw((ui, state), browser, actions)` below the locators.
pub(crate) fn draw(
    (ui, state): (&Ui, &GuiCommandState),
    browser: &GuiModelBrowser,
    actions: &mut Vec<GuiShellAction>,
) {
    if browser.cameras.is_empty() {
        return;
    }
    let branch = ui.tree_node_config(BRANCH).default_open(true).push();
    crate::accessibility::record_tree_item(ui, BRANCH, true);
    if branch.is_some() {
        let names = browser.cameras.iter();
        let choices = names.filter_map(|name| camera_row(ui, name));
        actions.extend(choices.map(|choice| GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or_default(),
            choice,
        }));
    }
}

fn camera_row(ui: &Ui, name: &str) -> Option<GuiBrowserChoice> {
    let _id = ui.push_id(name);
    ui.bullet_line(name);
    crate::accessibility::record_tree_item(ui, name, true);
    row_choice(ui, name)
}

fn row_choice(ui: &Ui, name: &str) -> Option<GuiBrowserChoice> {
    if ui.is_item_hovered() && double_clicked(ui) {
        return Some(GuiBrowserChoice::ShowCamera(name.into()));
    }
    let _menu = ui.item_menu(Some(name))?;
    if ui.menu_row("Show") {
        return Some(GuiBrowserChoice::ShowCamera(name.into()));
    }
    let is_deleted = ui.menu_row("Delete");
    is_deleted.then(|| GuiBrowserChoice::DeleteCamera(name.into()))
}
