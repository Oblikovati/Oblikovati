// SPDX-License-Identifier: GPL-2.0-only
//! Application chrome driven 100% from `CommandCatalog` & `BindableOperation`:
//! Ribbon, Marking Menus, dynamic Quick Access Toolbar (QAT), Customize Dialog,
//! and Global Top-Bar Command Search (`##command-search`) (T10 #4273).

use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, CommandCatalog, CommandDescriptor, ShortcutChord,
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Stable ImGui/AccessKit widget identifier for the Global Top-Bar Command Search input.
pub const GLOBAL_SEARCH_WIDGET_ID: &str = "##command-search";

/// One panel inside a Ribbon tab built dynamically from `CommandCatalog`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonPanelView {
    pub title: String,
    pub command_ids: Vec<String>,
}

/// One Ribbon tab grouping panels and commands from `CommandCatalog`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonTabView {
    pub title: String,
    pub panels: Vec<RibbonPanelView>,
}

/// Complete Ribbon model derived strictly from `CommandCatalog` (zero hardcoded command tables).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RibbonModel {
    pub tabs: Vec<RibbonTabView>,
}

impl RibbonModel {
    pub fn from_catalog(catalog: &CommandCatalog, environment: Environment) -> Self {
        let mut by_tab: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for desc in catalog.all() {
            if desc.environment != Environment(0) && desc.environment != environment {
                continue;
            }
            by_tab
                .entry(desc.tab.clone())
                .or_default()
                .entry(desc.panel.clone())
                .or_default()
                .push(desc.id.clone());
        }
        let tabs = by_tab
            .into_iter()
            .map(|(tab, panels)| RibbonTabView {
                title: tab,
                panels: panels
                    .into_iter()
                    .map(|(title, command_ids)| RibbonPanelView { title, command_ids })
                    .collect(),
            })
            .collect();
        Self { tabs }
    }
}

/// Radial Marking Menu populated strictly from `CommandCatalog` for the active `Environment`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkingMenuModel {
    pub environment: u32,
    pub slices: Vec<String>,
}

impl MarkingMenuModel {
    pub fn from_catalog(catalog: &CommandCatalog, environment: Environment) -> Self {
        let slices = catalog
            .all()
            .filter(|d| d.environment == environment)
            .take(8)
            .map(|d| d.id.clone())
            .collect();
        Self {
            environment: u32::from(environment.0),
            slices,
        }
    }
}

/// Dynamic Quick Access Toolbar supporting ANY number of commands from `CommandCatalog`
/// with automatic sequential KeyTip assignment (zero 3-item hardcoded cap!).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickAccessToolbar {
    command_ids: Vec<String>,
}

impl QuickAccessToolbar {
    pub fn add_command(
        &mut self,
        catalog: &CommandCatalog,
        command_id: impl Into<String>,
    ) -> Result<(), DomainError> {
        let id = command_id.into();
        if catalog.get(&id).is_none() {
            return Err(DomainError::NotFound {
                kind: "Command",
                key: id,
            });
        }
        if !self.command_ids.contains(&id) {
            self.command_ids.push(id);
        }
        Ok(())
    }

    pub fn remove_command(&mut self, command_id: &str) {
        self.command_ids.retain(|id| id != command_id);
    }

    pub fn entries<'a>(
        &'a self,
        catalog: &'a CommandCatalog,
    ) -> Vec<(String, &'a CommandDescriptor)> {
        self.command_ids
            .iter()
            .enumerate()
            .filter_map(|(idx, id)| {
                let desc = catalog.get(id)?;
                Some((keytip_for_index(idx), desc))
            })
            .collect()
    }

    /// Resolve a KeyTip press (e.g. `"1"`, `"2"`, `"5"`, `"0A"`) to its QAT `command_id`.
    pub fn activate_keytip(&self, tip: &str) -> Option<&str> {
        self.command_ids
            .iter()
            .enumerate()
            .find(|(idx, _)| keytip_for_index(*idx).eq_ignore_ascii_case(tip))
            .map(|(_, id)| id.as_str())
    }
}

fn keytip_for_index(idx: usize) -> String {
    if idx < 9 {
        format!("{}", idx + 1)
    } else {
        let letter = char::from(b'A' + ((idx - 9) % 26) as u8);
        format!("0{letter}")
    }
}

/// Single hit displayed by the Global Top-Bar Command Search dropdown (`##command-search`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResultItem {
    pub command_id: String,
    pub display_name: String,
    pub alias: String,
    pub shortcut_hint: Option<String>,
    pub enabled: bool,
}

/// Global Top-Bar Command Search (`##command-search`) querying `CommandCatalog::search` live.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlobalSearchBar {
    pub widget_id: String,
    pub query: String,
    pub results: Vec<SearchResultItem>,
    pub selected_index: usize,
    pub open: bool,
}

impl GlobalSearchBar {
    pub fn new() -> Self {
        Self {
            widget_id: GLOBAL_SEARCH_WIDGET_ID.into(),
            query: String::new(),
            results: Vec::new(),
            selected_index: 0,
            open: false,
        }
    }

    pub fn set_query(&mut self, query: impl Into<String>, catalog: &CommandCatalog) {
        self.query = query.into();
        self.selected_index = 0;
        self.open = !self.query.trim().is_empty();
        self.results = if self.open {
            catalog
                .search(&self.query)
                .into_iter()
                .map(|d| {
                    let shortcut_hint = catalog
                        .keyboard()
                        .operations()
                        .find(|op| op.command_id == d.id)
                        .and_then(|op| op.default_chord.map(|c| c.to_string()));
                    SearchResultItem {
                        command_id: d.id.clone(),
                        display_name: d.display_name.clone(),
                        alias: d.alias.clone(),
                        shortcut_hint,
                        enabled: d.enabled,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
    }

    /// Execute the highlighted result on `Enter` or explicit click.
    pub fn execute_selected(&mut self) -> Option<String> {
        let item = self.results.get(self.selected_index)?;
        if !item.enabled {
            return None;
        }
        let id = item.command_id.clone();
        self.query.clear();
        self.results.clear();
        self.open = false;
        Some(id)
    }

    pub fn execute_index(&mut self, index: usize) -> Option<String> {
        self.selected_index = index;
        self.execute_selected()
    }
}

/// Customize dialog editing QAT entries and `KeyboardRouter` bindings from `BindableOperation`s.
#[derive(Clone, Debug, Default)]
pub struct CustomizeDialogState {
    pub open: bool,
    pub filter: String,
}

impl CustomizeDialogState {
    pub fn list_operations<'a>(&self, catalog: &'a CommandCatalog) -> Vec<&'a BindableOperation> {
        let needle = self.filter.to_ascii_lowercase();
        catalog
            .keyboard()
            .operations()
            .filter(|op| {
                needle.is_empty()
                    || op.label.to_ascii_lowercase().contains(&needle)
                    || op.command_id.to_ascii_lowercase().contains(&needle)
            })
            .collect()
    }

    pub fn rebind_shortcut(
        &self,
        catalog: &mut CommandCatalog,
        operation_id: &str,
        chord_spec: &str,
    ) -> Result<(), DomainError> {
        let chord = ShortcutChord::parse(chord_spec)?;
        catalog.keyboard_mut().customize_chord(operation_id, chord)
    }
}
