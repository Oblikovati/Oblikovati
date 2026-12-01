// SPDX-License-Identifier: GPL-2.0-only
//! Document Settings Sketch tab: per-document snap spacing and grid display intervals.
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_api::types::SketchSettings;
use oblikovati_api::wire::DocumentUnitsInfo;

const WARNING_POPUP: &str = "Sketch Settings Warning";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FocusField {
    X,
    Y,
}

#[derive(Clone, Debug)]
pub(crate) struct SketchGridDraft {
    baseline: SketchSettings,
    pub(crate) value: SketchSettings,
    x_text: String,
    y_text: String,
    x_valid: bool,
    y_valid: bool,
    pending: bool,
    pub(crate) error: Option<String>,
    warning_modal: Option<String>,
    warning_opened: bool,
    focus_after_warning: Option<FocusField>,
    focus_request: Option<FocusField>,
}

impl SketchGridDraft {
    pub(crate) fn new(settings: &SketchSettings, units: &DocumentUnitsInfo) -> Self {
        Self {
            baseline: settings.clone(),
            value: settings.clone(),
            x_text: format_spacing(settings.x_snap_spacing, units),
            y_text: format_spacing(settings.y_snap_spacing, units),
            x_valid: settings.x_snap_spacing.is_finite() && settings.x_snap_spacing > 0.0,
            y_valid: settings.y_snap_spacing.is_finite() && settings.y_snap_spacing > 0.0,
            pending: false,
            error: None,
            warning_modal: None,
            warning_opened: false,
            focus_after_warning: None,
            focus_request: None,
        }
    }

    pub(crate) fn dirty(&self) -> bool {
        self.value != self.baseline || !self.x_valid || !self.y_valid
    }

    pub(crate) fn pending(&self) -> bool {
        self.pending
    }

    pub(crate) fn has_warning(&self) -> bool {
        self.warning_modal.is_some()
    }

    pub(crate) fn stale(&self, current: &SketchSettings) -> bool {
        self.dirty() && *current != self.baseline
    }

    pub(crate) fn ready(&self, current: &SketchSettings) -> bool {
        self.value != self.baseline
            && self.x_valid
            && self.y_valid
            && !self.pending
            && self.warning_modal.is_none()
            && *current == self.baseline
            && self.value.x_snap_spacing.is_finite()
            && self.value.x_snap_spacing > 0.0
            && self.value.y_snap_spacing.is_finite()
            && self.value.y_snap_spacing > 0.0
            && self.value.snaps_per_minor_grid > 0
            && self.value.minor_lines_per_major_grid_line > 0
    }

    pub(crate) fn sync(&mut self, current: &SketchSettings, units: &DocumentUnitsInfo) {
        if !self.dirty() && !self.pending && self.baseline != *current {
            self.baseline = current.clone();
            self.value = current.clone();
            self.x_text = format_spacing(current.x_snap_spacing, units);
            self.y_text = format_spacing(current.y_snap_spacing, units);
            self.x_valid = current.x_snap_spacing.is_finite() && current.x_snap_spacing > 0.0;
            self.y_valid = current.y_snap_spacing.is_finite() && current.y_snap_spacing > 0.0;
        }
    }

    pub(crate) fn submit(
        &mut self,
        document: u64,
        current: &SketchSettings,
        units: &DocumentUnitsInfo,
    ) -> Option<GuiShellAction> {
        if !self.ready(current) {
            return None;
        }
        self.pending = true;
        self.error = None;
        self.x_text = format_spacing(self.value.x_snap_spacing, units);
        self.y_text = format_spacing(self.value.y_snap_spacing, units);
        Some(GuiShellAction::SetDocumentSketchSettings {
            request_id: 0,
            document,
            expected: self.baseline.clone(),
            settings: self.value.clone(),
        })
    }

    pub(crate) fn acknowledge(&mut self, result: Result<(), String>) {
        if !self.pending {
            return;
        }
        self.pending = false;
        match result {
            Ok(()) => self.baseline = self.value.clone(),
            Err(error) => self.error = Some(error),
        }
    }

    pub(crate) fn draw_tab(&mut self, ui: &Ui, state: &GuiCommandState, units: &DocumentUnitsInfo) {
        let disabled = ui.begin_disabled(state.transaction_open || self.pending);
        draw_snap_spacing(ui, self, units);
        ui.spacing();
        draw_grid_display(ui, &mut self.value);
        drop(disabled);
        draw_warning_modal(ui, self);
    }
}

fn draw_snap_spacing(ui: &Ui, draft: &mut SketchGridDraft, units: &DocumentUnitsInfo) {
    {
        let _semi = crate::ui_scale::ui_semibold_font(ui);
        ui.text("Snap Spacing");
    }
    draw_spacing_field(ui, draft, units, FocusField::X, "X", "##sketch-snap-x");
    draw_spacing_field(ui, draft, units, FocusField::Y, "Y", "##sketch-snap-y");
}

fn draw_spacing_field(
    ui: &Ui,
    draft: &mut SketchGridDraft,
    units: &DocumentUnitsInfo,
    field: FocusField,
    label: &str,
    id: &str,
) {
    crate::theme::property_label(ui, label);
    let _numeric = crate::ui_scale::numeric_font(ui);
    if draft.focus_request == Some(field) {
        ui.set_keyboard_focus_here();
        draft.focus_request = None;
    }
    let text = match field {
        FocusField::X => &mut draft.x_text,
        FocusField::Y => &mut draft.y_text,
    };
    let edited = ui.input_text(id, text).auto_select_all(true).build();
    let deactivated = ui.is_item_deactivated_after_edit();
    if edited {
        apply_live_spacing(draft, units, field);
    }
    if deactivated {
        commit_spacing_on_leave(draft, units, field);
    }
}

fn apply_live_spacing(draft: &mut SketchGridDraft, units: &DocumentUnitsInfo, field: FocusField) {
    let text = match field {
        FocusField::X => draft.x_text.as_str(),
        FocusField::Y => draft.y_text.as_str(),
    };
    match parse_spacing_cm(text, units) {
        Ok(cm) if cm > 0.0 => match field {
            FocusField::X => {
                draft.value.x_snap_spacing = cm;
                draft.x_valid = true;
            }
            FocusField::Y => {
                draft.value.y_snap_spacing = cm;
                draft.y_valid = true;
            }
        },
        _ => match field {
            FocusField::X => draft.x_valid = false,
            FocusField::Y => draft.y_valid = false,
        },
    }
}

fn commit_spacing_on_leave(
    draft: &mut SketchGridDraft,
    units: &DocumentUnitsInfo,
    field: FocusField,
) {
    let text = match field {
        FocusField::X => draft.x_text.as_str(),
        FocusField::Y => draft.y_text.as_str(),
    };
    match parse_spacing_cm(text, units) {
        Ok(cm) if cm > 0.0 => match field {
            FocusField::X => {
                draft.value.x_snap_spacing = cm;
                draft.x_text = format_spacing(cm, units);
                draft.x_valid = true;
            }
            FocusField::Y => {
                draft.value.y_snap_spacing = cm;
                draft.y_text = format_spacing(cm, units);
                draft.y_valid = true;
            }
        },
        Ok(cm) => {
            let formatted = format_spacing(cm, units);
            let (axis, next) = match field {
                FocusField::X => {
                    draft.x_text = formatted;
                    draft.x_valid = false;
                    ("X", FocusField::Y)
                }
                FocusField::Y => {
                    draft.y_text = formatted;
                    draft.y_valid = false;
                    ("Y", FocusField::X)
                }
            };
            draft.warning_modal = Some(format!("Invalid expression for {axis} snap spacing"));
            draft.warning_opened = false;
            draft.focus_after_warning = Some(next);
        }
        Err(_) => {
            let (axis, next) = match field {
                FocusField::X => {
                    draft.x_valid = false;
                    ("X", FocusField::Y)
                }
                FocusField::Y => {
                    draft.y_valid = false;
                    ("Y", FocusField::X)
                }
            };
            draft.warning_modal = Some(format!("Invalid expression for {axis} snap spacing"));
            draft.warning_opened = false;
            draft.focus_after_warning = Some(next);
        }
    }
}

fn draw_grid_display(ui: &Ui, settings: &mut SketchSettings) {
    {
        let _semi = crate::ui_scale::ui_semibold_font(ui);
        ui.text("Grid Display");
    }
    let mut snaps = i32::try_from(settings.snaps_per_minor_grid).unwrap_or(1);
    crate::theme::property_label(ui, "Snaps per minor");
    {
        let _numeric = crate::ui_scale::numeric_font(ui);
        if ui.input_int("##snaps-per-minor", &mut snaps).build() && snaps > 0 {
            settings.snaps_per_minor_grid = i64::from(snaps);
        }
    }
    let mut minor = i32::try_from(settings.minor_lines_per_major_grid_line).unwrap_or(10);
    crate::theme::property_label(ui, "Minor lines per major");
    {
        let _numeric = crate::ui_scale::numeric_font(ui);
        if ui.input_int("##minor-per-major", &mut minor).build() && minor > 0 {
            settings.minor_lines_per_major_grid_line = i64::from(minor);
        }
    }
}

fn draw_warning_modal(ui: &Ui, draft: &mut SketchGridDraft) {
    let Some(message) = draft.warning_modal.clone() else {
        return;
    };
    if !draft.warning_opened {
        ui.open_popup(WARNING_POPUP);
        draft.warning_opened = true;
    }
    ui.modal_popup(WARNING_POPUP, || {
        ui.text(&message);
        ui.spacing();
        let dismissed = crate::theme::primary_button(ui, "OK", [72., 28.])
            || ui.is_key_pressed_no_repeat(Key::Enter)
            || ui.is_key_pressed_no_repeat(Key::Escape);
        if dismissed {
            draft.warning_modal = None;
            draft.warning_opened = false;
            draft.focus_request = draft.focus_after_warning.take();
            ui.close_current_popup();
        }
    });
}

pub(crate) fn cm_per_length_unit(unit: &str) -> f64 {
    match unit.trim() {
        "µm" | "um" => 0.0001,
        "mm" => 0.1,
        "cm" => 1.0,
        "m" => 100.0,
        "in" => 2.54,
        "ft" => 30.48,
        _ => 0.1,
    }
}

pub(crate) fn format_spacing(cm: f64, units: &DocumentUnitsInfo) -> String {
    let scale = cm_per_length_unit(&units.length_unit);
    let display = if scale > 0.0 { cm / scale } else { cm };
    let precision = units.length_display_precision.clamp(0, 6) as usize;
    format!("{display:.precision$} {}", units.length_unit)
}

pub(crate) fn parse_spacing_cm(text: &str, units: &DocumentUnitsInfo) -> Result<f64, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("empty spacing".into());
    }
    let mut parts = trimmed.split_whitespace();
    let first = parts.next().ok_or_else(|| "empty spacing".to_owned())?;
    let rest = parts.next();
    if parts.next().is_some() {
        return Err(format!("unexpected trailing tokens in {text:?}"));
    }
    let (number_str, unit_str) = match rest {
        Some(unit) => (first, unit),
        None => split_numeric_suffix(first, &units.length_unit),
    };
    let value: f64 = number_str
        .parse()
        .map_err(|_| format!("invalid number {number_str:?}"))?;
    if !value.is_finite() {
        return Err("non-finite spacing".into());
    }
    let scale = match unit_str.trim() {
        "µm" | "um" => 0.0001,
        "mm" => 0.1,
        "cm" => 1.0,
        "m" => 100.0,
        "in" => 2.54,
        "ft" => 30.48,
        other => return Err(format!("unknown unit {other:?}")),
    };
    Ok(value * scale)
}

fn split_numeric_suffix<'a>(token: &'a str, default_unit: &'a str) -> (&'a str, &'a str) {
    let split_at = token
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '+' | '-')))
        .unwrap_or(token.len());
    if split_at == token.len() {
        (token, default_unit)
    } else {
        (&token[..split_at], &token[split_at..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm_units() -> DocumentUnitsInfo {
        DocumentUnitsInfo {
            length_unit: "mm".into(),
            length_display_precision: 3,
            ..Default::default()
        }
    }

    #[test]
    fn formats_and_parses_mm_spacing() {
        let units = mm_units();
        assert_eq!(format_spacing(0.1, &units), "1.000 mm");
        assert_eq!(format_spacing(0.5, &units), "5.000 mm");
        assert_eq!(format_spacing(0.0, &units), "0.000 mm");
        assert!((parse_spacing_cm("5", &units).unwrap() - 0.5).abs() < 1e-12);
        assert!((parse_spacing_cm("3.000 mm", &units).unwrap() - 0.3).abs() < 1e-12);
        assert_eq!(parse_spacing_cm("0", &units).unwrap(), 0.0);
        assert!(parse_spacing_cm("abc", &units).is_err());
    }

    #[test]
    fn zero_x_spacing_opens_warning_and_recovers_positive_values() {
        let units = mm_units();
        let initial = SketchSettings {
            x_snap_spacing: 0.5,
            y_snap_spacing: 0.3,
            snaps_per_minor_grid: 2,
            minor_lines_per_major_grid_line: 10,
            ..oblikovati_model::sketch_settings::default_sketch_settings()
        };
        let mut draft = SketchGridDraft::new(&initial, &units);
        draft.x_text = "0".into();
        apply_live_spacing(&mut draft, &units, FocusField::X);
        commit_spacing_on_leave(&mut draft, &units, FocusField::X);
        assert_eq!(
            draft.warning_modal.as_deref(),
            Some("Invalid expression for X snap spacing")
        );
        assert_eq!(draft.x_text, "0.000 mm");
        assert_eq!(draft.focus_after_warning, Some(FocusField::Y));
        assert!(!draft.ready(&initial));

        draft.warning_modal = None;
        draft.y_text = "1".into();
        apply_live_spacing(&mut draft, &units, FocusField::Y);
        draft.x_text = "1".into();
        apply_live_spacing(&mut draft, &units, FocusField::X);
        assert!(draft.ready(&initial));
        let action = draft.submit(7, &initial, &units).unwrap();
        let GuiShellAction::SetDocumentSketchSettings { settings, .. } = action else {
            panic!("expected SetDocumentSketchSettings");
        };
        assert!((settings.x_snap_spacing - 0.1).abs() < 1e-12);
        assert!((settings.y_snap_spacing - 0.1).abs() < 1e-12);
        assert_eq!(settings.snaps_per_minor_grid, 2);
        assert_eq!(settings.minor_lines_per_major_grid_line, 10);
    }
}
