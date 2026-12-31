// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the sketch blocks in the model browser (#4430): the definitions in the branch
//! Blocks, and each instance under its sketch.
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{
    GuiBrowserBlockInstance, GuiBrowserChoice, GuiCommandState, GuiModelBrowser, GuiShellAction,
};
use imgui::{StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

/// The branch of the definitions.
pub(super) const BRANCH: &str = "Blocks";

/// The definitions of the document, each with its Properties.
pub(super) fn definition_rows(ui: &Ui, browser: &GuiModelBrowser, view: &mut BrowserView) {
    for name in &browser.block_definitions {
        let _definition = ui.push_id(format!("block-definition-{name}"));
        block_row(ui, name, false);
        let Some(_menu) = ui.item_menu(None) else {
            continue;
        };
        if ui.menu_row("Properties") {
            let style = browser.block_definition_styles.get(name);
            let varies = browser.mixed_block_definitions.contains(name);
            view.geometry
                .request_block(name, style.cloned().unwrap_or_default(), varies);
        }
    }
}

/// The blocks that the user placed in one sketch.
pub(super) fn instance_rows(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    let blocks = browser.block_instances.iter();
    for block in blocks.filter(|block| block.sketch == sketch) {
        let selected = browser.selected_block_instances.contains(&block.id);
        instance_row(ui, state, (block, selected), actions);
    }
    ui.unindent();
}

fn instance_row(
    ui: &Ui,
    state: &GuiCommandState,
    (block, selected): (&GuiBrowserBlockInstance, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let _instance = ui.push_id(format!("block-instance-{}", block.id.0));
    let ask = |choice| GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice,
    };
    let choose = ask(GuiBrowserChoice::Block(block.id));
    if block_row(ui, &instance_label(block), selected) && choose.dispatchable(state) {
        actions.push(choose);
    }
    let edit = ask(GuiBrowserChoice::EditBlock(block.id));
    instance_menu(ui, state, edit, actions);
}

/// One block is open at a time, thus the row has no effect while the user edits a block.
fn instance_menu(
    ui: &Ui,
    state: &GuiCommandState,
    edit: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_menu) = ui.item_menu(None) {
        let enabled = edit.dispatchable(state) && !state.edits_sketch_block;
        if ui.menu_row_config("Edit Block").enabled(enabled).build() {
            actions.push(edit);
        }
    }
}

fn instance_label(block: &GuiBrowserBlockInstance) -> String {
    format!("{}:{}", block.definition, block.ordinal)
}

/// One row; the label is drawn separately, thus a name with ## stays complete.
pub(super) fn block_row(ui: &Ui, label: &str, selected: bool) -> bool {
    let place = ui.cursor_screen_pos();
    let pressed = crate::widget_abi::selectable(ui, "##block-row", selected, true);
    let color = ui.style_color(StyleColor::Text);
    crate::widget_abi::literal_text(ui, place, color, label);
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(selected));
    pressed
}

#[cfg(test)]
#[path = "browser_block_rows_tests.rs"]
mod tests;
