// SPDX-License-Identifier: GPL-2.0-only
//! Applying resolved ribbon key-tip actions against the ribbon owners.
use super::RibbonDrawOwners;
use crate::application::ribbon_display::{RibbonDisplay, TemporaryPanel};
use crate::ribbon::RibbonFrame;
use crate::ribbon_key_tips::KeyTipAction;
use crate::{GuiCommandState, GuiShellAction};

pub(super) fn apply_key_tip(
    action: Option<KeyTipAction>,
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    frame: &mut RibbonFrame,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(action) = action else { return false };
    if matches!(action, KeyTipAction::OpenDisplayMenu) {
        return true;
    }
    dispatch_key_tip(action, owners, state, frame, actions);
    false
}

fn dispatch_key_tip(
    action: KeyTipAction,
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    frame: &mut RibbonFrame,
    actions: &mut Vec<GuiShellAction>,
) {
    use KeyTipAction as K;
    match action {
        K::SelectTab(tab) => select_tab_tip(owners, frame, tab),
        K::CycleDisplay => owners.ribbon.display.advance_from_tab(),
        K::OpenFileMenu => owners.files.request_menu(),
        K::ApplicationOptions => open_app_options_tip(owners, state),
        K::DocumentSettings => open_doc_settings_tip(state, actions),
        K::OpenAdditional(p) => open_additional_tip(owners, p),
        K::OpenGroup(p) => open_group_tip(owners, state, p),
        K::QuickAccess(i) => activate_qat_tip(i, owners, state, actions),
        other => apply_modeling_tip(other, owners, state, actions),
    }
}

fn activate_qat_tip(
    index: usize,
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    owners
        .quick_access
        .activate_tip(index, owners.catalog, state, actions);
}

fn select_tab_tip(
    owners: &mut RibbonDrawOwners<'_>,
    frame: &mut RibbonFrame,
    tab: crate::ribbon::RibbonTab,
) {
    owners.ribbon.select_tab(tab);
    frame.select = Some(tab);
    if owners.ribbon.display.mode == RibbonDisplay::Tabs {
        owners
            .ribbon
            .display
            .open_temporary(TemporaryPanel::WholeTab);
    }
}

fn open_app_options_tip(owners: &mut RibbonDrawOwners<'_>, state: &GuiCommandState) {
    if state.ui_scale.is_some() {
        owners.preferences.request();
    }
}

fn open_doc_settings_tip(state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if !state.transaction_open && state.document.is_some() && state.document_units.is_some() {
        actions.push(crate::ShellPanelKind::DocumentSettings.open_action());
    }
}

fn open_additional_tip(
    owners: &mut RibbonDrawOwners<'_>,
    panel: crate::ribbon_panels::RibbonPanel,
) {
    let tab = owners.ribbon.active;
    if !owners.home_active && !owners.ribbon.display.hidden_panels.contains(&(tab, panel)) {
        owners.ribbon.panels.request_additional(tab, panel);
    }
}

fn open_group_tip(
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    panel: crate::ribbon_panels::RibbonPanel,
) {
    let tab = owners.ribbon.active;
    let hidden = owners.ribbon.display.hidden_panels.contains(&(tab, panel));
    if !owners.home_active
        && !hidden
        && crate::ribbon_panels::panels_for(tab, state).contains(&panel)
    {
        owners.ribbon.display.request_keyboard_group(panel);
    }
}

fn apply_modeling_tip(
    action: KeyTipAction,
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if owners.home_active {
        return;
    }
    let sketch = GuiShellAction::ChooseSketchPlane;
    let hole = GuiShellAction::Command("Modify.Hole");
    match action {
        KeyTipAction::StartSketch => trigger_temp_action(owners, state, sketch, actions),
        KeyTipAction::Hole => trigger_temp_action(owners, state, hole, actions),
        KeyTipAction::Extrude => trigger_extrude_tip(owners, state, actions),
        KeyTipAction::MoveBody => trigger_move_body_tip(owners, state, actions),
        _ => {}
    }
}

fn trigger_extrude_tip(
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::application::quick_access_toolbar::extrude_can_start(state) {
        owners.ribbon.display.temporary = None;
        actions.push(GuiShellAction::OpenExtrude);
    }
}

fn trigger_move_body_tip(
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if GuiShellAction::OpenMoveBody.enabled(state) {
        owners.ribbon.panels.close_unpinned_additional();
        actions.push(GuiShellAction::OpenMoveBody);
    }
}

fn trigger_temp_action(
    owners: &mut RibbonDrawOwners<'_>,
    state: &GuiCommandState,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    if action.enabled(state) {
        owners.ribbon.display.temporary = None;
        actions.push(action);
    }
}
