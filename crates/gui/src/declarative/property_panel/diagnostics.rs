// SPDX-License-Identifier: GPL-2.0-only
//! The reasons that stop a panel, or that the user must know.

use crate::accessible_controls::AccessibleControls as _;
use imgui::{StyleColor, Ui};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};

/// The problems of the fields that the user can change now. A disabled field waits for another
/// step of the tool, thus an empty one is not a fault (rotate-12).
pub(super) fn of_enabled_fields(spec: &PropertyPanelSpec) -> Vec<Diagnostic> {
    if spec.disabled_fields.is_empty() {
        return spec.validate();
    }
    let mut enabled = spec.clone();
    for section in &mut enabled.sections {
        let is_enabled = |control: &PanelControlSpec| !spec.disabled_fields.contains(control.id());
        section.controls.retain(is_enabled);
    }
    enabled.validate()
}

/// The faults and the hints. A panel starts with a hint for each missing selection; in the fixed place
/// below the fields these hid the last fields of the panel, thus they scroll with the fields.
pub(super) fn faults_and_hints(all: &[Diagnostic]) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
    let is_fault = |diag: &Diagnostic| diagnostic_color(diag).is_some();
    all.iter().cloned().partition(is_fault)
}

/// The height of the reasons below the fields. They have a place of their own: at the end of the
/// fields, the reason of a refused feature was out of the view (#4432).
pub(super) fn diagnostics_height(ui: &Ui, diagnostics: &[Diagnostic]) -> f32 {
    let width = ui.content_region_avail()[0].max(1.0);
    let spacing = ui.clone_style().item_spacing[1];
    let height =
        |one: &Diagnostic| ui.calc_text_size_with_opts(&one.message, false, width)[1] + spacing;
    let lines: f32 = diagnostics.iter().map(height).sum();
    // One more space is for the line above the reasons.
    if diagnostics.is_empty() {
        0.0
    } else {
        lines + spacing
    }
}

/// Height reserved below the scrolling fields for faults and lifecycle buttons.
pub(super) fn footer_height(ui: &Ui, faults: &[Diagnostic]) -> f32 {
    ui.frame_height() + 2.0 * ui.clone_style().item_spacing[1] + diagnostics_height(ui, faults)
}

pub(super) fn draw_diagnostics(ui: &Ui, diagnostics: &[Diagnostic]) {
    if diagnostics.is_empty() {
        return;
    }
    ui.separator();
    for diag in diagnostics {
        let hint = || ui.style_color(StyleColor::TextDisabled);
        let color = diagnostic_color(diag).unwrap_or_else(hint);
        let _col = crate::widget_abi::push_style_color(ui, StyleColor::Text, color);
        if diag
            .message
            .contains("minimum member size must be positive")
        {
            ui.plain_text_wrapped(format!("{} (0 mm)", diag.message));
        } else {
            ui.plain_text_wrapped(&diag.message);
        }
    }
}

/// The color of a message; `None` for a hint. A selection that the user did not make yet is a hint
/// and not a fault: each tool starts without a selection.
pub(in crate::declarative) fn diagnostic_color(diag: &Diagnostic) -> Option<[f32; 4]> {
    match diag.severity {
        _ if diag.code == PropertyPanelSpec::MISSING_SELECTION => None,
        Severity::Error => Some([0.95, 0.36, 0.36, 1.0]),
        Severity::Warning => Some([0.96, 0.72, 0.22, 1.0]),
        Severity::Info => None,
    }
}

/// The text of a field is red while the token lives, because the command cannot use its value.
pub(super) fn error_text(ui: &Ui) -> crate::widget_abi::StyleColorGuard<'_> {
    let red = crate::theme::error_accent(ui);
    crate::widget_abi::push_style_color(ui, StyleColor::Text, red)
}
