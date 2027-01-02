// SPDX-License-Identifier: GPL-2.0-only
//! Helper methods and validation for `GuiCommandState`.
use super::GuiCommandState;

/// The current authoring workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiAuthoringContext {
    #[default]
    NoDocument,
    OtherDocument,
    Part,
    Sketch,
    Freeform,
    ShapeGenerator,
}

/// Who owns the application window frame: its minimize, maximize, and close controls and
/// the title-bar drag and double-click gestures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiWindowChrome {
    /// A desktop window; the application draws and handles its own frame controls.
    #[default]
    Application,
    /// A browser tab; the browser owns the window, so the application draws no frame controls.
    Browser,
}

/// Live Freeform ribbon display toggles projected onto [`GuiCommandState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiFreeformDisplay {
    pub smooth: bool,
    pub translucent: bool,
    pub select_through: bool,
}

impl Default for GuiFreeformDisplay {
    fn default() -> Self {
        Self {
            smooth: true,
            translucent: false,
            select_through: true,
        }
    }
}

impl GuiCommandState {
    /// Whether the active Freeform editing display is smooth (true) or faceted (false).
    ///
    /// Example: `assert!(GuiCommandState::default().freeform_smooth_display());`
    pub fn freeform_smooth_display(&self) -> bool {
        self.freeform_display.smooth
    }

    /// Find an unambiguous sketch for starting a placement from the Part workspace.
    /// For example, `state.placement_sketch_entry()` returns None for an empty Part.
    pub fn placement_sketch_entry(&self) -> Option<(u64, oblikovati_foundation::DocumentSketchId)> {
        if self.authoring != GuiAuthoringContext::Part
            || self.document_type != Some(oblikovati_api::types::DOCUMENT_PART)
            || self.transaction_open
        {
            return None;
        }
        let [sketch] = self.browser.as_ref()?.sketches.as_slice() else {
            return None;
        };
        sketch.inspection.as_ref().ok()?;
        Some((self.document?, sketch.id))
    }

    pub(crate) fn active_express(&self) -> bool {
        self.documents
            .iter()
            .any(|row| Some(row.id) == self.document && row.express)
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        crate::history_browser::validate_histories(&self.histories)?;
        crate::dimension_labels::validate_dimension_labels(&self.dimension_labels)?;
        crate::document_tabs::validate_documents(&self.documents)?;
        self.validate_model_states()?;
        self.validate_browser()?;
        self.validate_history_labels()?;
        self.parameters.iter().try_for_each(validate_parameter_row)
    }

    fn validate_model_states(&self) -> Result<(), String> {
        for (id, name) in &self.document_model_states {
            if name.contains('\0') || !self.documents.iter().any(|document| document.id == *id) {
                return Err(format!(
                    "document model state {id}={name:?}: expected an open document and text without NUL"
                ));
            }
        }
        Ok(())
    }

    fn validate_browser(&self) -> Result<(), String> {
        if self.browser.is_some() && self.document.is_none() {
            return Err("GUI browser document None: expected an active document identity".into());
        }
        if let Some(browser) = &self.browser {
            browser.validate()?;
        }
        Ok(())
    }

    fn validate_history_labels(&self) -> Result<(), String> {
        let named = [&self.undo_label, &self.redo_label].into_iter().flatten();
        for label in named.chain(&self.undo_labels) {
            if label.contains('\0') {
                return Err(format!(
                    "GUI history label {label:?}: expected text without NUL"
                ));
            }
        }
        Ok(())
    }
}

fn validate_parameter_row(parameter: &oblikovati_api::wire::ParameterInfo) -> Result<(), String> {
    for value in [
        &parameter.name,
        &parameter.kind,
        &parameter.expression,
        &parameter.value,
        &parameter.health,
    ] {
        if value.contains('\0') {
            return Err(format!(
                "GUI parameter value {value:?}: expected text without NUL"
            ));
        }
    }
    Ok(())
}
