// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a quantity field: the parameters of the document that the field can name (#4424).

use super::PropertyPanelEvent;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::Dimension;

impl super::GenericPropertyPanel {
    /// Give the parameters that a quantity field can name: name, dimension, and value.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_foundation::Dimension;
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.open(PropertyPanelSpec::new("Create.Extrude", "Extrude"));
    /// panel.offer_parameters(vec![("Depth".into(), Dimension::Length, "4 mm".into())]);
    /// assert_eq!(panel.spec().unwrap().parameters.len(), 1);
    /// ```
    pub fn offer_parameters(&mut self, parameters: Vec<(String, Dimension, String)>) {
        if let Some(spec) = self.spec.as_mut() {
            spec.parameters = parameters;
        }
    }
}

/// Draw the menu button after the field. A parameter with another dimension cannot be the value of
/// the field, thus the list does not have it.
pub(super) fn draw_parameter_menu(
    ui: &Ui,
    (id, label, dimension): (&str, &str, Dimension),
    parameters: &[(String, Dimension, String)],
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.same_line();
    let popup = format!("##fx-popup-{id}");
    if ui.small_sign_button(format!("fx##fx-{id}"), &format!("{label} menu")) {
        ui.open_popup(&popup);
    }
    let Some(_popup) = ui.popup_menu(&popup) else {
        return;
    };
    if ui.menu_row("Parameters") {
        events.push(PropertyPanelEvent::OpenParameters);
    }
    let Some(_list) = ui.sub_menu("List Parameters") else {
        return;
    };
    let fitting = parameters.iter().filter(|(_, own, _)| *own == dimension);
    let mut fitting = fitting.peekable();
    if fitting.peek().is_none() {
        ui.muted_text(format!("No parameter for {label}: expected {dimension:?}"));
    }
    for (name, _, value) in fitting {
        if ui.menu_row(format!("{name} = {value}##fx-{id}-{name}")) {
            events.push(PropertyPanelEvent::FieldChanged {
                field_id: id.to_owned(),
                value: PanelValue::Expression(name.clone()),
            });
        }
    }
}
