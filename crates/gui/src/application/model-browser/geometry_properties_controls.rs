// SPDX-License-Identifier: GPL-2.0-only
//! Row controls and validation helpers for the Geometry Properties dialog.
use super::{Editing, PropertiesTarget};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction, GuiSketchLineStyle};
use imgui::{ComboBoxFlags, ImColor32, StyleColor, Ui};

pub(super) const CONTROL_WIDTH: f32 = 200.;
pub(super) const DEFAULT: &str = "Default";
pub(super) const VARIES: &str = "Varies...";
const SELECT: &str = "Select";
const WEIGHT_POPUP: &str = "##line-weight-alt-down";
const SWATCH_SIZE: f32 = 16.;
const INVALID_TEXT_COLOR: [f32; 4] = [0.95, 0.15, 0.15, 1.0];

pub(super) const NAMED_COLORS: [(&str, [u8; 3]); 8] = [
    ("Black", [0, 0, 0]),
    ("Red", [255, 0, 0]),
    ("Yellow", [255, 255, 0]),
    ("Green", [0, 255, 0]),
    ("Cyan", [0, 255, 255]),
    ("Blue", [0, 0, 255]),
    ("Magenta", [255, 0, 255]),
    ("White", [255, 255, 255]),
];
const LINE_TYPES: [&str; 7] = [
    DEFAULT,
    "Continuous",
    "Dashed",
    "Dotted",
    "Dash Dot",
    "Long Dash Dot",
    "Double Dash Dot",
];
/// Millimeter weights covering standard sketch and block presets, scrollable in HEIGHT_LARGE.
const LINE_WEIGHTS: [f32; 22] = [
    0.13, 0.18, 0.2, 0.25, 0.3, 0.35, 0.41, 0.5, 0.53, 0.61, 0.7, 0.79, 0.89, 0.99, 1., 1.07, 1.19,
    1.4, 1.57, 2.01, 2.79, 3.99,
];
const SAMPLE_PIXELS_PER_MILLIMETER: f32 = 4.;
const SAMPLE_WIDTH: f32 = 90.;
const SAMPLE_ROW: [f32; 2] = [0., 20.];

pub(super) fn color_label(style: &GuiSketchLineStyle, mixed: bool) -> String {
    if mixed {
        return VARIES.to_owned();
    }
    let Some(color) = style.color else {
        return DEFAULT.to_owned();
    };
    NAMED_COLORS
        .iter()
        .find(|(_, named)| *named == color)
        .map_or_else(
            || format!("({})({})({})", color[0], color[1], color[2]),
            |(name, _)| (*name).to_owned(),
        )
}

pub(super) fn weight_label(weight: Option<f32>) -> String {
    weight.map_or_else(
        || DEFAULT.to_owned(),
        |millimeters| format!("{millimeters} mm"),
    )
}

pub(super) fn parse_scale(text: &str) -> Option<f32> {
    let normalized = text.trim().replace(',', ".");
    if normalized.is_empty() {
        return None;
    }
    let value = normalized.parse::<f32>().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

fn tall_list<'ui>(ui: &'ui Ui, label: &str, shown: &str) -> Option<imgui::ComboBoxToken<'ui>> {
    ui.drop_list(label, shown)
        .flags(ComboBoxFlags::HEIGHT_LARGEST)
        .open()
}

fn list_row(ui: &Ui, label: &str, selected: bool) -> bool {
    ui.choice_row_config(label).selected(selected).build()
}

/// True when Select asks for the color dialog.
pub(super) fn color_row(ui: &Ui, editing: &mut Editing) -> bool {
    ui.set_next_item_width(CONTROL_WIDTH);
    let label = color_label(&editing.style, editing.mixed_color);
    let selecting = tall_list(ui, "Line Color", &label)
        .map(|_list| draw_color_choices(ui, editing))
        .unwrap_or(false);
    if !editing.mixed_color
        && let Some(rgb) = editing.style.color
    {
        draw_color_swatch(ui, rgb);
    }
    selecting
}

fn draw_color_choices(ui: &Ui, editing: &mut Editing) -> bool {
    if list_row(
        ui,
        DEFAULT,
        !editing.mixed_color && editing.style.color.is_none(),
    ) {
        (editing.style.color, editing.mixed_color) = (None, false);
    }
    for (name, color) in NAMED_COLORS {
        if list_row(
            ui,
            name,
            !editing.mixed_color && editing.style.color == Some(color),
        ) {
            (editing.style.color, editing.mixed_color) = (Some(color), false);
        }
    }
    list_row(ui, SELECT, false)
}

fn draw_color_swatch(ui: &Ui, [r, g, b]: [u8; 3]) {
    ui.same_line();
    let origin = ui.cursor_screen_pos();
    crate::widget_abi::dummy(ui, [SWATCH_SIZE, SWATCH_SIZE]);
    let end = [origin[0] + SWATCH_SIZE, origin[1] + SWATCH_SIZE];
    crate::widget_abi::filled_rect(ui, origin, end, ImColor32::from_rgba(r, g, b, 255));
}

pub(super) fn type_row(ui: &Ui, editing: &mut Editing) {
    ui.set_next_item_width(CONTROL_WIDTH);
    let shown = editing.style.line_type.clone();
    let shown = shown.as_deref().unwrap_or(DEFAULT);
    let Some(_list) = tall_list(ui, "Line Type", shown) else {
        return;
    };
    for name in LINE_TYPES {
        if list_row(ui, name, name.eq_ignore_ascii_case(shown)) {
            editing.style.line_type = (name != DEFAULT).then(|| name.to_owned());
        }
    }
}

pub(super) fn weight_row(ui: &Ui, editing: &mut Editing) {
    ui.set_next_item_width(CONTROL_WIDTH);
    let shown = weight_label(editing.style.weight);
    let mut opened_combo = false;
    if let Some(_list) = ui
        .drop_list("Line Weight", &shown)
        .flags(ComboBoxFlags::HEIGHT_LARGE)
        .open()
    {
        opened_combo = true;
        weight_list_items(ui, editing);
    }
    update_weight_alt_popup(ui, editing, opened_combo);
    draw_weight_alt_popup(ui, editing);
}

fn update_weight_alt_popup(ui: &Ui, editing: &mut Editing, opened_combo: bool) {
    let (rect_min, rect_max) = (ui.item_rect_min(), ui.item_rect_max());
    if opened_combo || ui.is_item_focused() || ui.is_item_activated() {
        editing.weight_focused = true;
    }
    if !opened_combo
        && editing.weight_focused
        && ui.io().key_alt
        && ui.is_key_pressed_no_repeat(imgui::Key::DownArrow)
    {
        editing.weight_popup_pos = Some([rect_min[0], rect_max[1]]);
        ui.open_popup(WEIGHT_POPUP);
    }
}

fn draw_weight_alt_popup(ui: &Ui, editing: &mut Editing) {
    if let Some(pos) = editing.weight_popup_pos {
        crate::widget_abi::window_geometry(
            ui,
            pos,
            [CONTROL_WIDTH + 60., 380.],
            imgui::Condition::Always,
        );
    }
    if let Some(_popup) = ui.popup_menu(WEIGHT_POPUP) {
        let region = crate::widget_abi::scroll_region(ui, "##line-weight-scroll", [0., 360.]);
        if region.visible && weight_list_items(ui, editing) {
            ui.close_current_popup();
            editing.weight_popup_pos = None;
        }
    }
}

fn weight_list_items(ui: &Ui, editing: &mut Editing) -> bool {
    let mut picked = false;
    if list_row(ui, DEFAULT, editing.style.weight.is_none()) {
        editing.style.weight = None;
        picked = true;
    }
    for weight in LINE_WEIGHTS {
        let selected = editing
            .style
            .weight
            .is_some_and(|current| (current - weight).abs() < 1e-4);
        if weight_sample_row(ui, weight, selected) {
            editing.style.weight = Some(weight);
            picked = true;
        }
    }
    picked
}

fn weight_sample_row(ui: &Ui, weight: f32, selected: bool) -> bool {
    let chosen = ui
        .choice_row_config(weight_label(Some(weight)))
        .selected(selected)
        .size(SAMPLE_ROW)
        .build();
    let [right, top] = [ui.item_rect_max()[0], ui.item_rect_min()[1]];
    let middle = top + SAMPLE_ROW[1] / 2.;
    let color = ui.style_color(StyleColor::Text);
    ui.get_window_draw_list()
        .add_line([right - SAMPLE_WIDTH, middle], [right, middle], color)
        .thickness((weight * SAMPLE_PIXELS_PER_MILLIMETER).max(1.))
        .build();
    chosen
}

/// The value stays beside its box, kept for when Scale is checked again.
pub(super) fn scale_row(ui: &Ui, editing: &mut Editing) {
    let scaled = scale_toggle(ui, editing);
    ui.same_line();
    let _muted = ui.begin_disabled(!scaled);
    ui.set_next_item_width(CONTROL_WIDTH / 2.);
    if editing.mixed_scale {
        let mut varies = VARIES.to_owned();
        ui.input_text("##line-scale", &mut varies)
            .read_only(true)
            .build();
        return crate::accessibility::record_input(ui, "Scale value", VARIES, scaled);
    }
    draw_scale_input(ui, editing, scaled);
}

fn scale_toggle(ui: &Ui, editing: &mut Editing) -> bool {
    let mut scaled = !editing.mixed_scale && editing.scale_checked;
    if crate::accessibility::checkbox(ui, "Scale", &mut scaled, true) {
        editing.mixed_scale = false;
        editing.scale_checked = scaled;
        editing.style.scale =
            scaled.then(|| parse_scale(&editing.scale_text).unwrap_or(editing.scale_shown));
    }
    scaled
}

fn draw_scale_input(ui: &Ui, editing: &mut Editing, scaled: bool) {
    let invalid = editing.scale_checked && parse_scale(&editing.scale_text).is_none();
    let _invalid_color = invalid
        .then(|| crate::widget_abi::push_style_color(ui, StyleColor::Text, INVALID_TEXT_COLOR));
    if std::mem::take(&mut editing.refocus_scale) {
        ui.set_keyboard_focus_here();
    }
    let edited = ui
        .input_text("##line-scale", &mut editing.scale_text)
        .auto_select_all(true)
        .build();
    crate::accessibility::record_input(ui, "Scale value", &editing.scale_text, scaled);
    if edited
        && editing.scale_checked
        && let Some(value) = parse_scale(&editing.scale_text)
    {
        editing.scale_shown = value;
        editing.style.scale = Some(value);
    }
}

pub(super) enum AnswerOutcome {
    Stay,
    Close,
    InvalidScale,
}

pub(super) fn answer_row(
    ui: &Ui,
    state: &GuiCommandState,
    editing: &mut Editing,
    actions: &mut Vec<GuiShellAction>,
) -> AnswerOutcome {
    let (invalid, changed) = edit_status(editing);
    let (ok, cancel, applied) = draw_answer_buttons(ui, changed);
    if changed && (ok || applied) {
        if invalid {
            return AnswerOutcome::InvalidScale;
        }
        commit_editing_style(state, editing, actions);
    }
    if ok || cancel {
        AnswerOutcome::Close
    } else {
        AnswerOutcome::Stay
    }
}

fn commit_editing_style(
    state: &GuiCommandState,
    editing: &mut Editing,
    actions: &mut Vec<GuiShellAction>,
) {
    emit_apply(state, editing, actions);
    editing.applied = editing.style.clone();
    editing.applied_mixed_color = editing.mixed_color;
}

fn edit_status(editing: &Editing) -> (bool, bool) {
    let invalid =
        !editing.mixed_scale && editing.scale_checked && parse_scale(&editing.scale_text).is_none();
    let changed = editing.style != editing.applied
        || editing.mixed_color != editing.applied_mixed_color
        || invalid;
    (invalid, changed)
}

fn draw_answer_buttons(ui: &Ui, changed: bool) -> (bool, bool, bool) {
    let ok = crate::widget_abi::button(ui, "OK", [80., 0.]);
    ui.same_line();
    let cancel = crate::widget_abi::button(ui, "Cancel", [80., 0.]);
    ui.same_line();
    let _muted = ui.begin_disabled(!changed);
    (
        ok,
        cancel,
        crate::widget_abi::button(ui, "Apply", [80., 0.]),
    )
}

fn emit_apply(state: &GuiCommandState, editing: &Editing, actions: &mut Vec<GuiShellAction>) {
    let document = state.document.unwrap_or(0);
    let style = editing.style.clone();
    actions.push(match &editing.target {
        PropertiesTarget::Sketch(sketch) => GuiShellAction::SetSketchLineStyle {
            document,
            sketch: *sketch,
            style,
        },
        PropertiesTarget::BlockDefinition(name) => GuiShellAction::SetBlockDefinitionStyle {
            document,
            name: name.clone(),
            style,
        },
    });
}
