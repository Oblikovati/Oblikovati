// SPDX-License-Identifier: GPL-2.0-only
//! Unified Model Browser panel dispatching both right-click `"Edit Feature"` and row double-click
//! through a single `DeclarativeGuiEvent::EditFeature(FeatureId)` path for editable Part features.

use super::DeclarativeGuiEvent;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::FeatureId;

/// Canonical docked title & stable identity for the declarative Model Browser.
pub const DECLARATIVE_MODEL_BROWSER_TITLE: &str = "Model###declarative-model-browser";

/// Plain row data rendered in [`DeclarativeModelBrowser`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowserFeatureRow {
    pub id: FeatureId,
    pub name: String,
    pub kind: &'static str,
    pub editable: bool,
    pub suppressed: bool,
    pub healthy: bool,
    pub health_summary: String,
    /// What the browser adds to the name while Show Extended Names is on.
    pub extended_name: Option<String>,
}

/// Dockable Model Browser window dispatching unified feature editing.
pub struct DeclarativeModelBrowser {
    open: DockableState,
    selected: Option<FeatureId>,
}

impl Default for DeclarativeModelBrowser {
    fn default() -> Self {
        let open = DockableState::default();
        open.set_open(true);
        Self {
            open,
            selected: None,
        }
    }
}

impl DockableWindow for DeclarativeModelBrowser {}

impl DeclarativeModelBrowser {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DECLARATIVE_MODEL_BROWSER_TITLE, &self.open)
    }

    /// Returns whether the declarative model browser window is currently open.
    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Opens or closes the declarative model browser window.
    pub fn set_open(&mut self, open: bool) {
        self.open.set_open(open);
    }

    /// Returns the currently selected feature identifier in the model browser, if any.
    pub fn selected(&self) -> Option<FeatureId> {
        self.selected
    }

    /// Trigger unified feature edit for an editable row (shared by right-click and double-click).
    pub fn trigger_edit_row(
        &mut self,
        row: &BrowserFeatureRow,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.selected = Some(row.id);
        if row.editable {
            events.push(DeclarativeGuiEvent::EditFeature(row.id));
        }
    }

    /// Trigger unified feature edit directly by [`FeatureId`].
    pub fn trigger_edit_feature(
        &mut self,
        feature_id: FeatureId,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.selected = Some(feature_id);
        events.push(DeclarativeGuiEvent::EditFeature(feature_id));
    }

    /// Draw the Model Browser tree inside an active ImGui frame.
    pub fn draw(
        &mut self,
        ui: &Ui,
        document_title: &str,
        rows: &[BrowserFeatureRow],
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        if !self.open.is_open() {
            return;
        }
        let mut open = true;
        crate::widget_abi::window_size(ui, [260., 460.], imgui::Condition::FirstUseEver);
        Self::dockable_window(ui, DECLARATIVE_MODEL_BROWSER_TITLE, &mut open)
            .build(|| self.draw_tree_body(ui, document_title, rows, events));
        self.open.set_open(open);
    }

    fn draw_tree_body(
        &mut self,
        ui: &Ui,
        document_title: &str,
        rows: &[BrowserFeatureRow],
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        ui.plain_text(document_title);
        let role = crate::GuiAccessibleRole::TreeItem;
        crate::accessibility::record_last_item(ui, role, document_title, true);
        ui.separator();
        if rows.is_empty() {
            return ui.muted_text("No features yet");
        }
        for row in rows {
            self.draw_row(ui, row, events);
        }
    }

    fn draw_row(
        &mut self,
        ui: &Ui,
        row: &BrowserFeatureRow,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let suffix = row_status_suffix(row);
        let label = format!("{} ({}){suffix}##brow-{}", row.name, row.kind, row.id.raw());
        let _color = (!row.healthy).then(|| {
            crate::widget_abi::push_style_color(ui, StyleColor::Text, [0.95, 0.36, 0.36, 1.0])
        });
        let clicked =
            crate::widget_abi::selectable(ui, &label, self.selected == Some(row.id), row.editable);
        let role = crate::GuiAccessibleRole::TreeItem;
        crate::accessibility::record_last_item(ui, role, &row.name, !row.suppressed);
        if clicked {
            self.handle_row_click(ui, row, events);
        }
        self.draw_row_context_menu(ui, row, events);
    }

    fn handle_row_click(
        &mut self,
        ui: &Ui,
        row: &BrowserFeatureRow,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.selected = Some(row.id);
        if row.editable && ui.is_mouse_double_clicked(MouseButton::Left) {
            self.trigger_edit_feature(row.id, events);
        }
    }

    fn draw_row_context_menu(
        &mut self,
        ui: &Ui,
        row: &BrowserFeatureRow,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let Some(_ctx) = ui.item_menu(None) else {
            return;
        };
        self.selected = Some(row.id);
        if row.editable && ui.menu_row("Edit Feature") {
            self.trigger_edit_feature(row.id, events);
        }
    }
}

fn row_status_suffix(row: &BrowserFeatureRow) -> &'static str {
    if row.suppressed {
        " [Suppressed]"
    } else if !row.healthy {
        " [!]"
    } else {
        ""
    }
}
