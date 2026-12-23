// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Marking Menu and Customize views backed directly by `CommandCatalog` and `KeyboardRouter`.

use super::{DeclarativeGuiEvent, DeclarativeQuickAccess};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::MarkingMenuView;
use oblikovati_command_core::{CommandCatalog, KeyboardRouter, ShortcutChord};
use std::collections::BTreeMap;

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
                .menu_row_config(format!("{}##mm-{}", entry.display_name, entry.sector))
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
    chord_drafts: BTreeMap<String, String>,
    rebind_error: Option<String>,
}

impl DeclarativeCustomize {
    pub fn filter(&self) -> &str {
        &self.filter
    }

    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter = query.into();
    }

    pub fn rebind_error(&self) -> Option<&str> {
        self.rebind_error.as_deref()
    }

    /// Set a draft chord string for `operation_id` and validate/emit a rebind event.
    pub fn submit_rebind(
        &mut self,
        operation_id: &str,
        raw_chord: &str,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) -> bool {
        let trimmed = raw_chord.trim();
        if trimmed.is_empty() {
            self.rebind_error = None;
            events.push(DeclarativeGuiEvent::RebindOperation {
                operation_id: operation_id.to_owned(),
                chord: None,
            });
            return true;
        }
        match ShortcutChord::parse(trimmed) {
            Ok(chord) => {
                self.rebind_error = None;
                events.push(DeclarativeGuiEvent::RebindOperation {
                    operation_id: operation_id.to_owned(),
                    chord: Some(chord),
                });
                true
            }
            Err(err) => {
                self.rebind_error = Some(err.to_string());
                false
            }
        }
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

    /// Draw the declarative Customize list with QAT pin/unpin and shortcut rebind/clear controls.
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
        if let Some(err) = &self.rebind_error {
            ui.text_colored([0.95, 0.36, 0.36, 1.0], err);
        }
        ui.separator();
        for (idx, row) in self.rows(router, qat).iter().enumerate() {
            self.draw_customize_row(ui, idx, row, events);
        }
    }

    fn draw_customize_row(
        &mut self,
        ui: &Ui,
        idx: usize,
        row: &CustomizeRow,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let draft = self
            .chord_drafts
            .entry(row.operation_id.clone())
            .or_insert_with(|| row.chord.map_or_else(String::new, |c| c.to_string()));
        ui.plain_text(&row.display_name);
        ui.same_line();
        ui.set_next_item_width(96.);
        let entered = ui
            .input_text(format!("##chord-{idx}"), draft)
            .enter_returns_true(true)
            .build();
        let next_raw = draft.clone();
        ui.same_line();
        if entered || ui.small_button(format!("Bind##bind-{idx}")) {
            let _ = self.submit_rebind(&row.operation_id, &next_raw, events);
        }
        ui.same_line();
        if ui.small_button(format!("Clear##clr-{idx}")) {
            self.chord_drafts
                .insert(row.operation_id.clone(), String::new());
            let _ = self.submit_rebind(&row.operation_id, "", events);
        }
        draw_qat_pin_button(ui, idx, row, events);
    }
}

fn draw_qat_pin_button(
    ui: &Ui,
    idx: usize,
    row: &CustomizeRow,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    ui.same_line();
    let label = if row.pinned_to_qat {
        format!("Unpin QAT##pin-{idx}")
    } else {
        format!("Pin QAT##pin-{idx}")
    };
    if !ui.small_button(&label) {
        return;
    }
    let event = if row.pinned_to_qat {
        DeclarativeGuiEvent::UnpinFromQuickAccess(row.command_id.clone())
    } else {
        DeclarativeGuiEvent::PinToQuickAccess(row.command_id.clone())
    };
    events.push(event);
}
