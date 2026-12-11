// SPDX-License-Identifier: GPL-2.0-only
//! Dimension Settings tab fields and tolerance-band builder for Dimension Properties.
use super::types::{
    self, GuiDimensionPropertiesEdit, GuiDimensionPropertiesSnapshot, HOLE_CHOICES,
    MODEL_VALUE_CHOICES, PRECISION_CHOICES, SHAFT_CHOICES, TOLERANCE_TYPES,
};
use super::{GuiDimensionPropertiesDialog, INVALID_TEXT, NOMINAL_YELLOW};
use imgui::{StyleColor, Ui};
use oblikovati_api::types::{
    MODEL_VALUE_NOMINAL, TOLERANCE_DEFAULT, TOLERANCE_DEVIATION, TOLERANCE_LIMITS_FITS_SHOW_SIZE,
    TOLERANCE_SYMMETRIC, Tolerance, ToleranceType,
};
use oblikovati_foundation::ToleranceFormat;

impl GuiDimensionPropertiesDialog {
    pub(super) fn draw_dim_settings(&mut self, ui: &Ui, snap: &GuiDimensionPropertiesSnapshot) {
        if std::mem::take(&mut self.focus_name) {
            ui.set_keyboard_focus_here();
        }
        if ui
            .input_text("Name", &mut self.name)
            .auto_select_all(true)
            .build()
        {
            self.dim_dirty = true;
        }
        self.draw_precision_combo(ui, snap);
        self.draw_value_field(ui, snap);
        ui.separator();
        self.draw_type_combo(ui, snap);
        self.draw_bounds_fields(ui, snap);
        self.draw_fit_combos(ui, snap);
        self.draw_evaluated_size(ui);
    }

    fn draw_precision_combo(&mut self, ui: &Ui, snap: &GuiDimensionPropertiesSnapshot) {
        let eff = self.effective_precision(snap);
        let label = ToleranceFormat::precision_label(eff);
        if let Some(_combo) = ui.begin_combo("Precision", &label) {
            for (digits, text) in PRECISION_CHOICES {
                if crate::widget_abi::selectable(ui, text, eff == digits, false) && eff != digits {
                    self.precision = digits;
                    self.dim_dirty = true;
                }
            }
        }
    }

    fn draw_value_field(&self, ui: &Ui, snap: &GuiDimensionPropertiesSnapshot) {
        let digits = self.effective_precision(snap).clamp(0, 8) as usize;
        let offset = if self.tol_type == TOLERANCE_LIMITS_FITS_SHOW_SIZE
            && self.dim_dirty
            && self.committed_tolerance.type_ != TOLERANCE_LIMITS_FITS_SHOW_SIZE
        {
            // dimension-edit-20: selecting Limits/Fits-Show Size Limits previews Upper before Apply.
            self.committed_tolerance.upper
        } else {
            ToleranceFormat::tolerance_offset(&self.committed_tolerance, self.committed_selection)
        };
        let disp_offset = types::working_to_display(offset, snap.is_angle, snap.working_scale);
        let mut shown = types::format_evaluated_value(
            snap.nominal_display + disp_offset,
            digits,
            &snap.display_unit,
            snap.is_angle,
            snap.decimal_comma,
        );
        let _disabled = ui.begin_disabled(true);
        ui.input_text("Value", &mut shown).read_only(true).build();
    }

    fn draw_type_combo(&mut self, ui: &Ui, snap: &GuiDimensionPropertiesSnapshot) {
        let current = types::tolerance_type_label(self.tol_type);
        if let Some(_combo) =
            ui.begin_combo_with_flags("Type", current, imgui::ComboBoxFlags::HEIGHT_LARGEST)
        {
            for (kind, label) in TOLERANCE_TYPES {
                if crate::widget_abi::selectable(ui, label, self.tol_type == kind, false)
                    && self.tol_type != kind
                {
                    self.on_type_changed(kind, snap);
                }
            }
        }
    }

    fn on_type_changed(&mut self, new_kind: ToleranceType, snap: &GuiDimensionPropertiesSnapshot) {
        let digits = self.effective_precision(snap).clamp(0, 8) as usize;
        let unit = &snap.display_unit;
        let comma = snap.decimal_comma;
        self.tol_type = new_kind;
        self.dim_dirty = true;
        if types::is_fit_type(new_kind) {
            if self.hole == "N/A" && self.shaft == "N/A" {
                self.hole = "H7".into();
            }
            self.recompute_fit_fields(snap);
        } else if types::is_absolute_limits(new_kind) {
            let up = types::working_to_display(
                self.committed_tolerance.upper,
                snap.is_angle,
                snap.working_scale,
            );
            let lo = types::working_to_display(
                self.committed_tolerance.lower,
                snap.is_angle,
                snap.working_scale,
            );
            self.upper_text =
                types::format_with_unit(snap.nominal_display + up, digits, unit, comma);
            self.lower_text =
                types::format_with_unit(snap.nominal_display + lo, digits, unit, comma);
            self.upper_negative = false;
            self.lower_negative = false;
        } else if new_kind == TOLERANCE_DEVIATION {
            self.upper_negative = self.committed_tolerance.upper < -1e-12;
            self.lower_negative = self.committed_tolerance.lower < -1e-12;
        }
    }

    pub(super) fn recompute_fit_fields(&mut self, snap: &GuiDimensionPropertiesSnapshot) {
        let digits = self.effective_precision(snap).clamp(0, 8) as usize;
        let unit = &snap.display_unit;
        let comma = snap.decimal_comma;
        let hole = if self.hole == "N/A" { "" } else { &self.hole };
        let shaft = if self.shaft == "N/A" { "" } else { &self.shaft };
        let nom = types::display_to_working(snap.nominal_display, false, snap.working_scale);
        let Ok(band) = ToleranceFormat::resolve_fit_tolerance(nom, snap.working_scale, hole, shaft)
        else {
            return;
        };
        let up = types::working_to_display(band.upper, false, snap.working_scale);
        let lo = types::working_to_display(band.lower, false, snap.working_scale);
        if self.tol_type == TOLERANCE_LIMITS_FITS_SHOW_SIZE {
            self.upper_text =
                types::format_with_unit(snap.nominal_display + up, digits, unit, comma);
            self.lower_text =
                types::format_with_unit(snap.nominal_display + lo, digits, unit, comma);
            self.upper_negative = false;
            self.lower_negative = false;
        } else {
            self.upper_negative = up < -1e-12;
            self.lower_negative = lo < -1e-12;
            self.upper_text = types::format_with_unit(up.abs(), digits, unit, comma);
            self.lower_text = types::format_with_unit(lo.abs(), digits, unit, comma);
        }
    }

    fn draw_bounds_fields(&mut self, ui: &Ui, _snap: &GuiDimensionPropertiesSnapshot) {
        let upper_enabled = matches!(self.tol_type, TOLERANCE_SYMMETRIC | TOLERANCE_DEVIATION)
            || types::is_absolute_limits(self.tol_type);
        let lower_enabled =
            self.tol_type == TOLERANCE_DEVIATION || types::is_absolute_limits(self.tol_type);
        let show_signs = self.tol_type == TOLERANCE_DEVIATION || types::is_fit_type(self.tol_type);

        {
            let _dis = ui.begin_disabled(!upper_enabled);
            if show_signs {
                let sign = if self.upper_negative { "-" } else { "+" };
                if crate::widget_abi::button(ui, &format!("{sign}##upper-sign"), [22., 0.])
                    && self.tol_type == TOLERANCE_DEVIATION
                {
                    self.upper_negative = !self.upper_negative;
                    self.dim_dirty = true;
                }
                ui.same_line();
            }
            let invalid = upper_enabled && !self.upper_valid();
            let red = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
            if ui
                .input_text("Upper", &mut self.upper_text)
                .auto_select_all(true)
                .build()
            {
                if self.tol_type == TOLERANCE_SYMMETRIC {
                    self.lower_text = self.upper_text.clone();
                }
                self.dim_dirty = true;
            }
            drop(red);
        }
        {
            let _dis = ui.begin_disabled(!lower_enabled);
            if show_signs {
                let sign = if self.lower_negative { "-" } else { "+" };
                if crate::widget_abi::button(ui, &format!("{sign}##lower-sign"), [22., 0.])
                    && self.tol_type == TOLERANCE_DEVIATION
                {
                    self.lower_negative = !self.lower_negative;
                    self.dim_dirty = true;
                }
                ui.same_line();
            }
            let invalid = lower_enabled && !self.lower_valid();
            let red = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
            if ui
                .input_text("Lower", &mut self.lower_text)
                .auto_select_all(true)
                .build()
            {
                self.dim_dirty = true;
            }
            drop(red);
        }
    }

    fn draw_fit_combos(&mut self, ui: &Ui, snap: &GuiDimensionPropertiesSnapshot) {
        let enabled = types::is_fit_type(self.tol_type) && !snap.is_angle;
        let _dis = ui.begin_disabled(!enabled);
        if let Some(_combo) =
            ui.begin_combo_with_flags("Hole", &self.hole, imgui::ComboBoxFlags::HEIGHT_LARGEST)
        {
            for choice in HOLE_CHOICES {
                if crate::widget_abi::selectable(ui, choice, self.hole == choice, false) {
                    self.hole = choice.into();
                    if choice != "N/A" {
                        self.shaft = "N/A".into();
                    }
                    self.recompute_fit_fields(snap);
                    self.dim_dirty = true;
                }
            }
        }
        if let Some(_combo) =
            ui.begin_combo_with_flags("Shaft", &self.shaft, imgui::ComboBoxFlags::HEIGHT_LARGEST)
        {
            for choice in SHAFT_CHOICES {
                if crate::widget_abi::selectable(ui, choice, self.shaft == choice, false) {
                    self.shaft = choice.into();
                    if choice != "N/A" {
                        self.hole = "N/A".into();
                    }
                    self.recompute_fit_fields(snap);
                    self.dim_dirty = true;
                }
            }
        }
    }

    fn draw_evaluated_size(&mut self, ui: &Ui) {
        let _eval = ui.push_id("evaluated-size");
        ui.text("Evaluated Size");
        for (value, label) in MODEL_VALUE_CHOICES {
            ui.same_line_with_spacing(0., 8.);
            let selected = self.selection == value;
            if value == MODEL_VALUE_NOMINAL {
                let col = ui.push_style_color(StyleColor::Text, NOMINAL_YELLOW);
                if ui.radio_button_bool("O##nominal-circle", selected) {
                    self.selection = value;
                    self.dim_dirty = true;
                }
                drop(col);
                if ui.is_item_hovered() {
                    ui.tooltip_text("Nominal");
                }
            } else if ui.radio_button_bool(label, selected) {
                self.selection = value;
                self.dim_dirty = true;
            }
        }
    }

    pub(super) fn build_dim_edit(
        &self,
        snap: &GuiDimensionPropertiesSnapshot,
    ) -> Option<GuiDimensionPropertiesEdit> {
        let tolerance = self.build_tolerance(snap)?;
        Some(GuiDimensionPropertiesEdit {
            document: snap.document,
            parameter: snap.parameter,
            name: self.name.trim().to_owned(),
            precision: self.precision,
            tolerance,
            model_value_type: self.selection,
        })
    }

    fn build_tolerance(&self, snap: &GuiDimensionPropertiesSnapshot) -> Option<Tolerance> {
        if self.tol_type == TOLERANCE_DEFAULT {
            return Some(Tolerance::default());
        }
        if types::is_fit_type(self.tol_type) {
            let hole = if self.hole == "N/A" { "" } else { &self.hole };
            let shaft = if self.shaft == "N/A" { "" } else { &self.shaft };
            let nom = types::display_to_working(snap.nominal_display, false, snap.working_scale);
            let mut band =
                ToleranceFormat::resolve_fit_tolerance(nom, snap.working_scale, hole, shaft)
                    .ok()?;
            band.type_ = self.tol_type;
            return Some(band);
        }
        if self.tol_type == TOLERANCE_SYMMETRIC {
            let mag = types::parse_numeric_field(&self.upper_text)?.abs();
            let w = types::display_to_working(mag, snap.is_angle, snap.working_scale);
            return Some(Tolerance {
                type_: TOLERANCE_SYMMETRIC,
                upper: w,
                lower: -w,
                ..Default::default()
            });
        }
        if self.tol_type == TOLERANCE_DEVIATION {
            let up_mag = types::parse_numeric_field(&self.upper_text)?.abs();
            let lo_mag = types::parse_numeric_field(&self.lower_text)?.abs();
            let up = if self.upper_negative { -up_mag } else { up_mag };
            let lo = if self.lower_negative { -lo_mag } else { lo_mag };
            return Some(Tolerance {
                type_: TOLERANCE_DEVIATION,
                upper: types::display_to_working(up, snap.is_angle, snap.working_scale),
                lower: types::display_to_working(lo, snap.is_angle, snap.working_scale),
                ..Default::default()
            });
        }
        if types::is_absolute_limits(self.tol_type) {
            let up_abs = types::parse_numeric_field(&self.upper_text)?;
            let lo_abs = types::parse_numeric_field(&self.lower_text)?;
            return Some(Tolerance {
                type_: self.tol_type,
                upper: types::display_to_working(
                    up_abs - snap.nominal_display,
                    snap.is_angle,
                    snap.working_scale,
                ),
                lower: types::display_to_working(
                    lo_abs - snap.nominal_display,
                    snap.is_angle,
                    snap.working_scale,
                ),
                ..Default::default()
            });
        }
        Some(Tolerance {
            type_: self.tol_type,
            ..Default::default()
        })
    }
}
