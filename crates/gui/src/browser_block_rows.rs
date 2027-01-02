// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the sketch blocks in the model browser (#4430): the definitions in the branch
//! Blocks, and each instance under its sketch.
use super::found_row::{self, GuiBrowserRow};
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{
    GuiBlockTarget, GuiBrowserBlockInstance, GuiBrowserChoice, GuiCommandState, GuiModelBrowser,
    GuiShellAction,
};
use imgui::{StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

/// The branch of the definitions.
pub(super) const BRANCH: &str = "Blocks";

/// The definitions of the document, each with its menu.
pub(super) fn definition_rows(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    for name in &browser.block_definitions {
        let _definition = ui.push_id(format!("block-definition-{name}"));
        block_row(ui, name, false);
        definition_menu(ui, state, (browser, name, view), actions);
    }
}

fn definition_menu(
    ui: &Ui,
    state: &GuiCommandState,
    (browser, name, view): (&GuiModelBrowser, &str, &mut BrowserView),
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.item_menu(None) else {
        return;
    };
    choice_rows(ui, state, definition_choices(state, name), actions);
    if ui.menu_row("Properties") {
        request_definition(browser, name, view);
    }
}

fn request_definition(browser: &GuiModelBrowser, name: &str, view: &mut BrowserView) {
    let style = browser.block_definition_styles.get(name).cloned();
    let varies = browser.mixed_block_definitions.contains(name);
    let target = GuiBlockTarget::Definition(name.to_owned());
    let geometry = &mut view.geometry;
    geometry.request_block(target, style.unwrap_or_default(), varies);
}

/// A row of a menu, whether it has an effect now, and what it asks for.
type ChoiceRow = (&'static str, bool, GuiBrowserChoice);

/// A definition opens with one of its blocks in the open sketch, thus it needs one.
fn definition_choices(state: &GuiCommandState, name: &str) -> [ChoiceRow; 2] {
    let is_free = state.active_sketch.is_some() && !state.edits_sketch_block;
    let mut placed = state.browser.iter().flat_map(|it| &it.block_instances);
    let is_placed =
        placed.any(|it| Some(it.sketch) == state.active_sketch && it.definition == name);
    let edit = GuiBrowserChoice::EditBlockDefinition(name.into());
    [
        (
            "Place Block",
            is_free,
            GuiBrowserChoice::PlaceBlock(name.into()),
        ),
        ("Edit Block", is_free && is_placed, edit),
    ]
}

/// One block is open at a time, thus no row has an effect while the user edits a block. A block
/// of a closed sketch cannot change.
fn instance_choices(state: &GuiCommandState, block: &GuiBrowserBlockInstance) -> [ChoiceRow; 2] {
    let is_free = state.active_sketch == Some(block.sketch) && !state.edits_sketch_block;
    [
        ("Edit Block", is_free, GuiBrowserChoice::EditBlock(block.id)),
        ("Explode", is_free, GuiBrowserChoice::ExplodeBlock(block.id)),
    ]
}

fn choice_rows(
    ui: &Ui,
    state: &GuiCommandState,
    rows: impl IntoIterator<Item = ChoiceRow>,
    actions: &mut Vec<GuiShellAction>,
) {
    for (label, is_free, choice) in rows {
        let ask = ask(state, choice);
        let enabled = is_free && ask.dispatchable(state);
        if ui.menu_row_config(label).enabled(enabled).build() {
            actions.push(ask);
        }
    }
}

fn ask(state: &GuiCommandState, choice: GuiBrowserChoice) -> GuiShellAction {
    GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice,
    }
}

/// The blocks that the user placed in one sketch.
pub(super) fn instance_rows(
    ui: &Ui,
    state: &GuiCommandState,
    (sketch, view): (DocumentSketchId, &mut BrowserView),
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    let blocks = browser.block_instances.iter();
    for block in blocks.filter(|block| block.sketch == sketch) {
        let _instance = ui.push_id(format!("block-instance-{}", block.id.0));
        let selected = browser.selected_block_instances.contains(&block.id);
        instance_row(ui, state, (block, selected), actions);
        instance_menu(ui, state, (block, view), actions);
    }
    ui.unindent();
}

fn instance_row(
    ui: &Ui,
    state: &GuiCommandState,
    (block, selected): (&GuiBrowserBlockInstance, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let choose = ask(state, GuiBrowserChoice::Block(block.id));
    let place = GuiBrowserRow::SketchItem(block.sketch, block.id);
    let selected = selected || found_row::is_found(state, place);
    if block_row(ui, &instance_label(block), selected) && choose.dispatchable(state) {
        actions.push(choose);
    }
    found_row::scroll_to(ui, state, place);
}

fn instance_menu(
    ui: &Ui,
    state: &GuiCommandState,
    (block, view): (&GuiBrowserBlockInstance, &mut BrowserView),
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.item_menu(None) else {
        return;
    };
    choice_rows(ui, state, instance_choices(state, block), actions);
    let enabled = state.active_sketch == Some(block.sketch) && !state.edits_sketch_block;
    if ui.menu_row_config("Properties").enabled(enabled).build() {
        let target = GuiBlockTarget::Instance(block.id);
        view.geometry
            .request_block(target, block.style.clone(), false);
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
