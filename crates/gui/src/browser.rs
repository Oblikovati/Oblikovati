// SPDX-License-Identifier: GPL-2.0-only
//! Unified Model Browser state where BOTH double-click and right-click `"Edit Feature"`
//! dispatch uniformly to `GuiIntent::EditFeature(FeatureId)` for EVERY feature kind (T10 #4273).

use crate::engine::GuiIntent;
use oblikovati_foundation::FeatureId;
use serde::{Deserialize, Serialize};

/// One feature row rendered inside the Model Browser tree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserFeatureRow {
    pub id: FeatureId,
    pub name: String,
    pub kind_label: String,
    pub suppressed: bool,
    pub healthy: bool,
}

/// Model Browser tree state with uniform right-click & double-click feature editing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelBrowserState {
    pub rows: Vec<BrowserFeatureRow>,
    pub selected: Option<FeatureId>,
}

impl ModelBrowserState {
    pub fn set_rows(&mut self, rows: Vec<BrowserFeatureRow>) {
        self.rows = rows;
    }

    pub fn select(&mut self, id: FeatureId) {
        self.selected = Some(id);
    }

    /// Double-clicking ANY feature row opens its Feature Properties panel in Edit mode.
    pub fn on_double_click(&self, id: FeatureId) -> Option<GuiIntent> {
        self.rows
            .iter()
            .any(|r| r.id == id)
            .then_some(GuiIntent::EditFeature(id))
    }

    /// Right-clicking `"Edit Feature"` on ANY feature row opens the exact same Edit intent.
    pub fn on_context_edit(&self, id: FeatureId) -> Option<GuiIntent> {
        self.rows
            .iter()
            .any(|r| r.id == id)
            .then_some(GuiIntent::EditFeature(id))
    }

    pub fn on_context_toggle_suppress(&self, id: FeatureId) -> Option<GuiIntent> {
        let row = self.rows.iter().find(|r| r.id == id)?;
        Some(GuiIntent::ToggleSuppressFeature {
            id,
            suppressed: !row.suppressed,
        })
    }

    pub fn on_context_delete(&self, id: FeatureId) -> Option<GuiIntent> {
        self.rows
            .iter()
            .any(|r| r.id == id)
            .then_some(GuiIntent::DeleteFeature(id))
    }
}
