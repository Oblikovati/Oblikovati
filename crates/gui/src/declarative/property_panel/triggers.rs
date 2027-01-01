// SPDX-License-Identifier: GPL-2.0-only
//! The buttons of the panel, started by the host and not by a click.

use super::{GenericPropertyPanel, PropertyPanelEvent};

impl GenericPropertyPanel {
    /// Trigger `OK` when valid and allowed, returning `Some(PropertyPanelEvent::Ok)`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_ok(), Some(PropertyPanelEvent::Ok));
    /// ```
    pub fn trigger_ok(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_ok && spec.is_valid()).then_some(PropertyPanelEvent::Ok)
    }

    /// Trigger `Apply` when valid and allowed, returning `Some(PropertyPanelEvent::Apply)`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_apply(), Some(PropertyPanelEvent::Apply));
    /// ```
    pub fn trigger_apply(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        (spec.actions.can_apply && spec.is_valid()).then_some(PropertyPanelEvent::Apply)
    }

    /// Trigger `Cancel` when allowed, closing the panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::{GenericPropertyPanel, PropertyPanelEvent};
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Part.Extrude", "Extrude"));
    /// assert_eq!(panel.trigger_cancel(), Some(PropertyPanelEvent::Cancel));
    /// assert!(!panel.is_open());
    /// ```
    pub fn trigger_cancel(&mut self) -> Option<PropertyPanelEvent> {
        let spec = self.spec.as_ref()?;
        if !spec.actions.can_cancel {
            return None;
        }
        self.close();
        Some(PropertyPanelEvent::Cancel)
    }

    /// Request keyboard focus on `field_id` during the next rendered frame.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// let mut panel = oblikovati_gui::GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Sketch3D.Line", "Line"));
    /// panel.focus_field("length");
    /// ```
    pub fn focus_field(&mut self, field_id: &str) {
        self.pending_focus = Some(field_id.to_owned());
    }

    /// End the edit of a field after the host put a new value into it. A field in edit keeps its
    /// own text and would write it over the new value (#4405).
    ///
    /// # Example
    /// ```
    /// let mut panel = oblikovati_gui::GenericPropertyPanel::default();
    /// panel.end_field_edit();
    /// ```
    pub fn end_field_edit(&mut self) {
        self.ends_old_edit = true;
    }

    /// Give the keyboard to a field after the host put a new value into it.
    ///
    /// # Example
    /// ```
    /// let mut panel = oblikovati_gui::GenericPropertyPanel::default();
    /// panel.edit_new_value("text");
    /// ```
    pub fn edit_new_value(&mut self, field_id: &str) {
        self.end_field_edit();
        self.focus_field(field_id);
    }

    pub(super) fn end_old_edit(&mut self, ui: &imgui::Ui) {
        if std::mem::take(&mut self.ends_old_edit) {
            crate::widget_abi::end_text_edit(ui);
        }
    }

    /// The field that had the keyboard last. A click in the view takes the keyboard away, and the
    /// host can put a value into this field.
    ///
    /// # Example
    /// ```
    /// let panel = oblikovati_gui::GenericPropertyPanel::default();
    /// assert_eq!(panel.last_field(), None);
    /// ```
    pub fn last_field(&self) -> Option<&str> {
        self.last_field.as_deref()
    }
}
