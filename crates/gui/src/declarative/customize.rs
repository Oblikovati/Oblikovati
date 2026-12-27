// SPDX-License-Identifier: GPL-2.0-only
//! The declarative Customize view of the `KeyboardRouter` and the Quick Access Toolbar.

use super::{DeclarativeGuiEvent, DeclarativeQuickAccess};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_command_core::{KeyboardRouter, ShortcutChord};
use std::collections::BTreeMap;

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
    /// Returns the current filter query used to narrow customizable commands.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// Updates the filter query used to narrow customizable commands.
    pub fn set_filter(&mut self, query: impl Into<String>) {
        self.filter = query.into();
    }

    /// Returns the most recent shortcut-chord validation error, if any.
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
        let chord = match parse_optional_chord(raw_chord) {
            Ok(chord) => chord,
            Err(err) => {
                self.rebind_error = Some(err);
                return false;
            }
        };
        self.rebind_error = None;
        events.push(DeclarativeGuiEvent::RebindOperation {
            operation_id: operation_id.to_owned(),
            chord,
        });
        true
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
        crate::accessibility::record_input(ui, "Filter Commands", &self.filter, true);
        if let Some(err) = &self.rebind_error {
            ui.colored_text([0.95, 0.36, 0.36, 1.0], err);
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
        let (entered, next_raw) = self.draw_chord_input(ui, idx, row);
        ui.same_line();
        if entered || ui.small_push_button(format!("Bind##bind-{idx}")) {
            let _ = self.submit_rebind(&row.operation_id, &next_raw, events);
        }
        ui.same_line();
        if ui.small_push_button(format!("Clear##clr-{idx}")) {
            self.chord_drafts
                .insert(row.operation_id.clone(), String::new());
            let _ = self.submit_rebind(&row.operation_id, "", events);
        }
        draw_qat_pin_button(ui, idx, row, events);
    }

    fn draw_chord_input(&mut self, ui: &Ui, idx: usize, row: &CustomizeRow) -> (bool, String) {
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
        crate::accessibility::record_input(
            ui,
            &format!("{} shortcut", row.display_name),
            draft,
            true,
        );
        (entered, draft.clone())
    }
}

fn parse_optional_chord(raw_chord: &str) -> Result<Option<ShortcutChord>, String> {
    let trimmed = raw_chord.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    ShortcutChord::parse(trimmed)
        .map(Some)
        .map_err(|err| err.to_string())
}

fn draw_qat_pin_button(
    ui: &Ui,
    idx: usize,
    row: &CustomizeRow,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    ui.same_line();
    let verb = if row.pinned_to_qat { "Unpin" } else { "Pin" };
    if !ui.small_push_button(format!("{verb} QAT##pin-{idx}")) {
        return;
    }
    let id = row.command_id.clone();
    events.push(if row.pinned_to_qat {
        DeclarativeGuiEvent::UnpinFromQuickAccess(id)
    } else {
        DeclarativeGuiEvent::PinToQuickAccess(id)
    });
}
