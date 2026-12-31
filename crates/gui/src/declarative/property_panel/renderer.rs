// SPDX-License-Identifier: GPL-2.0-only
//! Draw the fields, the messages and the buttons of a panel.

use super::{
    CustomViewDrawer, PropertyPanelEvent, controls, diagnostics, inputs::PanelHints, pages,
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
        let extras = (custom_drawer, PanelHints::default());
        draw_with_hints(ui, spec, active_selector, extras, events);
    }
}

/// Draw a panel with the values that the user accepted before, and with the field for the keyboard.
pub(super) fn draw_with_hints(
    ui: &Ui,
    spec: &mut PropertyPanelSpec,
    active_selector: &mut Option<String>,
    extras: (Option<CustomViewDrawer<'_>>, PanelHints<'_>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    let diagnostics = spec.validate();
    let (faults, hints) = diagnostics::faults_and_hints(&diagnostics);
    let footer = diagnostics::footer_height(ui, &faults);
    let focus = extras.1.focus;
    crate::widget_abi::scrolling_fields(ui, c"##panel-fields", footer, || {
        pages::draw_sections(ui, spec, active_selector, extras, events);
        crate::declarative::command_illustration::draw_in_panel(ui, &spec.command_id);
        diagnostics::draw_diagnostics(ui, &hints);
    });
    diagnostics::draw_diagnostics(ui, &faults);
    ui.separator();
    controls::draw_lifecycle_actions(ui, spec, (&diagnostics, focus), events);
}
