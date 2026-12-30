// SPDX-License-Identifier: GPL-2.0-only
//! Equation Curve in the window (#4430): the form for the next curve, and the warning about
//! equations that give no curve.

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, SketchPickCheck};
use oblikovati_gui::GuiSheetNotice;
use oblikovati_workspace::DocumentFiles;

pub(super) const EQUATION_CURVE: &str = "Sketch.EquationCurve";
/// The choice between a parametric and an explicit equation.
pub(super) const EQUATION_FORM: &str = "form";
/// The choice between Cartesian and polar coordinates.
pub(super) const EQUATION_SYSTEM: &str = "system";
/// The button that shows why the equations give no curve.
pub(super) const EQUATION_WARNING: &str = "equation_warning";

impl<F: DocumentFiles> DesktopRuntime<F> {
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
        let section = spec.sections.first_mut();
        if let Some(section) = section.filter(|_| self.equation_error().is_some()) {
            section.controls.push(PanelControlSpec::Button {
                id: EQUATION_WARNING.into(),
                label: "Equation warning".into(),
                enabled: true,
            });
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
