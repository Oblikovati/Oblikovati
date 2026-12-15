// SPDX-License-Identifier: GPL-2.0-only
//! Document Settings tab for the Dimension Properties dialog.
use super::types::{
    DISPLAY_MODES, GuiDocumentDimensionSettings, PRECISION_CHOICES, display_mode_label,
};
use imgui::{Key, Ui};
use oblikovati_foundation::{StandardToleranceRow, ToleranceFormat};

#[derive(Clone, Debug, Default)]
pub(super) struct DocSettingsDraft {
    pub settings: GuiDocumentDimensionSettings,
    pub linear_rows: Vec<StandardToleranceRow>,
    pub angular_rows: Vec<StandardToleranceRow>,
    pub selected_linear: Option<usize>,
    pub selected_angular: Option<usize>,
    pub dirty: bool,
}

impl DocSettingsDraft {
    pub(super) fn load(&mut self, settings: &GuiDocumentDimensionSettings) {
        self.settings = settings.clone();
        self.linear_rows =
            ToleranceFormat::parse_standard_tolerance_rows(&settings.linear_standard_tolerance);
        self.angular_rows =
            ToleranceFormat::parse_standard_tolerance_rows(&settings.angular_standard_tolerance);
        self.selected_linear = None;
        self.selected_angular = None;
        self.dirty = false;
    }

    pub(super) fn to_settings(&self) -> GuiDocumentDimensionSettings {
        let mut out = self.settings.clone();
        out.linear_standard_tolerance =
            ToleranceFormat::format_standard_tolerance_rows(&self.linear_rows);
        out.angular_standard_tolerance =
            ToleranceFormat::format_standard_tolerance_rows(&self.angular_rows);
        out
    }

    pub(super) fn draw(&mut self, ui: &Ui) {
        self.draw_display_mode(ui);
        self.draw_precisions(ui);
        ui.separator();
        if ui.checkbox(
            "Use Standard Tolerancing Values",
            &mut self.settings.use_standard_tolerances,
        ) {
            self.dirty = true;
        }
        if ui.checkbox(
            "Export Standard Tolerance Values",
            &mut self.settings.export_standard_tolerances,
        ) {
            self.dirty = true;
        }
        ui.separator();
        ui.text("Linear");
        draw_tolerance_table(
            ui,
            "##linear-std-tol",
            "mm",
            3,
            &mut self.linear_rows,
            &mut self.selected_linear,
            &mut self.dirty,
        );
        ui.separator();
        ui.text("Angular");
        draw_tolerance_table(
            ui,
            "##angular-std-tol",
            "deg",
            2,
            &mut self.angular_rows,
            &mut self.selected_angular,
            &mut self.dirty,
        );
    }

    fn draw_display_mode(&mut self, ui: &Ui) {
        let current = display_mode_label(self.settings.dimension_display_type);
        ui.set_next_item_width(200.);
        if let Some(_combo) = ui.begin_combo("Modeling Dimension Display", current) {
            for (mode, label) in DISPLAY_MODES {
                if crate::widget_abi::selectable(
                    ui,
                    label,
                    self.settings.dimension_display_type == mode,
                    false,
                ) && self.settings.dimension_display_type != mode
                {
                    self.settings.dimension_display_type = mode;
                    self.dirty = true;
                }
            }
        }
    }

    fn draw_precisions(&mut self, ui: &Ui) {
        let lin_label = ToleranceFormat::precision_label(self.settings.linear_dimension_precision);
        if let Some(_combo) = ui.begin_combo("Linear Precision", &lin_label) {
            for (digits, label) in PRECISION_CHOICES {
                if crate::widget_abi::selectable(
                    ui,
                    label,
                    self.settings.linear_dimension_precision == digits,
                    false,
                ) && self.settings.linear_dimension_precision != digits
                {
                    self.settings.linear_dimension_precision = digits;
                    self.dirty = true;
                }
            }
        }
        let ang_label = ToleranceFormat::precision_label(self.settings.angular_dimension_precision);
        if let Some(_combo) = ui.begin_combo("Angular Precision", &ang_label) {
            for (digits, label) in PRECISION_CHOICES {
                if crate::widget_abi::selectable(
                    ui,
                    label,
                    self.settings.angular_dimension_precision == digits,
                    false,
                ) && self.settings.angular_dimension_precision != digits
                {
                    self.settings.angular_dimension_precision = digits;
                    self.dirty = true;
                }
            }
        }
    }
}

fn draw_tolerance_table(
    ui: &Ui,
    id: &str,
    default_unit: &str,
    default_precision: i64,
    rows: &mut Vec<StandardToleranceRow>,
    selected: &mut Option<usize>,
    dirty: &mut bool,
) {
    let _scope = ui.push_id(id);
    if rows.is_empty() {
        ui.text("(empty)");
    }
    let mut delete_index = None;
    for (idx, row) in rows.iter_mut().enumerate() {
        let _row_id = ui.push_id_usize(idx);
        let is_selected = *selected == Some(idx);
        if crate::widget_abi::button(ui, &format!(">{idx}"), [32., 0.]) {
            *selected = Some(idx);
        }
        if is_selected && ui.is_key_pressed_no_repeat(Key::Delete) {
            delete_index = Some(idx);
        }
        ui.same_line();
        ui.set_next_item_width(80.);
        let current_prec = ToleranceFormat::precision_label(row.precision);
        if let Some(_combo) = ui.begin_combo("##prec", &current_prec) {
            for (digits, label) in PRECISION_CHOICES {
                if crate::widget_abi::selectable(ui, label, row.precision == digits, false)
                    && row.precision != digits
                {
                    row.precision = digits;
                    *dirty = true;
                }
            }
        }
        ui.same_line();
        ui.set_next_item_width(100.);
        let mut mag = row.tolerance.clone();
        if ui.input_text("##tol", &mut mag).build() {
            row.tolerance = normalize_tolerance_entry(&mag, default_unit);
            *dirty = true;
        }
    }
    if let Some(idx) = delete_index {
        rows.remove(idx);
        *selected = None;
        // Note: deletion alone does not enable Apply (dimension-edit-34 vs dimension-edit-38).
    }
    let add_label = if default_unit == "deg" {
        "Click to add Angular"
    } else {
        "Click to add Linear"
    };
    if crate::widget_abi::button(ui, add_label, [0., 0.]) {
        rows.push(StandardToleranceRow {
            precision: default_precision,
            tolerance: format!("0 {default_unit}"),
        });
        *dirty = true;
    }
}

fn normalize_tolerance_entry(raw: &str, default_unit: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(' ') {
        return trimmed.to_owned();
    }
    if trimmed.parse::<f64>().is_ok() {
        return format!("{trimmed} {default_unit}");
    }
    trimmed.to_owned()
}
