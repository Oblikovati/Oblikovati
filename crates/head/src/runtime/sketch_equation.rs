// SPDX-License-Identifier: GPL-2.0-only
//! Equation Curve in the window (#4430): the form for the next curve, and the warning about
//! equations that give no curve.

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, SketchPickCheck};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_gui::{GuiBrowserEquationCurve, GuiModelBrowser, GuiSheetNotice};
use oblikovati_workspace::DocumentFiles;

pub(super) const EQUATION_CURVE: &str = "Sketch.EquationCurve";
/// The choice between a parametric and an explicit equation.
pub(super) const EQUATION_FORM: &str = "form";
/// The choice between Cartesian and polar coordinates.
pub(super) const EQUATION_SYSTEM: &str = "system";
/// The button that shows why the equations give no curve.
pub(super) const EQUATION_WARNING: &str = "equation_warning";

/// The first equation. The user can type it as soon as the panel is open.
const FIRST_EQUATION: &str = "text";
const SECOND_EQUATION: &str = "second";
/// A row that only the options of the panel have.
const OPTIONS_ROW: &str = "Auto Fade";
/// The boxes that show the units of the equations and the place of the curve.
const EQUATION_VIEWS: [&str; 2] = ["units", "transform"];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The equation curves of each sketch of the active part.
    pub(super) fn read_equation_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().sketches());
        let rows = sketches.into_iter().flatten().flat_map(|sketch| {
            let curves = sketch.geometry().equation_curves().iter();
            curves.map(|curve| GuiBrowserEquationCurve {
                sketch: sketch.id(),
                id: SketchLocalEntityId(curve.id.0),
                ordinal: curve.ordinal,
            })
        });
        browser.equation_curves = rows.collect();
    }

    /// Start Equation Curve with the values of the curve `id`, to change them.
    pub(super) fn edit_equation_curve(&mut self, id: SketchLocalEntityId) -> Result<(), String> {
        let values = self.workspace.equation_curve_values(id.0);
        let values = values.ok_or_else(|| {
            format!("Edit Equation Curve: expected a curve of the open sketch, got {id:?}")
        })?;
        drop(self.workspace.escape_command_line());
        self.start_tool_with(EQUATION_CURVE, values)?;
        self.frame.scene_dirty = true;
        self.show_sketch_tool_panel();
        self.focus_first_equation();
        Ok(())
    }

    /// The user types the first equation without a click on its field.
    fn focus_first_equation(&mut self) {
        let panel = self.shell.property_panel_mut();
        panel.focus_field(FIRST_EQUATION);
    }

    /// A choice in the panel does not take the keyboard from the equations.
    pub(super) fn keep_equation_focus(&mut self, field: &str) {
        let is_choice = matches!(field, EQUATION_FORM | EQUATION_SYSTEM);
        let keeps = is_choice || EQUATION_VIEWS.contains(&field);
        if keeps && self.active_sketch_tool().as_deref() == Some(EQUATION_CURVE) {
            self.focus_first_equation();
        }
    }

    /// Put the parameter `name` of a clicked dimension into the equation that the user edits.
    /// False when no equation waits for it.
    pub(super) fn put_name_into_equation(&mut self, name: &str) -> bool {
        if self.active_sketch_tool().as_deref() != Some(EQUATION_CURVE) {
            return false;
        }
        let edited = self.shell.property_panel().last_field().map(str::to_owned);
        let Some(field) = edited.filter(|id| [FIRST_EQUATION, SECOND_EQUATION].contains(&&**id))
        else {
            return false;
        };
        let text = PanelValue::Text(self.typed_equation(&field) + name);
        self.forward_repl_field_change(&field, text);
        self.shell.property_panel_mut().edit_new_value(&field);
        self.frame.scene_dirty = true;
        true
    }

    /// Escape in the open options of the panel closes the options and ends the command.
    pub(super) fn cancel_equation_from_options(&mut self) -> bool {
        let is_equation = self.active_sketch_tool().as_deref() == Some(EQUATION_CURVE);
        let mut shown = self.frame.accessible_widgets.iter();
        let has_options = self.frame.popup_open && shown.any(|it| it.label == OPTIONS_ROW);
        if !is_equation || !has_options {
            return false;
        }
        self.frame.popup_open = false;
        self.escape_active_interaction();
        true
    }

    fn typed_equation(&self, field: &str) -> String {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        match values.get(field) {
            // The zero of a new curve is no part of the equation of the user.
            Some(PanelValue::Text(text)) if text.trim() != "0" => text.clone(),
            _ => String::new(),
        }
    }

    /// The next curve starts with the form of this one. Its equations start again.
    pub(super) fn keep_equation_settings(&mut self) {
        if self.active_sketch_tool().as_deref() == Some(EQUATION_CURVE) {
            self.frame.sketch_input.equation = self.kept_sizes();
        }
    }

    pub(super) fn restore_equation_settings(&mut self, command: &str) {
        if command != EQUATION_CURVE {
            return;
        }
        for (field, value) in self.frame.sketch_input.equation.clone() {
            self.workspace.edit_active_tool_field(&field, value);
        }
        self.show_sketch_tool_panel();
        self.focus_first_equation();
    }

    /// The tool gives the reason for any pick, because it takes none.
    fn equation_error(&self) -> Option<String> {
        if self.active_sketch_tool().as_deref() != Some(EQUATION_CURVE) {
            return None;
        }
        match self.workspace.check_sketch_pick([0.0; 2], 0.0) {
            SketchPickCheck::Refused { reason, .. } => reason,
            _ => None,
        }
    }

    /// Only equations that give a curve can end the tool.
    pub(super) fn refine_equation_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != EQUATION_CURVE {
            return;
        }
        let has_curve = self.workspace.refused_sketch_tool_field().is_none();
        spec.actions.can_ok = has_curve;
        spec.actions.can_apply = has_curve;
        self.show_equation_texts(spec);
        let section = spec.sections.first_mut();
        if let Some(section) = section.filter(|_| self.equation_error().is_some()) {
            section.controls.push(PanelControlSpec::Button {
                id: EQUATION_WARNING.into(),
                label: "Equation warning".into(),
                enabled: true,
            });
        }
    }

    /// The units of the equations, and the place of the curve, which the user cannot change.
    fn show_equation_texts(&self, spec: &mut PropertyPanelSpec) {
        for (field, text) in self.workspace.equation_panel_texts() {
            let sections = spec.sections.iter_mut();
            let mut controls = sections.flat_map(|section| &mut section.controls);
            let shown = controls.find(|control| control.id() == field);
            let Some(PanelControlSpec::TextInput {
                value, required, ..
            }) = shown
            else {
                continue;
            };
            *value = text;
            let is_place = !*required;
            spec.set_enabled(field, !is_place);
        }
    }

    /// Show the details of the warning. False when the equations have no warning.
    pub(super) fn show_equation_error(&mut self) -> bool {
        let Some(text) = self.equation_error() else {
            return false;
        };
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Error Details",
            text,
            answer: "Close",
        });
        true
    }
}
