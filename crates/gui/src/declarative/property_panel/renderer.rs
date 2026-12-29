// SPDX-License-Identifier: GPL-2.0-only
//! Draw the fields, the messages and the buttons of a panel.

use super::{
    CustomViewDrawer, PropertyPanelEvent, controls, diagnostics, pages, recent_values::FieldValues,
};
use imgui::Ui;
use oblikovati_command_core::PropertyPanelSpec;

/// Stateless ImGui renderer for any [`PropertyPanelSpec`].
pub struct PropertyPanelRenderer;

impl PropertyPanelRenderer {
    /// Render the interior controls, diagnostics, and lifecycle actions of `spec`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::PropertyPanelSpec;
    /// # use oblikovati_gui::{PropertyPanelEvent, PropertyPanelRenderer};
    /// # fn render(ui: &imgui::Ui) {
    /// let mut spec = PropertyPanelSpec::new("Part.Extrude", "Extrude");
    /// let mut active_selector = None;
    /// let mut events: Vec<PropertyPanelEvent> = Vec::new();
    /// PropertyPanelRenderer::draw_spec(ui, &mut spec, &mut active_selector, None, &mut events);
    /// # }
    /// ```
    pub fn draw_spec(
        ui: &Ui,
        spec: &mut PropertyPanelSpec,
        active_selector: &mut Option<String>,
        custom_drawer: Option<CustomViewDrawer<'_>>,
        events: &mut Vec<PropertyPanelEvent>,
    ) {
        draw_with_recent(ui, spec, active_selector, (custom_drawer, None), events);
    }
}

/// Draw a panel, with the values that the user accepted before in the menus of its fields.
pub(super) fn draw_with_recent(
    ui: &Ui,
    spec: &mut PropertyPanelSpec,
    active_selector: &mut Option<String>,
    (custom_drawer, recent): (Option<CustomViewDrawer<'_>>, Option<&FieldValues>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    let diagnostics = spec.validate();
    let (faults, hints) = diagnostics::faults_and_hints(&diagnostics);
    let footer = diagnostics::footer_height(ui, &faults);
    crate::widget_abi::scrolling_fields(ui, c"##panel-fields", footer, || {
        let extras = (custom_drawer, recent);
        pages::draw_sections(ui, spec, active_selector, extras, events);
        diagnostics::draw_diagnostics(ui, &hints);
    });
    diagnostics::draw_diagnostics(ui, &faults);
    ui.separator();
    controls::draw_lifecycle_actions(ui, spec, &diagnostics, events);
}
