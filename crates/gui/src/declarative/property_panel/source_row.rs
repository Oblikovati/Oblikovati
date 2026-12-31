// SPDX-License-Identifier: GPL-2.0-only
//! The line that goes from the panel of a feature to the sketch of this feature.

use super::{GenericPropertyPanel, PropertyPanelEvent};
use crate::declarative::source_breadcrumb::{GuiSourceBreadcrumb, SourceStep, draw_steps};
use imgui::Ui;

impl GenericPropertyPanel {
    /// Name the feature that the open panel edits, and its source sketch.
    ///
    /// # Example
    /// ```
    /// let mut panel = oblikovati_gui::GenericPropertyPanel::default();
    /// panel.name_source(None);
    /// assert!(panel.source().is_none());
    /// ```
    pub fn name_source(&mut self, source: Option<GuiSourceBreadcrumb>) {
        self.source = source;
    }

    /// The feature that the open panel edits, and its source sketch.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_gui::GenericPropertyPanel::default().source().is_none());
    /// ```
    pub fn source(&self) -> Option<&GuiSourceBreadcrumb> {
        self.source.as_ref()
    }

    pub(super) fn draw_source(&self, ui: &Ui, events: &mut Vec<PropertyPanelEvent>) {
        let Some(steps) = self.source() else {
            return;
        };
        if draw_steps(ui, steps, SourceStep::Feature).is_some() {
            events.push(PropertyPanelEvent::EditSource(steps.sketch.0));
        }
    }
}
