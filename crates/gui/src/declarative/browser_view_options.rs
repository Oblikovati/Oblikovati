// SPDX-License-Identifier: GPL-2.0-only
//! The options of a part design view in its context menu: camera, annotation scale, publication
//! (#4429). Each row asks the host for the change; the mark follows the stored view.

use super::browser_representations_dialogs::{DIALOG_BUTTON, RepresentationUiState, choice_action};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use crate::declarative::view_models::part_views::GuiPartDesignView;
use crate::{GuiAnnotationScale, GuiBrowserChoice, GuiPartViewOption, GuiShellAction};
use imgui::{InputTextFlags, Key, StyleColor, Ui};
use oblikovati_api::types::{PART_ANNOTATION_SCALE_AUTO, PartAnnotationScale};

const INVALID_TEXT_COLOR: [f32; 4] = [0.92, 0.24, 0.24, 1.0];
const FIXED_ANNOTATION_SCALES: [(&str, u32, u32); 3] =
    [("1:1", 1, 1), ("1:2", 1, 2), ("2:1", 2, 1)];

/// A decimal scale becomes a ratio of whole numbers with this many parts.
const DECIMAL_PARTS: u32 = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AnnotationScaleDialog {
    pub view_id: u64,
    pub input: String,
    pub focus_next: bool,
    pub is_new: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScaleInputStatus {
    Auto,
    ValidCustom,
    Invalid,
}

impl RepresentationUiState {
    pub(crate) fn open_annotation_scale_dialog(&mut self, view: &GuiPartDesignView) {
        let mut input = String::with_capacity(64);
        input.push_str(&format_annotation_scale(&view.annotation_scale));
        self.annotation_scale_dialog = Some(AnnotationScaleDialog {
            view_id: view.id,
            input,
            focus_next: true,
            is_new: true,
        });
    }

    pub(super) fn draw_annotation_scale_dialog(
        &mut self,
        ui: &Ui,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(dialog) = self.annotation_scale_dialog.as_mut() else {
            return;
        };
        let Some(accepted) = draw_scale_window(ui, dialog) else {
            return;
        };
        let (id, scale) = (dialog.view_id, custom_scale(&dialog.input));
        self.annotation_scale_dialog = None;
        if let Some(scale) = scale.filter(|_| accepted) {
            let option = GuiPartViewOption::AnnotationScale(scale);
            actions.push(option_action(self.document.unwrap_or(0), id, option));
        }
    }
}

/// `Some(true)` after OK, `Some(false)` after Cancel.
fn draw_scale_window(ui: &Ui, dialog: &mut AnnotationScaleDialog) -> Option<bool> {
    let is_new = std::mem::take(&mut dialog.is_new);
    let frame = ModalFrame {
        title: "Edit Annotation Scale",
        size: [320., 140.],
        is_new,
    };
    frame.draw(ui, || draw_annotation_scale_body(ui, dialog))
}

fn option_action(document: u64, id: u64, option: GuiPartViewOption) -> GuiShellAction {
    choice_action(document, GuiBrowserChoice::SetPartViewOption { id, option })
}

fn draw_annotation_scale_body(ui: &Ui, dialog: &mut AnnotationScaleDialog) -> Option<bool> {
    let status = classify_scale_input(&dialog.input);
    let can_confirm = status == ScaleInputStatus::ValidCustom;
    let entered = draw_annotation_scale_input(ui, dialog, status == ScaleInputStatus::Invalid);
    ui.separator();
    let pressed = {
        let _disabled = ui.begin_disabled(!can_confirm);
        crate::widget_abi::button(ui, "OK", DIALOG_BUTTON)
    };
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, "OK", can_confirm);
    if (pressed || entered) && can_confirm {
        return Some(true);
    }
    ui.same_line();
    let cancel = crate::widget_abi::button(ui, "Cancel", DIALOG_BUTTON)
        || ui.is_key_pressed_no_repeat(Key::Escape);
    cancel.then_some(false)
}

fn draw_annotation_scale_input(ui: &Ui, dialog: &mut AnnotationScaleDialog, invalid: bool) -> bool {
    ui.plain_text("Annotation Scale:");
    if std::mem::take(&mut dialog.focus_next) {
        ui.set_keyboard_focus_here();
    }
    let _red = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT_COLOR));
    let flags = InputTextFlags::AUTO_SELECT_ALL | InputTextFlags::ENTER_RETURNS_TRUE;
    let entered = ui
        .input_text("##annotation-scale-input", &mut dialog.input)
        .flags(flags)
        .build();
    drop(_red);
    record_scale_accessibility(ui, &dialog.input, invalid);
    entered
}

fn record_scale_accessibility(ui: &Ui, input: &str, invalid: bool) {
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    crate::accessibility::record_input(ui, "Annotation Scale", input, true);
    let state = if invalid { "Invalid" } else { "Valid" };
    let bounds = [min[0], min[1], max[0], max[1]];
    crate::declarative::accessible_values::record_annotation(
        "Annotation Scale Validation",
        state,
        bounds,
        None,
    );
}

pub(crate) fn draw_camera_view_submenu(
    ui: &Ui,
    doc: u64,
    view: &GuiPartDesignView,
    free: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_sub) = ui.sub_menu_enabled("Camera View", free) else {
        return;
    };
    camera_rows(ui, doc, view, free, actions);
    let row = ui.menu_row_config("Autosave Camera");
    if row.selected(view.autosave_camera).enabled(free).build() {
        let option = GuiPartViewOption::AutosaveCamera(!view.autosave_camera);
        actions.push(option_action(doc, view.id, option));
    }
}

/// The rows that store the camera of the view or show it again.
fn camera_rows(
    ui: &Ui,
    doc: u64,
    view: &GuiPartDesignView,
    free: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut push = |c| actions.push(choice_action(doc, c));
    let save = free && view.active && !view.locked;
    if crate::accessibility::menu_item_enabled(ui, "Save Current Camera", save) {
        push(GuiBrowserChoice::SavePartViewCamera(view.id));
    }
    if crate::accessibility::menu_item_enabled(ui, "Restore Saved Camera", free) {
        push(GuiBrowserChoice::ActivatePartView(view.id));
    }
}

/// The row that offers the view to an assembly that places the part.
pub(super) fn draw_publish_row(
    ui: &Ui,
    doc: u64,
    view: &GuiPartDesignView,
    free: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let row = ui.menu_row_config("Publish").selected(view.published);
    if row.enabled(free).build() {
        let option = GuiPartViewOption::Published(!view.published);
        actions.push(option_action(doc, view.id, option));
    }
}

pub(crate) fn draw_annotation_scale_submenu(
    ui: &Ui,
    view: &GuiPartDesignView,
    free: bool,
    ui_state: &mut RepresentationUiState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_sub) = ui.sub_menu_enabled("Annotation Scale", free) else {
        return;
    };
    let asked = chosen_ratio(ui, &view.annotation_scale, free);
    let document = ui_state.document.unwrap_or(0);
    let action =
        |scale| option_action(document, view.id, GuiPartViewOption::AnnotationScale(scale));
    actions.extend(asked.map(action));
    if draw_custom_row(ui, &view.annotation_scale, free) {
        ui_state.open_annotation_scale_dialog(view);
    }
}

/// The row shows the value of a custom scale as a decimal number.
fn draw_custom_row(ui: &Ui, scale: &PartAnnotationScale, free: bool) -> bool {
    let is_custom = is_custom_scale(scale);
    let mut row = ui
        .menu_row_config("Custom")
        .selected(is_custom)
        .enabled(free);
    if is_custom {
        let value = f64::from(scale.numerator) / f64::from(scale.denominator);
        row = row.shortcut(format!("{value:.2}"));
    }
    row.build()
}

fn is_auto_scale(scale: &PartAnnotationScale) -> bool {
    scale.mode == PART_ANNOTATION_SCALE_AUTO
}

fn is_custom_scale(scale: &PartAnnotationScale) -> bool {
    let mut fixed = FIXED_ANNOTATION_SCALES.iter();
    !is_auto_scale(scale) && !fixed.any(|&(_, n, d)| scale_matches(scale, n, d))
}

/// The scale of the row that the user pressed.
fn chosen_ratio(ui: &Ui, scale: &PartAnnotationScale, free: bool) -> Option<GuiAnnotationScale> {
    let is_auto = is_auto_scale(scale);
    let row = |label: &str, on: bool| ui.menu_row_config(label).selected(on).enabled(free).build();
    let mut chosen = row("Auto", is_auto).then_some(GuiAnnotationScale::Auto);
    for (label, num, den) in FIXED_ANNOTATION_SCALES {
        if row(label, !is_auto && scale_matches(scale, num, den)) {
            chosen = Some(GuiAnnotationScale::Fixed([num, den]));
        }
    }
    chosen
}

/// The scale of a text such as "3:2" or "1.5", as a ratio of whole numbers.
fn custom_scale(raw: &str) -> Option<GuiAnnotationScale> {
    let whole = raw
        .trim()
        .split_once(':')
        .and_then(|(left, right)| Some([left.trim().parse().ok()?, right.trim().parse().ok()?]));
    let ratio: [u32; 2] = match whole {
        Some(parts) => parts,
        None => decimal_ratio(parse_positive_scale_ratio(raw)?)?,
    };
    let is_valid = ratio.iter().all(|part| *part > 0);
    is_valid.then_some(GuiAnnotationScale::Custom(ratio))
}

fn decimal_ratio(value: f64) -> Option<[u32; 2]> {
    let parts = (value * f64::from(DECIMAL_PARTS)).round();
    let parts = (parts >= 1. && parts <= f64::from(u32::MAX)).then_some(parts as u32)?;
    let common = greatest_common_divisor(parts, DECIMAL_PARTS);
    Some([parts / common, DECIMAL_PARTS / common])
}

fn greatest_common_divisor(first: u32, second: u32) -> u32 {
    if second == 0 {
        return first;
    }
    greatest_common_divisor(second, first % second)
}

fn scale_matches(scale: &PartAnnotationScale, num: u32, den: u32) -> bool {
    scale.numerator == num && scale.denominator == den
}

pub(crate) fn classify_scale_input(raw: &str) -> ScaleInputStatus {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("Auto") {
        return ScaleInputStatus::Auto;
    }
    if custom_scale(trimmed).is_some() {
        ScaleInputStatus::ValidCustom
    } else {
        ScaleInputStatus::Invalid
    }
}

pub(crate) fn parse_positive_scale_ratio(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((left, right)) = trimmed.split_once(':') {
        let num: f64 = left.trim().parse().ok()?;
        let den: f64 = right.trim().parse().ok()?;
        return (num.is_finite() && den.is_finite() && num > 0.0 && den > 0.0).then_some(num / den);
    }
    let val: f64 = trimmed.parse().ok()?;
    (val.is_finite() && val > 0.0).then_some(val)
}

pub(crate) fn format_annotation_scale(scale: &PartAnnotationScale) -> String {
    if scale.mode == PART_ANNOTATION_SCALE_AUTO || scale.numerator == 0 || scale.denominator == 0 {
        "Auto".into()
    } else {
        format!("{}:{}", scale.numerator, scale.denominator)
    }
}

#[cfg(test)]
#[path = "tests/browser_view_options_tests.rs"]
mod tests;
