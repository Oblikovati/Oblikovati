// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic Quick Access Toolbar pinned command resolution, icons, and KeyTips via `CommandCatalog`.

use super::{AddedEntry, EXTRUDE, KindSelection, extrude_can_start, muted_button};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::{QatEntry, qat_key_tip_for_index};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::{CommandCatalog, CommandDescriptor};

/// Look up a pinned QAT entry by canonical command ID or display name (ignoring case/spaces).
pub(super) fn resolve_catalog_command<'a>(
    catalog: &'a CommandCatalog,
    label: &str,
) -> Option<&'a CommandDescriptor> {
    if let Some(desc) = catalog.get(label) {
        return Some(desc);
    }
    catalog
        .descriptors()
        .into_iter()
        .find(|d| d.id.eq_ignore_ascii_case(label) || same_name(&d.display_name, label))
}

/// Resolve pinned entries for a document kind into [`QatEntry`] view models with sequential KeyTips.
pub(super) fn pinned_qat_entries(
    selection: &KindSelection,
    standard_count: usize,
    catalog: &CommandCatalog,
) -> Vec<QatEntry> {
    let state = catalog.catalog_state();
    selection
        .added
        .iter()
        .filter_map(|e| match e {
            AddedEntry::Command(label) => resolve_catalog_command(catalog, label),
            AddedEntry::Separator => None,
        })
        .enumerate()
        .map(|(i, desc)| to_qat_entry(desc, standard_count + i, &state))
        .collect()
}

fn to_qat_entry(
    desc: &CommandDescriptor,
    index: usize,
    state: &oblikovati_command_core::CatalogState,
) -> QatEntry {
    QatEntry {
        command_id: desc.id.clone(),
        display_name: desc.display_name.clone(),
        icon_key: icon_key_for(desc),
        key_tip: qat_key_tip_for_index(index),
        enabled: desc.is_enabled_for(state),
    }
}

/// Render one pinned QAT command resolved dynamically from `CommandCatalog`.
pub(super) fn draw_pinned_command(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    catalog: &CommandCatalog,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let desc = resolve_catalog_command(catalog, label);
    if is_extrude(label, desc) {
        return draw_extrude_button(ui, icons, label, state);
    }
    match desc {
        Some(desc) => draw_resolved_pinned(ui, icons, label, catalog, state, desc, actions),
        None => muted_button(ui, label),
    }
    false
}

fn draw_resolved_pinned(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    catalog: &CommandCatalog,
    state: &GuiCommandState,
    desc: &oblikovati_command_core::CommandDescriptor,
    actions: &mut Vec<GuiShellAction>,
) {
    let on = !state.transaction_open && desc.is_enabled_for(&catalog.catalog_state());
    if draw_pinned_button(ui, icons, display_caption(label, desc), &desc.id, on) {
        actions.push(pinned_action(desc));
    }
}

fn draw_pinned_button(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    caption: &str,
    id: &str,
    enabled: bool,
) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    let clicked = match crate::icons::action_glyphs::command_glyph(id) {
        Some(glyph) => icons.compact_button(ui, caption, glyph),
        None => ui.push_button(caption),
    };
    clicked && enabled
}

/// Activate the `index`-th pinned QAT command via its numeric KeyTip.
pub(super) fn activate_pinned_tip(
    selection: &KindSelection,
    index: usize,
    catalog: &CommandCatalog,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(label) = nth_pinned_label(selection, index) else {
        return;
    };
    let desc = resolve_catalog_command(catalog, label);
    if is_extrude(label, desc) {
        actions.extend(extrude_can_start(state).then_some(GuiShellAction::OpenExtrude));
    } else if let Some(desc) = desc
        && !state.transaction_open
        && desc.is_enabled_for(&catalog.catalog_state())
    {
        actions.push(pinned_action(desc));
    }
}

fn nth_pinned_label(selection: &KindSelection, index: usize) -> Option<&str> {
    selection
        .added
        .iter()
        .filter_map(|entry| match entry {
            AddedEntry::Command(label) => Some(label.as_str()),
            AddedEntry::Separator => None,
        })
        .nth(index)
}

fn is_extrude(label: &str, desc: Option<&CommandDescriptor>) -> bool {
    label == EXTRUDE || desc.is_some_and(|d| d.id == "Create.Extrude")
}

fn draw_extrude_button(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    label: &str,
    state: &GuiCommandState,
) -> bool {
    let _disabled = ui.begin_disabled(!extrude_can_start(state));
    icons.compact_button(ui, label, crate::icons::IconGlyph::Extrude)
}

fn display_caption<'a>(label: &'a str, desc: &'a CommandDescriptor) -> &'a str {
    if label.contains('.') && !desc.display_name.is_empty() {
        &desc.display_name
    } else {
        label
    }
}

fn pinned_action(desc: &CommandDescriptor) -> GuiShellAction {
    match desc.id.as_str() {
        "Modify.MoveBodies" => GuiShellAction::OpenMoveBody,
        "Modify.Shell" => GuiShellAction::OpenShellFeature,
        _ => GuiShellAction::RunCommand(desc.id.clone()),
    }
}

fn icon_key_for(desc: &CommandDescriptor) -> String {
    if !desc.icon.is_empty() {
        return desc.icon.clone();
    }
    if !desc.icon_svg.is_empty() || !desc.icon_small_svg.is_empty() {
        return format!("svg:{}", desc.id);
    }
    format!("cmd:{}", desc.id)
}

fn same_name(a: &str, b: &str) -> bool {
    let ca = a
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase);
    let cb = b
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase);
    ca.eq(cb)
}
