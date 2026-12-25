// SPDX-License-Identifier: GPL-2.0-only
//! The reasons that stop a panel, or that the user must know.

use crate::accessible_controls::AccessibleControls as _;
use imgui::{StyleColor, Ui};
use oblikovati_foundation::{Diagnostic, Severity};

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

pub(super) fn draw_diagnostics(ui: &Ui, diagnostics: &[Diagnostic]) {
    if diagnostics.is_empty() {
        return;
    }
    ui.separator();
    for diag in diagnostics {
        let color = match diag.severity {
            Severity::Error => [0.95, 0.36, 0.36, 1.0],
            Severity::Warning => [0.96, 0.72, 0.22, 1.0],
            Severity::Info => ui.style_color(StyleColor::TextDisabled),
        };
        let _col = crate::widget_abi::push_style_color(ui, StyleColor::Text, color);
        ui.plain_text_wrapped(&diag.message);
    }
}

/// The text of a field is red while the token lives, because the command cannot use its value.
pub(super) fn error_text(ui: &Ui) -> crate::widget_abi::StyleColorGuard<'_> {
    let red = crate::theme::error_accent(ui);
    crate::widget_abi::push_style_color(ui, StyleColor::Text, red)
}
