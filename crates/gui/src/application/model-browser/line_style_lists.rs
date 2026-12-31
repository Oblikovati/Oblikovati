// SPDX-License-Identifier: GPL-2.0-only
//! The lists for the color, the line type, and the weight of a line. Geometry Properties and
//! Geometry Format show the same lists (#4430).
use super::color_dialog::{ColorAnswer, ColorDialog, TITLE as COLOR_TITLE};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiSketchLineStyle, GuiStyleVaries};
use imgui::{ComboBoxFlags, ImColor32, Key, StyleColor, Ui};

pub(crate) const CONTROL_WIDTH: f32 = 200.;
pub(crate) const DEFAULT: &str = "Default";
pub(crate) const VARIES: &str = "Varies...";
const SELECT: &str = "Select";
const OTHER: &str = "Other";
const WEIGHT_POPUP: &str = "##line-weight-alt-down";
const SWATCH_SIZE: f32 = 16.;
const NAMED_COLORS: [(&str, [u8; 3]); 8] = [
    ("Black", [0, 0, 0]),
    ("Red", [255, 0, 0]),
    ("Yellow", [255, 255, 0]),
    ("Green", [0, 255, 0]),
    ("Cyan", [0, 255, 255]),
    ("Blue", [0, 0, 255]),
    ("Magenta", [255, 0, 255]),
    ("White", [255, 255, 255]),
];
/// Each type with the lengths of its strokes and gaps in pixels, for the sample in its row.
const LINE_TYPES: [(&str, &[f32]); 6] = [
    ("Continuous", &[SAMPLE_WIDTH, 0.]),
    ("Dashed", &[8., 4.]),
    ("Dotted", &[2., 4.]),
    ("Dash Dot", &[8., 4., 2., 4.]),
    ("Long Dash Dot", &[16., 4., 2., 4.]),
    ("Double Dash Dot", &[8., 4., 8., 4., 2., 4.]),
];
/// The weights in millimeters of the recorded application (scenario geometry-format-21).
const LINE_WEIGHTS: [f32; 25] = [
    0., 0.05, 0.1, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.36, 0.41, 0.51, 0.53, 0.61, 0.71, 0.79,
    0.89, 0.99, 1.07, 1.19, 1.4, 1.57, 2.01, 2.79, 3.99,
];
/// Two weights that are nearer than this show the same text.
const WEIGHT_STEP: f32 = 1e-4;
const SAMPLE_PIXELS_PER_MILLIMETER: f32 = 4.;
const SAMPLE_WIDTH: f32 = 90.;
const SAMPLE_ROW: [f32; 2] = [0., 20.];

/// The style that the lists show and change.
#[derive(Clone, Debug, Default)]
pub(crate) struct StyleLists {
    pub(crate) style: GuiSketchLineStyle,
    pub(crate) varies: GuiStyleVaries,
    weight_focused: bool,
    weight_popup_pos: Option<[f32; 2]>,
}

impl StyleLists {
    pub(crate) fn new(style: GuiSketchLineStyle, varies: GuiStyleVaries) -> Self {
        Self {
            style,
            varies,
            ..Default::default()
        }
    }

    fn set_color(&mut self, color: Option<[u8; 3]>) {
        (self.style.color, self.varies.color) = (color, false);
    }

    fn set_line_type(&mut self, line_type: Option<&str>) {
        self.style.line_type = line_type.map(str::to_owned);
        self.varies.line_type = false;
    }

    fn set_weight(&mut self, weight: Option<f32>) {
        (self.style.weight, self.varies.weight) = (weight, false);
    }
}

/// The color dialog behind Select. Its custom colors stay for the session.
#[derive(Debug, Default)]
pub(crate) struct ColorPick {
    opening: bool,
    dialog: ColorDialog,
}

impl ColorPick {
    /// The color list; Select asks for the dialog.
    pub(crate) fn row(&mut self, ui: &Ui, lists: &mut StyleLists) {
        self.opening |= color_row(ui, lists);
    }

    /// The dialog that Select opens. It is above the window, thus call it after the other controls.
    pub(crate) fn dialog(&mut self, ui: &Ui, lists: &mut StyleLists) {
        if std::mem::take(&mut self.opening) {
            self.dialog.begin_at(lists.style.color.unwrap_or_default());
            ui.open_popup(COLOR_TITLE);
        }
        if let Some(ColorAnswer::Chosen(color)) = self.dialog.panel(ui) {
            lists.set_color(Some(color));
        }
    }

    pub(crate) fn is_opening(&self) -> bool {
        self.opening
    }

    pub(crate) fn forget_request(&mut self) {
        self.opening = false;
    }

    #[cfg(test)]
    pub(super) fn request(&mut self) {
        self.opening = true;
    }
}

/// Escape for a window with lists. It closes an open list, and only the next press is for the
/// window (#4430).
#[derive(Debug, Default)]
pub(crate) struct ListEscape {
    list_was_open: bool,
}

impl ListEscape {
    /// Call one time in each frame, after the lists.
    pub(crate) fn closes_window(&mut self, ui: &Ui) -> bool {
        let list_is_open = crate::widget_abi::any_popup_open(ui);
        // Dear ImGui closes the list before this frame draws it.
        let is_for_list = std::mem::replace(&mut self.list_was_open, list_is_open) || list_is_open;
        !is_for_list && ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape)
    }
}

pub(crate) fn color_label(style: &GuiSketchLineStyle, varies: bool) -> String {
    if varies {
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

pub(crate) fn weight_label(weight: Option<f32>) -> String {
    weight.map_or_else(
        || DEFAULT.to_owned(),
        |millimeters| format!("{millimeters:.2} mm"),
    )
}

/// A type of the list has its name there; a type from a file has the name from its file.
fn type_label(line_type: Option<&str>) -> &str {
    let Some(name) = line_type else {
        return DEFAULT;
    };
    listed_type(name).unwrap_or(name)
}

fn listed_type(name: &str) -> Option<&'static str> {
    let mut names = LINE_TYPES.into_iter().map(|(listed, _)| listed);
    names.find(|listed| listed.eq_ignore_ascii_case(name))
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
fn color_row(ui: &Ui, lists: &mut StyleLists) -> bool {
    ui.set_next_item_width(CONTROL_WIDTH);
    let label = color_label(&lists.style, lists.varies.color);
    let selecting = tall_list(ui, "Line Color", &label)
        .map(|_list| draw_color_choices(ui, lists, &label))
        .unwrap_or(false);
    if !lists.varies.color
        && let Some(rgb) = lists.style.color
    {
        draw_color_swatch(ui, rgb);
    }
    selecting
}

fn draw_color_choices(ui: &Ui, lists: &mut StyleLists, shown: &str) -> bool {
    if list_row(ui, DEFAULT, shown == DEFAULT) {
        lists.set_color(None);
    }
    for (name, color) in NAMED_COLORS {
        if list_row(ui, name, shown == name) {
            lists.set_color(Some(color));
        }
    }
    // The color from the dialog stays in the list while it is in use.
    if shown.starts_with('(') {
        list_row(ui, shown, true);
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

/// The list of the line types.
pub(crate) fn type_row(ui: &Ui, lists: &mut StyleLists) {
    draw_types(ui, lists, false);
}

/// As [`type_row`], with the row Other. True when Other asks for a type that is not in the list.
/// While such a type is in use, Other is that type, and it asks for nothing.
pub(crate) fn type_row_with_other(ui: &Ui, lists: &mut StyleLists) -> bool {
    draw_types(ui, lists, true)
}

fn draw_types(ui: &Ui, lists: &mut StyleLists, with_other: bool) -> bool {
    ui.set_next_item_width(CONTROL_WIDTH);
    let shown = match lists.varies.line_type {
        true => VARIES.to_owned(),
        false => type_label(lists.style.line_type.as_deref()).to_owned(),
    };
    let Some(_list) = tall_list(ui, "Line Type", &shown) else {
        return false;
    };
    if list_row(ui, DEFAULT, shown == DEFAULT) {
        lists.set_line_type(None);
    }
    for (name, strokes) in LINE_TYPES {
        if type_sample_row(ui, name, strokes, shown == name) {
            lists.set_line_type(Some(name));
        }
    }
    let is_other = ![DEFAULT, VARIES].contains(&shown.as_str()) && listed_type(&shown).is_none();
    with_other && list_row(ui, OTHER, is_other) && !is_other
}

pub(crate) fn weight_row(ui: &Ui, lists: &mut StyleLists) {
    ui.set_next_item_width(CONTROL_WIDTH);
    let shown = match lists.varies.weight {
        true => VARIES.to_owned(),
        false => weight_label(lists.style.weight),
    };
    let list = ui.drop_list("Line Weight", &shown);
    let opened_combo = match list.flags(ComboBoxFlags::HEIGHT_LARGE).open() {
        Some(_list) => {
            weight_list_items(ui, lists);
            true
        }
        None => false,
    };
    update_weight_alt_popup(ui, lists, opened_combo);
    draw_weight_alt_popup(ui, lists);
}

fn update_weight_alt_popup(ui: &Ui, lists: &mut StyleLists, opened_combo: bool) {
    let (rect_min, rect_max) = (ui.item_rect_min(), ui.item_rect_max());
    if opened_combo || ui.is_item_focused() || ui.is_item_activated() {
        lists.weight_focused = true;
    }
    if !opened_combo
        && lists.weight_focused
        && ui.io().key_alt
        && ui.is_key_pressed_no_repeat(Key::DownArrow)
    {
        lists.weight_popup_pos = Some([rect_min[0], rect_max[1]]);
        ui.open_popup(WEIGHT_POPUP);
    }
}

fn draw_weight_alt_popup(ui: &Ui, lists: &mut StyleLists) {
    if let Some(pos) = lists.weight_popup_pos {
        crate::widget_abi::window_geometry(
            ui,
            pos,
            [CONTROL_WIDTH + 60., 380.],
            imgui::Condition::Always,
        );
    }
    if let Some(_popup) = ui.popup_menu(WEIGHT_POPUP) {
        let region = crate::widget_abi::scroll_region(ui, "##line-weight-scroll", [0., 360.]);
        if region.visible && weight_list_items(ui, lists) {
            ui.close_current_popup();
            lists.weight_popup_pos = None;
        }
    }
}

fn weight_list_items(ui: &Ui, lists: &mut StyleLists) -> bool {
    let current = lists.style.weight.filter(|_| !lists.varies.weight);
    let is_default = current.is_none() && !lists.varies.weight;
    let mut picked = list_row(ui, DEFAULT, is_default);
    if picked {
        lists.set_weight(None);
    }
    for weight in LINE_WEIGHTS {
        let selected = current.is_some_and(|current| (current - weight).abs() < WEIGHT_STEP);
        if weight_sample_row(ui, weight, selected) {
            lists.set_weight(Some(weight));
            picked = true;
        }
    }
    picked
}

fn weight_sample_row(ui: &Ui, weight: f32, selected: bool) -> bool {
    let label = weight_label(Some(weight));
    let thickness = (weight * SAMPLE_PIXELS_PER_MILLIMETER).max(1.);
    sample_row(ui, &label, selected, (&[SAMPLE_WIDTH, 0.], thickness))
}

fn type_sample_row(ui: &Ui, name: &str, strokes: &[f32], selected: bool) -> bool {
    sample_row(ui, name, selected, (strokes, 1.))
}

/// A row with its text at the left and a sample of the line at the right.
fn sample_row(ui: &Ui, label: &str, selected: bool, (strokes, thickness): (&[f32], f32)) -> bool {
    let row = ui.choice_row_config(label).selected(selected);
    let chosen = row.size(SAMPLE_ROW).build();
    let [right, bottom] = ui.item_rect_max();
    let left = right - SAMPLE_WIDTH;
    let middle = (ui.item_rect_min()[1] + bottom) / 2.;
    let color = ui.style_color(StyleColor::Text);
    let picture = ui.get_window_draw_list();
    for [from, to] in drawn_parts(strokes) {
        picture
            .add_line([left + from, middle], [left + to, middle], color)
            .thickness(thickness)
            .build();
    }
    chosen
}

/// The parts of the sample that have ink: each stroke, until the end of the sample.
fn drawn_parts(strokes: &[f32]) -> Vec<[f32; 2]> {
    let (mut at, mut parts) = (0., Vec::new());
    for stroke in strokes.chunks(2).cycle() {
        if at >= SAMPLE_WIDTH {
            break;
        }
        parts.push([at, (at + stroke[0]).min(SAMPLE_WIDTH)]);
        at += stroke.iter().sum::<f32>();
    }
    parts
}

#[cfg(test)]
#[path = "line_style_lists_tests.rs"]
mod tests;
