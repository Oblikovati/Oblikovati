// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Ribbon and Quick Access Toolbar (automatic icons & KeyTips for ANY catalog command)
//! driven directly from `CommandCatalog`.

use super::DeclarativeGuiEvent;
use crate::accessible_controls::AccessibleControls;
use imgui::{TabItem, TabItemFlags, Ui};
use oblikovati_api::types::RibbonKey;
use oblikovati_command_core::{CatalogState, CommandCatalog, CommandDescriptor};
use std::collections::BTreeMap;

/// Compute the deterministic sequential KeyTip for QAT slot `index` (`1`..`9`, `0A`..`0Z`).
pub fn qat_key_tip_for_index(index: usize) -> String {
    if index < 9 {
        return (index + 1).to_string();
    }
    let offset = index - 9;
    let letter = (b'A' + (offset % 26) as u8) as char;
    let prefix = offset / 26;
    if prefix == 0 {
        format!("0{letter}")
    } else {
        format!("0{prefix}{letter}")
    }
}

/// One resolved Quick Access Toolbar slot generated directly from [`CommandCatalog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QatEntry {
    pub command_id: String,
    pub display_name: String,
    pub icon_key: String,
    pub key_tip: String,
    pub enabled: bool,
}

/// Declarative Quick Access Toolbar supporting ANY command registered in [`CommandCatalog`].
#[derive(Clone, Debug, Default)]
pub struct DeclarativeQuickAccess {
    pinned_commands: Vec<String>,
}

impl DeclarativeQuickAccess {
    /// Construct a QAT initialized with `command_ids`.
    pub fn with_commands(command_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut qat = Self::default();
        for id in command_ids {
            qat.pin(id);
        }
        qat
    }

    /// Pin any catalog command ID to the QAT (idempotent).
    pub fn pin(&mut self, command_id: impl Into<String>) -> bool {
        let id = command_id.into();
        if self.pinned_commands.contains(&id) {
            return false;
        }
        self.pinned_commands.push(id);
        true
    }

    /// Unpin a command ID from the QAT.
    pub fn unpin(&mut self, command_id: &str) -> bool {
        let before = self.pinned_commands.len();
        self.pinned_commands.retain(|id| id != command_id);
        self.pinned_commands.len() != before
    }

    /// Returns the ordered list of command IDs currently pinned to the Quick Access Toolbar.
    pub fn pinned_commands(&self) -> &[String] {
        &self.pinned_commands
    }

    /// Resolve every pinned command against `catalog`, synthesizing an icon key and automatic KeyTip.
    pub fn entries(&self, catalog: &CommandCatalog) -> Vec<QatEntry> {
        let state = catalog.catalog_state();
        self.pinned_commands
            .iter()
            .filter_map(|id| catalog.get(id))
            .enumerate()
            .map(|(idx, desc)| QatEntry {
                command_id: desc.id.clone(),
                display_name: desc.display_name.clone(),
                icon_key: resolve_icon_key(desc),
                key_tip: qat_key_tip_for_index(idx),
                enabled: desc.is_enabled_for(&state),
            })
            .collect()
    }

    /// Draw the QAT strip inside an active ImGui frame.
    pub fn draw(
        &self,
        ui: &Ui,
        catalog: &CommandCatalog,
        show_key_tips: bool,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        for (idx, entry) in self.entries(catalog).iter().enumerate() {
            draw_qat_button(ui, idx, entry, show_key_tips, events);
        }
    }
}

fn draw_qat_button(
    ui: &Ui,
    idx: usize,
    entry: &QatEntry,
    show_key_tips: bool,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if idx > 0 {
        ui.same_line();
    }
    let caption = qat_caption(idx, entry, show_key_tips);
    let _dis = (!entry.enabled).then(|| ui.begin_disabled(true));
    if ui.small_push_button(&caption) && entry.enabled {
        let id = entry.command_id.clone();
        events.push(DeclarativeGuiEvent::ExecuteCommand(id));
    }
}

fn qat_caption(idx: usize, entry: &QatEntry, show_key_tips: bool) -> String {
    if show_key_tips {
        format!("[{}] {}##qat-{idx}", entry.key_tip, entry.display_name)
    } else {
        format!("{}##qat-{idx}", entry.display_name)
    }
}

/// One panel grouping commands on a declarative Ribbon tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RibbonPanelGroup {
    pub category: String,
    pub commands: Vec<CommandDescriptor>,
}

/// One tab grouping panels on a declarative Ribbon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RibbonTabGroup {
    pub tab: String,
    pub panels: Vec<RibbonPanelGroup>,
}

/// Declarative Ribbon view grouping [`CommandCatalog`] entries by tab and category.
#[derive(Clone, Debug, Default)]
pub struct DeclarativeRibbon {
    active_tab: Option<String>,
    pending_tab: Option<String>,
}

impl DeclarativeRibbon {
    /// Group catalog commands belonging to `ribbon` into deterministic tabs and category panels.
    pub fn tabs_for_ribbon(catalog: &CommandCatalog, ribbon: &RibbonKey) -> Vec<RibbonTabGroup> {
        let mut by_tab: BTreeMap<String, BTreeMap<String, Vec<CommandDescriptor>>> =
            BTreeMap::new();
        for desc in catalog.descriptors() {
            if desc.ribbon != *ribbon && !desc.ribbons.contains(ribbon) {
                continue;
            }
            let tab = non_empty_or(&desc.tab, "Model");
            let category = non_empty_or(&desc.category, "Commands");
            by_tab
                .entry(tab)
                .or_default()
                .entry(category)
                .or_default()
                .push(desc.clone());
        }
        collect_tab_groups(by_tab)
    }

    /// Returns the name of the currently active ribbon tab, if one has been selected.
    pub fn active_tab(&self) -> Option<&str> {
        self.active_tab.as_deref()
    }

    /// Programmatically select `tab`; applied via `TabItemFlags::SET_SELECTED` on the next draw.
    pub fn select_tab(&mut self, tab: impl Into<String>) {
        let name = tab.into();
        self.active_tab = Some(name.clone());
        self.pending_tab = Some(name);
    }

    /// Draw the declarative ribbon tabs and active-tab command panels inside an active ImGui frame.
    pub fn draw(
        &mut self,
        ui: &Ui,
        catalog: &CommandCatalog,
        ribbon: &RibbonKey,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let tabs = Self::tabs_for_ribbon(catalog, ribbon);
        if tabs.is_empty() {
            return;
        }
        self.sync_active_tab(&tabs);
        let Some(_bar) = ui.tab_bar("##declarative-ribbon-tabs") else {
            return;
        };
        let (state, requested) = (catalog.catalog_state(), self.pending_tab.take());
        for tab in &tabs {
            self.draw_tab_item(ui, tab, requested.as_deref(), &state, events);
        }
    }

    fn sync_active_tab(&mut self, tabs: &[RibbonTabGroup]) {
        let keep = self
            .active_tab
            .as_deref()
            .is_some_and(|n| tabs.iter().any(|t| t.tab == n));
        if !keep {
            self.active_tab = Some(tabs[0].tab.clone());
        }
    }

    fn draw_tab_item(
        &mut self,
        ui: &Ui,
        tab: &RibbonTabGroup,
        requested: Option<&str>,
        state: &CatalogState,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let flags = if requested == Some(tab.tab.as_str()) {
            TabItemFlags::SET_SELECTED
        } else {
            TabItemFlags::empty()
        };
        if let Some(_item) = TabItem::new(&tab.tab).flags(flags).begin(ui) {
            if requested.is_none() || requested == Some(tab.tab.as_str()) {
                self.active_tab = Some(tab.tab.clone());
            }
            draw_ribbon_panels(ui, &tab.panels, state, events);
        }
    }
}

fn non_empty_or(raw: &str, fallback: &str) -> String {
    if raw.is_empty() {
        fallback.to_owned()
    } else {
        raw.to_owned()
    }
}

fn collect_tab_groups(
    by_tab: BTreeMap<String, BTreeMap<String, Vec<CommandDescriptor>>>,
) -> Vec<RibbonTabGroup> {
    by_tab
        .into_iter()
        .map(|(tab, cats)| RibbonTabGroup {
            tab,
            panels: cats
                .into_iter()
                .map(|(category, commands)| RibbonPanelGroup { category, commands })
                .collect(),
        })
        .collect()
}

fn draw_ribbon_panels(
    ui: &Ui,
    panels: &[RibbonPanelGroup],
    state: &CatalogState,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    for (p_idx, panel) in panels.iter().enumerate() {
        if p_idx > 0 {
            ui.same_line();
            ui.muted_text("|");
            ui.same_line();
        }
        draw_panel_buttons(ui, p_idx, &panel.commands, state, events);
    }
}

fn draw_panel_buttons(
    ui: &Ui,
    p_idx: usize,
    commands: &[CommandDescriptor],
    state: &CatalogState,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    for (c_idx, cmd) in commands.iter().enumerate() {
        if c_idx > 0 {
            ui.same_line();
        }
        let enabled = cmd.is_enabled_for(state);
        let _dis = (!enabled).then(|| ui.begin_disabled(true));
        if ui.small_push_button(format!("{}##rib-{p_idx}-{c_idx}", cmd.display_name)) && enabled {
            events.push(DeclarativeGuiEvent::ExecuteCommand(cmd.id.clone()));
        }
    }
}

fn resolve_icon_key(desc: &CommandDescriptor) -> String {
    if !desc.icon.is_empty() {
        return desc.icon.clone();
    }
    if !desc.icon_svg.is_empty() || !desc.icon_small_svg.is_empty() {
        return format!("svg:{}", desc.id);
    }
    format!("cmd:{}", desc.id)
}
