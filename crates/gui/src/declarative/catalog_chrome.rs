// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Ribbon, Quick Access Toolbar (automatic icons & KeyTips for ANY catalog command),
//! Marking Menu, and Customize views driven directly from `CommandCatalog` & `KeyboardRouter`.

use super::DeclarativeGuiEvent;
use imgui::Ui;
use oblikovati_api::{types::RibbonKey, wire::MarkingMenuView};
use oblikovati_command_core::{CommandCatalog, CommandDescriptor, KeyboardRouter, ShortcutChord};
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
            if idx > 0 {
                ui.same_line();
            }
            let caption = if show_key_tips {
                format!("[{}] {}##qat-{idx}", entry.key_tip, entry.display_name)
            } else {
                format!("{}##qat-{idx}", entry.display_name)
            };
            let _dis = (!entry.enabled).then(|| ui.begin_disabled(true));
            if ui.small_button(&caption) && entry.enabled {
                events.push(DeclarativeGuiEvent::ExecuteCommand(
                    entry.command_id.clone(),
                ));
            }
        }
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
}

impl DeclarativeRibbon {
    /// Group catalog commands belonging to `ribbon` into deterministic tabs and category panels.
    pub fn tabs_for_ribbon(catalog: &CommandCatalog, ribbon: &RibbonKey) -> Vec<RibbonTabGroup> {
        let mut by_tab: BTreeMap<String, BTreeMap<String, Vec<CommandDescriptor>>> =
            BTreeMap::new();
        for desc in catalog.descriptors() {
            let matches_ribbon = desc.ribbon == *ribbon || desc.ribbons.contains(ribbon);
            if !matches_ribbon {
                continue;
            }
            let tab = if desc.tab.is_empty() {
                "Model".to_owned()
            } else {
                desc.tab.clone()
            };
            let category = if desc.category.is_empty() {
                "Commands".to_owned()
            } else {
                desc.category.clone()
            };
            by_tab
                .entry(tab)
                .or_default()
                .entry(category)
                .or_default()
                .push(desc.clone());
        }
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

    pub fn active_tab(&self) -> Option<&str> {
        self.active_tab.as_deref()
    }

    pub fn select_tab(&mut self, tab: impl Into<String>) {
        self.active_tab = Some(tab.into());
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
        let active_name = self
            .active_tab
            .clone()
            .filter(|name| tabs.iter().any(|t| &t.tab == name))
            .unwrap_or_else(|| tabs[0].tab.clone());
        self.active_tab = Some(active_name.clone());
        if let Some(_bar) = ui.tab_bar("##declarative-ribbon-tabs") {
            let state = catalog.catalog_state();
            for tab in &tabs {
                if let Some(_item) = ui.tab_item(&tab.tab) {
                    self.active_tab = Some(tab.tab.clone());
                    draw_ribbon_panels(ui, &tab.panels, &state, events);
                }
            }
        }
    }
}

fn draw_ribbon_panels(
    ui: &Ui,
    panels: &[RibbonPanelGroup],
    state: &oblikovati_command_core::CatalogState,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    for (p_idx, panel) in panels.iter().enumerate() {
        if p_idx > 0 {
            ui.same_line();
            ui.text_disabled("|");
            ui.same_line();
        }
        for (c_idx, cmd) in panel.commands.iter().enumerate() {
            if c_idx > 0 {
                ui.same_line();
            }
            let enabled = cmd.is_enabled_for(state);
            let _dis = (!enabled).then(|| ui.begin_disabled(true));
            if ui.small_button(format!("{}##rib-{p_idx}-{c_idx}", cmd.display_name)) && enabled {
                events.push(DeclarativeGuiEvent::ExecuteCommand(cmd.id.clone()));
            }
        }
    }
}

/// One resolved radial sector on a declarative 8-sector Marking Menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkingSectorEntry {
    pub sector: usize,
    pub command_id: String,
    pub display_name: String,
    pub enabled: bool,
}

/// Declarative Marking Menu resolved directly from [`CommandCatalog`] and canonical [`MarkingMenuView`].
pub struct DeclarativeMarkingMenu;

impl DeclarativeMarkingMenu {
    /// Resolve radial sectors from canonical `view` against `catalog`.
    pub fn resolve_sectors(
        catalog: &CommandCatalog,
        view: &MarkingMenuView,
    ) -> Vec<MarkingSectorEntry> {
        let state = catalog.catalog_state();
        view.quadrants
            .as_deref()
            .unwrap_or_default()
            .iter()
            .enumerate()
            .filter_map(|(sector, item)| {
                let desc = catalog.resolve_id_or_alias(&item.command_id)?;
                Some(MarkingSectorEntry {
                    sector,
                    command_id: desc.id.clone(),
                    display_name: desc.display_name.clone(),
                    enabled: desc.is_enabled_for(&state),
                })
            })
            .collect()
    }

    /// Draw the resolved marking menu entries inside an active ImGui popup.
    pub fn draw_popup(
        ui: &Ui,
        popup_id: &str,
        catalog: &CommandCatalog,
        view: &MarkingMenuView,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let Some(_popup) = ui.begin_popup(popup_id) else {
            return;
        };
        for entry in Self::resolve_sectors(catalog, view) {
            if ui
                .menu_item_config(format!("{}##mm-{}", entry.display_name, entry.sector))
                .enabled(entry.enabled)
                .build()
            {
                events.push(DeclarativeGuiEvent::ExecuteCommand(entry.command_id));
            }
        }
    }
}

/// One searchable row in the declarative Customize view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomizeRow {
    pub operation_id: String,
    pub command_id: String,
    pub display_name: String,
    pub chord: Option<ShortcutChord>,
    pub pinned_to_qat: bool,
}

/// Declarative Customize view driving QAT pinning and `KeyboardRouter` shortcut rebinding.
#[derive(Default)]
pub struct DeclarativeCustomize {
    filter: String,
}

impl DeclarativeCustomize {
    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter = query.into();
    }

    /// Build filtered rows from [`KeyboardRouter::search_operations`] and [`DeclarativeQuickAccess`].
    pub fn rows(&self, router: &KeyboardRouter, qat: &DeclarativeQuickAccess) -> Vec<CustomizeRow> {
        router
            .search_operations(&self.filter)
            .into_iter()
            .map(|op| CustomizeRow {
                operation_id: op.operation_id.clone(),
                command_id: op.command_id.clone(),
                display_name: op.display_name.clone(),
                chord: router.effective_chord(&op.operation_id),
                pinned_to_qat: qat.pinned_commands().contains(&op.command_id),
            })
            .collect()
    }

    /// Draw the declarative Customize list inside an active ImGui frame.
    pub fn draw(
        &mut self,
        ui: &Ui,
        router: &KeyboardRouter,
        qat: &DeclarativeQuickAccess,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        ui.set_next_item_width(240.);
        ui.input_text("Filter Commands##cust-filter", &mut self.filter)
            .build();
        ui.separator();
        for (idx, row) in self.rows(router, qat).iter().enumerate() {
            let chord_str = row
                .chord
                .map_or_else(|| "Unbound".to_owned(), |c| c.to_string());
            ui.text(format!("{} [{}]", row.display_name, chord_str));
            ui.same_line();
            let pin_label = if row.pinned_to_qat {
                format!("Unpin QAT##pin-{idx}")
            } else {
                format!("Pin QAT##pin-{idx}")
            };
            if ui.small_button(&pin_label) {
                if row.pinned_to_qat {
                    events.push(DeclarativeGuiEvent::UnpinFromQuickAccess(
                        row.command_id.clone(),
                    ));
                } else {
                    events.push(DeclarativeGuiEvent::PinToQuickAccess(
                        row.command_id.clone(),
                    ));
                }
            }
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
