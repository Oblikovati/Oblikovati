// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a quantity field: the parameters of the document that the field can name (#4424),
//! and the values that the user accepted before (#4432).

use super::{PropertyPanelEvent, inputs::FieldStates};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::Dimension;

/// A row in the menu of a quantity field that starts a tool (#4432).
///
/// ```
/// use oblikovati_gui::declarative::QuantityTool;
/// assert_eq!(QuantityTool::Tolerance.label(), "Tolerance");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantityTool {
    /// Take the parameter of a dimension that the view shows.
    Measure,
    /// Show the dimensions of a feature first, then take the parameter of one of them.
    FeatureDimension,
    /// Edit the tolerance of the parameter that the field has.
    Tolerance,
    /// The menu is open: the next click on a dimension of the sketch can also give the value.
    Reference,
}

impl QuantityTool {
    /// The text of the menu row.
    ///
    /// ```
    /// use oblikovati_gui::declarative::QuantityTool;
    /// assert_eq!(QuantityTool::Measure.label(), "Measure");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Self::Measure => "Measure",
            Self::FeatureDimension => "Select Feature Dimension",
            Self::Tolerance => "Tolerance",
            Self::Reference => "Reference Dimension",
        }
    }

    fn event(self, field: &str) -> PropertyPanelEvent {
        PropertyPanelEvent::QuantityTool {
            field_id: field.to_owned(),
            tool: self,
        }
    }
}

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
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.same_line();
    let popup = format!("##fx-popup-{id}");
    if ui.small_sign_button(format!("fx##fx-{id}"), &format!("{label} menu")) {
        ui.open_popup(&popup);
        events.push(QuantityTool::Reference.event(id));
    }
    if let Some(_popup) = ui.popup_menu(&popup) {
        draw_parameter_popup(ui, (id, label, dimension), fields.parameters, events);
        // The field cannot take a value yet, thus the menu only shows the recent ones.
        let _waits = ui.begin_disabled(fields.disabled.contains(id));
        let recent = fields.hints.recent.and_then(|recent| recent.get(id));
        draw_recent_values(ui, id, recent.map_or(&[], Vec::as_slice), events);
    }
}

fn draw_recent_values(ui: &Ui, id: &str, values: &[String], events: &mut Vec<PropertyPanelEvent>) {
    if values.is_empty() {
        return;
    }
    ui.separator();
    ui.muted_text("Recent");
    for value in values {
        if ui.menu_row(format!("{value}##recent-{id}")) {
            let chosen = PanelValue::Expression(value.clone());
            events.push(PropertyPanelEvent::changed(id, chosen));
        }
    }
}

fn draw_parameter_popup(
    ui: &Ui,
    (id, label, dimension): (&str, &str, Dimension),
    parameters: &[(String, Dimension, String)],
    events: &mut Vec<PropertyPanelEvent>,
) {
    draw_tool_row(ui, id, QuantityTool::Measure, events);
    draw_tool_row(ui, id, QuantityTool::FeatureDimension, events);
    if ui.menu_row("Parameters") {
        let field_id = id.to_owned();
        events.push(PropertyPanelEvent::OpenParameters { field_id });
    }
    draw_tool_row(ui, id, QuantityTool::Tolerance, events);
    if let Some(_list) = ui.sub_menu("List Parameters") {
        draw_fitting_parameters(ui, (id, label, dimension), parameters, events);
    }
}

fn draw_fitting_parameters(
    ui: &Ui,
    (id, label, dimension): (&str, &str, Dimension),
    parameters: &[(String, Dimension, String)],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let fitting: Vec<_> = parameters.iter().filter(|p| p.1 == dimension).collect();
    if fitting.is_empty() {
        ui.muted_text(format!("No parameter for {label}: expected {dimension:?}"));
    }
    draw_parameters(ui, id, &fitting, events);
}

fn draw_tool_row(ui: &Ui, id: &str, tool: QuantityTool, events: &mut Vec<PropertyPanelEvent>) {
    if ui.menu_row(tool.label()) {
        let field_id = id.to_owned();
        events.push(PropertyPanelEvent::QuantityTool { field_id, tool });
    }
}

fn draw_parameters(
    ui: &Ui,
    id: &str,
    parameters: &[&(String, Dimension, String)],
    events: &mut Vec<PropertyPanelEvent>,
) {
    for (name, _, value) in parameters {
        if ui.menu_row(format!("{name} = {value}##fx-{id}-{name}")) {
            let chosen = PanelValue::Expression(name.clone());
            events.push(PropertyPanelEvent::changed(id, chosen));
        }
    }
}
