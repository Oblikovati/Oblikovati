// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Overlay view specifications attached to a parent placed model view.
use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, DrawingTextStyleRun,
    break_view::view_index, spelling, text_note::sync_runs_with_text, validation::require_label,
    view_items::replace_named,
};
use oblikovati_api::types::{DrawingViewStyle, HIDDEN_LINE_VIEW_STYLE};
use serde::{Deserialize, Serialize};

pub const DEFAULT_OVERLAY_MODEL_STATE: &str = "Primary";
pub const DEFAULT_OVERLAY_DESIGN_VIEW: &str = "Primary";
pub const DEFAULT_OVERLAY_LABEL_FORMAT: &str = "[<MODEL STATE>]";

/// Layer assignment policy for an overlay view's projected geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingOverlayLayer {
    #[default]
    AsOverlay,
    AsParts,
}

impl DrawingOverlayLayer {
    pub const ALL: [Self; 2] = [Self::AsOverlay, Self::AsParts];

    /// Return the display label for this overlay layer mode.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AsOverlay => "As Overlay",
            Self::AsParts => "As Parts",
        }
    }
}

/// Authored Overlay view attached to a parent placed model view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingOverlaySpec {
    pub name: String,
    #[serde(default = "default_primary")]
    pub model_state: String,
    #[serde(default = "default_primary")]
    pub design_view: String,
    #[serde(default)]
    pub tangent_edges: bool,
    #[serde(default)]
    pub foreshortened: bool,
    #[serde(default)]
    pub user_work_features: bool,
    #[serde(default)]
    pub show_label: bool,
    #[serde(default = "default_label_format")]
    pub label_format: String,
    /// The formatting of the label; empty when all of it is plain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub label_runs: Vec<DrawingTextStyleRun>,
    #[serde(default, with = "spelling::view_style")]
    pub style: DrawingViewStyle,
    #[serde(default)]
    pub layer: DrawingOverlayLayer,
}

impl DrawingOverlaySpec {
    /// Create a default overlay spec with the Primary representation and hidden label.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            model_state: DEFAULT_OVERLAY_MODEL_STATE.into(),
            design_view: DEFAULT_OVERLAY_DESIGN_VIEW.into(),
            tangent_edges: false,
            foreshortened: false,
            user_work_features: false,
            show_label: false,
            label_format: DEFAULT_OVERLAY_LABEL_FORMAT.into(),
            label_runs: Vec::new(),
            style: HIDDEN_LINE_VIEW_STYLE,
            layer: DrawingOverlayLayer::AsOverlay,
        }
    }

    /// Normalize dependent display options (Foreshortened requires Tangent Edges).
    pub fn normalized(mut self) -> Self {
        if !self.tangent_edges {
            self.foreshortened = false;
        }
        if self.model_state.trim().is_empty() {
            self.model_state = DEFAULT_OVERLAY_MODEL_STATE.into();
        }
        if self.design_view.trim().is_empty() {
            self.design_view = DEFAULT_OVERLAY_DESIGN_VIEW.into();
        }
        if self.label_format.is_empty() {
            self.label_format = DEFAULT_OVERLAY_LABEL_FORMAT.into();
        }
        self
    }

    /// Validate identifier, representation names, style, and label template.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("overlay name", &self.name)?;
        require_label("overlay model state", &self.model_state)?;
        require_label("overlay design view", &self.design_view)?;
        if self.label_format.contains('\0') {
            return Err(DrawingError(format!(
                "overlay {:?}: expected label format without NUL characters",
                self.name
            )));
        }
        if spelling::view_style::name(&self.style).is_none() {
            return Err(DrawingError(format!(
                "overlay {:?}, style {:?}: expected canonical drawing view style",
                self.name, self.style
            )));
        }
        Ok(())
    }

    /// The label as the sheet shows it; empty when the user hides it.
    pub fn rendered_label(&self) -> String {
        let runs = self.styled_label();
        runs.iter().map(|run| run.text.as_str()).collect()
    }

    /// The pieces of the label with their formatting; none when the user hides the label.
    pub(crate) fn styled_label(&self) -> Vec<DrawingTextStyleRun> {
        if !self.show_label {
            return Vec::new();
        }
        let mut runs = match &self.label_runs[..] {
            [] => vec![DrawingTextStyleRun::plain(self.label_format.clone())],
            runs => sync_runs_with_text(runs, &self.label_format),
        };
        for run in &mut runs {
            run.text = self.with_values(&run.text);
        }
        runs
    }

    fn with_values(&self, text: &str) -> String {
        text.replace("<MODEL STATE>", &self.model_state)
            .replace("<DESIGN VIEW>", &self.design_view)
            .replace("<VIEW>", &self.name)
    }
}

/// Return the next unused view identifier (`VIEW:2`, `VIEW:3`, ...) across a sheet's views and overlays.
pub fn next_overlay_name(views: &[DrawingBaseViewDefinition]) -> String {
    let mut index = views.len().saturating_add(1).max(2);
    loop {
        let candidate = format!("VIEW:{index}");
        let taken = views.iter().any(|view| {
            view.name == candidate || view.overlays.iter().any(|ov| ov.name == candidate)
        });
        if !taken {
            return candidate;
        }
        index += 1;
    }
}

pub(super) fn validate_overlays(overlays: &[DrawingOverlaySpec]) -> Result<(), DrawingError> {
    for spec in overlays {
        spec.validate()?;
    }
    Ok(())
}

impl DrawingDocument {
    /// Add an Overlay view to `parent_view` on `sheet_index`. Assigns a default identifier if empty.
    pub fn add_view_overlay(
        &mut self,
        sheet_index: usize,
        parent_view: &str,
        spec: DrawingOverlaySpec,
    ) -> Result<String, DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, parent_view)?;
        let mut normalized = spec.normalized();
        if normalized.name.trim().is_empty() {
            normalized.name = next_overlay_name(&sheet.views);
        }
        normalized.validate()?;
        ensure_unique_overlay(&sheet.views[idx].overlays, parent_view, &normalized.name)?;
        let assigned = normalized.name.clone();
        sheet.views[idx].overlays.push(normalized);
        Ok(assigned)
    }

    /// Give an overlay of a view new values. The name of `spec` tells which one changes.
    /// Example: `drawing.replace_view_overlay(0, "VIEW1", spec)?` with the name of an overlay of the view.
    pub fn replace_view_overlay(
        &mut self,
        sheet_index: usize,
        parent_view: &str,
        spec: DrawingOverlaySpec,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, parent_view)?;
        let spec = spec.normalized();
        spec.validate()?;
        let items = &mut sheet.views[idx].overlays;
        replace_named(items, |item| &item.name, parent_view, spec)
    }

    /// Remove an Overlay view from `parent_view` on `sheet_index`.
    pub fn remove_view_overlay(
        &mut self,
        sheet_index: usize,
        parent_view: &str,
        overlay_name: &str,
    ) -> Result<(), DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, parent_view)?;
        let overlays = &mut sheet.views[idx].overlays;
        let ov_idx = overlays
            .iter()
            .position(|ov| ov.name == overlay_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "view {parent_view:?}: overlay {overlay_name:?} not found"
                ))
            })?;
        overlays.remove(ov_idx);
        Ok(())
    }
}

fn ensure_unique_overlay(
    overlays: &[DrawingOverlaySpec],
    parent_view: &str,
    name: &str,
) -> Result<(), DrawingError> {
    if overlays.iter().any(|ov| ov.name == name) {
        return Err(DrawingError(format!(
            "view {parent_view:?}: overlay {name:?} already exists"
        )));
    }
    Ok(())
}

fn default_primary() -> String {
    DEFAULT_OVERLAY_MODEL_STATE.into()
}

fn default_label_format() -> String {
    DEFAULT_OVERLAY_LABEL_FORMAT.into()
}

#[cfg(test)]
#[path = "overlay_view_tests.rs"]
mod tests;
