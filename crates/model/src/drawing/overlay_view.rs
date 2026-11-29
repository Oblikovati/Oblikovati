// SPDX-License-Identifier: GPL-2.0-only
//! Authored drawing Overlay view specifications attached to a parent placed model view.
use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, break_view::view_index, spelling,
    validation::require_label,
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

    /// Expand property tokens in the overlay label template when label visibility is enabled.
    pub fn rendered_label(&self) -> String {
        if !self.show_label {
            return String::new();
        }
        let template = if self.label_format.is_empty() {
            DEFAULT_OVERLAY_LABEL_FORMAT
        } else {
            self.label_format.as_str()
        };
        template
            .replace("<MODEL STATE>", &self.model_state)
            .replace("<DESIGN VIEW>", &self.design_view)
            .replace("<VIEW>", &self.name)
    }
}

/// Editable fields for updating an existing Overlay view in place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawingOverlayEdit {
    pub name: Option<String>,
    pub model_state: Option<String>,
    pub design_view: Option<String>,
    pub tangent_edges: Option<bool>,
    pub foreshortened: Option<bool>,
    pub user_work_features: Option<bool>,
    pub show_label: Option<bool>,
    pub label_format: Option<String>,
    pub style: Option<DrawingViewStyle>,
    pub layer: Option<DrawingOverlayLayer>,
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
        if sheet.views[idx]
            .overlays
            .iter()
            .any(|ov| ov.name == normalized.name)
        {
            return Err(DrawingError(format!(
                "view {:?}: overlay {:?} already exists",
                parent_view, normalized.name
            )));
        }
        let assigned = normalized.name.clone();
        sheet.views[idx].overlays.push(normalized);
        Ok(assigned)
    }

    /// Update an existing Overlay view on `parent_view` in place.
    pub fn edit_view_overlay(
        &mut self,
        sheet_index: usize,
        parent_view: &str,
        overlay_name: &str,
        edit: DrawingOverlayEdit,
    ) -> Result<String, DrawingError> {
        let sheet = self.sheet_mut(sheet_index)?;
        let idx = view_index(sheet, parent_view)?;
        let ov_idx = sheet.views[idx]
            .overlays
            .iter()
            .position(|ov| ov.name == overlay_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "view {:?}: overlay {:?} not found",
                    parent_view, overlay_name
                ))
            })?;
        let mut updated = sheet.views[idx].overlays[ov_idx].clone();
        if let Some(name) = edit.name
            && !name.trim().is_empty()
        {
            updated.name = name;
        }
        if let Some(model_state) = edit.model_state {
            updated.model_state = model_state;
        }
        if let Some(design_view) = edit.design_view {
            updated.design_view = design_view;
        }
        if let Some(tangent_edges) = edit.tangent_edges {
            updated.tangent_edges = tangent_edges;
        }
        if let Some(foreshortened) = edit.foreshortened {
            updated.foreshortened = foreshortened;
        }
        if let Some(user_work_features) = edit.user_work_features {
            updated.user_work_features = user_work_features;
        }
        if let Some(show_label) = edit.show_label {
            updated.show_label = show_label;
        }
        if let Some(label_format) = edit.label_format {
            updated.label_format = label_format;
        }
        if let Some(style) = edit.style {
            updated.style = style;
        }
        if let Some(layer) = edit.layer {
            updated.layer = layer;
        }
        updated = updated.normalized();
        updated.validate()?;
        if updated.name != overlay_name
            && sheet.views[idx]
                .overlays
                .iter()
                .any(|ov| ov.name == updated.name)
        {
            return Err(DrawingError(format!(
                "view {:?}: overlay {:?} already exists",
                parent_view, updated.name
            )));
        }
        let final_name = updated.name.clone();
        sheet.views[idx].overlays[ov_idx] = updated;
        Ok(final_name)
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
        let ov_idx = sheet.views[idx]
            .overlays
            .iter()
            .position(|ov| ov.name == overlay_name)
            .ok_or_else(|| {
                DrawingError(format!(
                    "view {:?}: overlay {:?} not found",
                    parent_view, overlay_name
                ))
            })?;
        sheet.views[idx].overlays.remove(ov_idx);
        Ok(())
    }
}

fn default_primary() -> String {
    DEFAULT_OVERLAY_MODEL_STATE.into()
}

fn default_label_format() -> String {
    DEFAULT_OVERLAY_LABEL_FORMAT.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::BASE_VIEW_FRONT;

    fn doc_with_base_view() -> DrawingDocument {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1.0, [100.0, 100.0]).unwrap(),
        )
        .unwrap();
        doc
    }

    #[test]
    fn add_edit_and_remove_overlay_round_trip() {
        let mut doc = doc_with_base_view();
        let name = doc
            .add_view_overlay(0, "VIEW:1", DrawingOverlaySpec::new(""))
            .unwrap();
        assert_eq!(name, "VIEW:2");
        let ov = &doc.sheets()[0].views[0].overlays[0];
        assert_eq!(ov.model_state, "Primary");
        assert_eq!(ov.design_view, "Primary");
        assert!(!ov.tangent_edges);
        assert!(!ov.foreshortened);
        assert!(!ov.show_label);
        assert_eq!(ov.layer, DrawingOverlayLayer::AsOverlay);
        assert_eq!(ov.rendered_label(), "");

        doc.edit_view_overlay(
            0,
            "VIEW:1",
            &name,
            DrawingOverlayEdit {
                tangent_edges: Some(true),
                foreshortened: Some(true),
                layer: Some(DrawingOverlayLayer::AsParts),
                show_label: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        let ov = &doc.sheets()[0].views[0].overlays[0];
        assert!(ov.tangent_edges);
        assert!(ov.foreshortened);
        assert_eq!(ov.layer, DrawingOverlayLayer::AsParts);
        assert_eq!(ov.rendered_label(), "[Primary]");

        doc.edit_view_overlay(
            0,
            "VIEW:1",
            &name,
            DrawingOverlayEdit {
                tangent_edges: Some(false),
                show_label: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        let ov = &doc.sheets()[0].views[0].overlays[0];
        assert!(!ov.tangent_edges);
        assert!(!ov.foreshortened);
        assert_eq!(ov.rendered_label(), "");

        doc.remove_view_overlay(0, "VIEW:1", &name).unwrap();
        assert!(doc.sheets()[0].views[0].overlays.is_empty());
    }
}
