// SPDX-License-Identifier: GPL-2.0-only
//! Expanded Sketch ribbon Format controls: per-entity line pattern, color, and line weight.
use crate::application::model_browser::color_dialog::{
    ColorAnswer, ColorDialog, TITLE as COLOR_TITLE,
};
use crate::{GuiCommandState, GuiShellAction, GuiSketchEntityFormatPatch};
use imgui::{ComboBoxFlags, ImColor32, Ui};

const DEFAULT: &str = "Default";
const SELECT: &str = "Select";
const SAMPLE_WIDTH: f32 = 64.;
const SAMPLE_ROW: [f32; 2] = [0., 20.];
const SAMPLE_PIXELS_PER_MM: f32 = 4.;

const LINE_PATTERNS: [(&str, &str); 6] = [
    (DEFAULT, ""),
    ("Continuous", "continuous"),
    ("Dashed", "dashed"),
    ("Hidden", "hidden"),
    ("Center", "center"),
    ("Phantom", "phantom"),
];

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

const LINE_WEIGHTS: [f64; 9] = [0.13, 0.25, 0.35, 0.50, 0.61, 0.70, 1.00, 1.40, 2.00];

#[derive(Default)]
pub(crate) struct SketchFormatControls {
    color_dialog: ColorDialog,
    color_opening: bool,
    recent_custom_color: Option<[u8; 3]>,
}

impl SketchFormatControls {
    pub(crate) fn draw_expansion(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let disabled = ui.begin_disabled(!state.sketch_format_available);
        let width = ui.content_region_avail()[0].max(160.);
        self.line_pattern_combo(ui, state, width, actions);
        self.color_combo(ui, state, width, actions);
        self.line_weight_combo(ui, state, width, actions);
        drop(disabled);
    }

    pub(crate) fn draw_color_modal(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.color_opening) {
            ui.open_popup(COLOR_TITLE);
        }
        if let Some(ColorAnswer::Chosen(rgb)) = self.color_dialog.panel(ui) {
            if !is_named_color(rgb) {
                self.recent_custom_color = Some(rgb);
            }
            actions.push(GuiShellAction::SetSketchEntityFormat(
                GuiSketchEntityFormatPatch::Color(Some(rgb)),
            ));
        }
    }

    fn line_pattern_combo(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        width: f32,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let current = state
            .sketch_entity_format
            .line_type
            .as_deref()
            .unwrap_or("");
        let preview = line_pattern_label(current);
        ui.set_next_item_width(width);
        let Some(_combo) = ui.begin_combo_with_flags(
            "##sketch-format-line-type",
            preview,
            ComboBoxFlags::HEIGHT_SMALL,
        ) else {
            return;
        };
        for &(label, key) in &LINE_PATTERNS {
            if pattern_sample_row(ui, label, key, key == current) {
                actions.push(GuiShellAction::SetSketchEntityFormat(
                    GuiSketchEntityFormatPatch::LineType(key.to_owned()),
                ));
            }
        }
    }

    fn color_combo(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        width: f32,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let current = state.sketch_entity_format.color;
        let preview = color_label(current);
        ui.set_next_item_width(width);
        let Some(_combo) = ui.begin_combo_with_flags(
            "##sketch-format-color",
            &preview,
            ComboBoxFlags::HEIGHT_LARGEST,
        ) else {
            return;
        };
        if ui
            .selectable_config(DEFAULT)
            .selected(current.is_none())
            .build()
        {
            actions.push(GuiShellAction::SetSketchEntityFormat(
                GuiSketchEntityFormatPatch::Color(None),
            ));
        }
        for &(name, rgb) in &NAMED_COLORS {
            if color_swatch_row(ui, name, rgb, current == Some(rgb)) {
                actions.push(GuiShellAction::SetSketchEntityFormat(
                    GuiSketchEntityFormatPatch::Color(Some(rgb)),
                ));
            }
        }
        let custom = current
            .filter(|rgb| !is_named_color(*rgb))
            .or_else(|| self.recent_custom_color.filter(|rgb| !is_named_color(*rgb)));
        if let Some(rgb) = custom {
            let label = custom_rgb_label(rgb);
            if color_swatch_row(ui, &label, rgb, current == Some(rgb)) {
                actions.push(GuiShellAction::SetSketchEntityFormat(
                    GuiSketchEntityFormatPatch::Color(Some(rgb)),
                ));
            }
        }
        if ui.selectable_config(SELECT).selected(false).build() {
            self.color_dialog.begin_with_color(current);
            self.color_opening = true;
        }
    }

    fn line_weight_combo(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        width: f32,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let current = state.sketch_entity_format.line_weight;
        let preview = weight_label(current);
        ui.set_next_item_width(width);
        let Some(_combo) = ui.begin_combo_with_flags(
            "##sketch-format-line-weight",
            &preview,
            ComboBoxFlags::HEIGHT_REGULAR,
        ) else {
            return;
        };
        if ui
            .selectable_config(DEFAULT)
            .selected(current.is_none())
            .build()
        {
            actions.push(GuiShellAction::SetSketchEntityFormat(
                GuiSketchEntityFormatPatch::LineWeight(0.0),
            ));
        }
        for &weight in &LINE_WEIGHTS {
            let selected = current.is_some_and(|active| (active - weight).abs() < 1e-4);
            if weight_sample_row(ui, weight, selected) {
                actions.push(GuiShellAction::SetSketchEntityFormat(
                    GuiSketchEntityFormatPatch::LineWeight(weight),
                ));
            }
        }
    }
}

fn line_pattern_label(key: &str) -> &'static str {
    LINE_PATTERNS
        .iter()
        .find(|(_, candidate)| *candidate == key)
        .map_or(DEFAULT, |(label, _)| *label)
}

fn is_named_color(rgb: [u8; 3]) -> bool {
    NAMED_COLORS.iter().any(|(_, named)| *named == rgb)
}

fn custom_rgb_label([r, g, b]: [u8; 3]) -> String {
    format!("({r})({g})({b})")
}

fn color_label(color: Option<[u8; 3]>) -> String {
    let Some(rgb) = color else {
        return DEFAULT.to_owned();
    };
    NAMED_COLORS
        .iter()
        .find(|(_, named)| *named == rgb)
        .map_or_else(|| custom_rgb_label(rgb), |(name, _)| (*name).to_owned())
}

fn weight_label(weight: Option<f64>) -> String {
    weight.map_or_else(|| DEFAULT.to_owned(), |mm| format!("{mm:.2} mm"))
}

fn pattern_sample_row(ui: &Ui, label: &str, key: &str, selected: bool) -> bool {
    let chosen = ui
        .selectable_config(label)
        .selected(selected)
        .size(SAMPLE_ROW)
        .build();
    if key.is_empty() {
        return chosen;
    }
    let right = ui.item_rect_max()[0] - 4.;
    let left = (right - SAMPLE_WIDTH).max(ui.item_rect_min()[0] + 84.);
    let y = (ui.item_rect_min()[1] + ui.item_rect_max()[1]) * 0.5;
    let color = ui.style_color(imgui::StyleColor::Text);
    let draw = ui.get_window_draw_list();
    let dashes: &[(f32, f32)] = match key {
        "dashed" => &[(0.0, 0.25), (0.37, 0.62), (0.75, 1.0)],
        "hidden" => &[(0.0, 0.14), (0.24, 0.38), (0.48, 0.62), (0.72, 0.86)],
        "center" => &[(0.0, 0.42), (0.50, 0.60), (0.68, 1.0)],
        "phantom" => &[(0.0, 0.36), (0.44, 0.52), (0.60, 0.68), (0.76, 1.0)],
        _ => &[(0.0, 1.0)],
    };
    let span = (right - left).max(1.);
    for &(start, end) in dashes {
        draw.add_line([left + span * start, y], [left + span * end, y], color)
            .thickness(1.5)
            .build();
    }
    chosen
}

fn color_swatch_row(ui: &Ui, label: &str, [r, g, b]: [u8; 3], selected: bool) -> bool {
    let chosen = ui
        .selectable_config(label)
        .selected(selected)
        .size(SAMPLE_ROW)
        .build();
    let right = ui.item_rect_max()[0] - 4.;
    let top = ui.item_rect_min()[1] + 3.;
    let bottom = ui.item_rect_max()[1] - 3.;
    crate::widget_abi::filled_rect(
        ui,
        [right - 16., top],
        [right, bottom],
        ImColor32::from_rgba(r, g, b, 255),
    );
    chosen
}

fn weight_sample_row(ui: &Ui, weight: f64, selected: bool) -> bool {
    let chosen = ui
        .selectable_config(weight_label(Some(weight)))
        .selected(selected)
        .size(SAMPLE_ROW)
        .build();
    let right = ui.item_rect_max()[0] - 4.;
    let left = (right - SAMPLE_WIDTH).max(ui.item_rect_min()[0] + 72.);
    let y = (ui.item_rect_min()[1] + ui.item_rect_max()[1]) * 0.5;
    let color = ui.style_color(imgui::StyleColor::Text);
    ui.get_window_draw_list()
        .add_line([left, y], [right, y], color)
        .thickness((weight as f32 * SAMPLE_PIXELS_PER_MM).max(1.))
        .build();
    chosen
}
