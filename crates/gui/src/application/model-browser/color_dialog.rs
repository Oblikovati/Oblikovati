// SPDX-License-Identifier: GPL-2.0-only
//! The color dialog behind Select in a line color list: swatches, slots and defined colors.
#[path = "color_hsl.rs"]
mod color_hsl;
use crate::widget_abi;
use color_hsl::{HLS_MAX, HUE_MAX, RGB_MAX, hsl_of_rgb, rgb_of_hsl};
use imgui::{ImColor32, StyleColor, StyleVar, Ui};

pub(crate) const TITLE: &str = "Color";
const BASIC_SIZE: [f32; 2] = [300., 360.];
const DEFINING_WIDTH: f32 = 640.;
const CHANNEL_AND_ACTION_ROWS: f32 = 8.;
const SWATCH: [f32; 2] = [22., 20.];
const SWATCHES_PER_ROW: usize = 8;
const CUSTOM_SLOTS: usize = 16;
const FIELD_WIDTH_PX: f32 = 176.;
const FIELD_HEIGHT_PX: f32 = 193.;
const FIELD_CELLS: usize = 24;
const BAR_WIDTH: f32 = 16.;
const FIELD_WIDTH: f32 = 70.;
const BLACK_BASIC_INDEX: usize = 16;
const BASIC_COLORS: [[u8; 3]; 24] = [
    [255, 128, 128],
    [255, 255, 128],
    [128, 255, 128],
    [0, 255, 128],
    [128, 255, 255],
    [0, 128, 255],
    [255, 128, 192],
    [255, 128, 255],
    [255, 0, 0],
    [255, 255, 0],
    [128, 255, 0],
    [0, 255, 64],
    [0, 255, 255],
    [0, 128, 192],
    [128, 128, 192],
    [255, 0, 255],
    [0, 0, 0],
    [128, 64, 64],
    [255, 128, 64],
    [0, 255, 0],
    [0, 128, 128],
    [0, 64, 128],
    [128, 128, 255],
    [255, 255, 255],
];

fn as_floats([red, green, blue]: [u8; 3]) -> [f32; 4] {
    [
        f32::from(red) / 255.,
        f32::from(green) / 255.,
        f32::from(blue) / 255.,
        1.,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwatchGroup {
    Basic,
    Custom,
}

/// What a press on OK or Cancel means; while neither is pressed the dialog stays up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorAnswer {
    Chosen([u8; 3]),
    Cancelled,
}

#[derive(Debug)]
pub(crate) struct ColorDialog {
    color: [u8; 3],
    hsl: [i32; 3],
    hsl_text: [String; 3],
    rgb_text: [String; 3],
    custom: [[u8; 3]; CUSTOM_SLOTS],
    next_slot: usize,
    defining: bool,
    highlighted: (SwatchGroup, usize),
}

impl Default for ColorDialog {
    fn default() -> Self {
        let mut dialog = Self {
            color: [0, 0, 0],
            hsl: [0, 0, 0],
            hsl_text: [String::new(), String::new(), String::new()],
            rgb_text: [String::new(), String::new(), String::new()],
            custom: [[255, 255, 255]; CUSTOM_SLOTS],
            next_slot: 0,
            defining: false,
            highlighted: (SwatchGroup::Basic, BLACK_BASIC_INDEX),
        };
        dialog.sync_texts();
        dialog
    }
}

impl ColorDialog {
    /// Start over without defining; the custom slots stay for the session.
    pub(crate) fn begin(&mut self) {
        self.defining = false;
        self.set_rgb([0, 0, 0]);
        self.highlighted = (SwatchGroup::Basic, BLACK_BASIC_INDEX);
    }

    pub(crate) fn begin_with_color(&mut self, color: Option<[u8; 3]>) {
        self.defining = false;
        let rgb = color.unwrap_or([0, 0, 0]);
        self.set_rgb(rgb);
        self.highlighted = BASIC_COLORS
            .iter()
            .position(|entry| *entry == rgb)
            .map_or((SwatchGroup::Basic, BLACK_BASIC_INDEX), |index| {
                (SwatchGroup::Basic, index)
            });
    }

    fn set_rgb(&mut self, rgb: [u8; 3]) {
        self.color = rgb;
        self.hsl = hsl_of_rgb(rgb);
        self.sync_texts();
    }

    fn sync_texts(&mut self) {
        for index in 0..3 {
            self.hsl_text[index] = self.hsl[index].to_string();
            self.rgb_text[index] = self.color[index].to_string();
        }
    }

    fn sync_rgb_texts(&mut self) {
        for index in 0..3 {
            self.rgb_text[index] = self.color[index].to_string();
        }
    }

    fn sync_hsl_texts(&mut self) {
        for index in 0..3 {
            self.hsl_text[index] = self.hsl[index].to_string();
        }
    }

    /// A frame's worth of the dialog, once its popup has been asked for.
    pub(crate) fn panel(&mut self, ui: &Ui) -> Option<ColorAnswer> {
        let size = self.fitted_size(ui);
        let [width, height] = ui.io().display_size;
        let centered = [(width - size[0]) / 2., (height - size[1]) / 2.];
        widget_abi::window_geometry(ui, centered, size, imgui::Condition::Always);
        let _dialog = ui.begin_modal_popup(TITLE)?;
        self.contents(ui);
        let answer = answer_buttons(ui, self.color);
        if answer.is_some() {
            ui.close_current_popup();
        }
        answer
    }

    fn fitted_size(&self, ui: &Ui) -> [f32; 2] {
        let style = ui.clone_style();
        let height = FIELD_HEIGHT_PX
            + CHANNEL_AND_ACTION_ROWS * ui.frame_height_with_spacing()
            + ui.frame_height()
            + style.scrollbar_size
            + 2. * (style.window_padding[1] + style.item_spacing[1]);
        let wanted = if self.defining {
            [DEFINING_WIDTH, height]
        } else {
            BASIC_SIZE
        };
        std::array::from_fn(|axis| wanted[axis].min((ui.io().display_size[axis] - 24.).max(1.)))
    }

    fn contents(&mut self, ui: &Ui) {
        let height = (ui.content_region_avail()[1] - ui.frame_height_with_spacing()).max(1.);
        let region = widget_abi::scroll_region(ui, "##color-palette", [0., height]);
        if !region.visible {
            return;
        }
        ui.group(|| self.swatches(ui));
        if self.defining {
            ui.same_line();
            ui.group(|| self.definition(ui));
        }
    }

    fn swatches(&mut self, ui: &Ui) {
        ui.text("Basic colors");
        let basic = BASIC_COLORS;
        let basic_selected =
            (self.highlighted.0 == SwatchGroup::Basic).then_some(self.highlighted.1);
        if let Some((index, chosen)) = swatch_grid(ui, "basic", &basic, basic_selected) {
            self.set_rgb(chosen);
            self.highlighted = (SwatchGroup::Basic, index);
        }
        ui.text("Custom colors");
        let custom = self.custom;
        let custom_selected =
            (self.highlighted.0 == SwatchGroup::Custom).then_some(self.highlighted.1);
        if let Some((index, chosen)) = swatch_grid(ui, "custom", &custom, custom_selected) {
            self.set_rgb(chosen);
            self.highlighted = (SwatchGroup::Custom, index);
        }
        if !self.defining && widget_abi::button(ui, "Define Custom Colors", [0.; 2]) {
            self.defining = true;
        }
    }

    fn definition(&mut self, ui: &Ui) {
        self.color_field(ui);
        let mut hsl_changed = false;
        for (index, (label, limit)) in [
            ("Hue", HUE_MAX),
            ("Saturation", HLS_MAX),
            ("Luminance", HLS_MAX),
        ]
        .into_iter()
        .enumerate()
        {
            if text_number_row(
                ui,
                label,
                &mut self.hsl_text[index],
                &mut self.hsl[index],
                limit,
            ) {
                hsl_changed = true;
            }
        }
        let mut rgb_changed = false;
        let mut rgb = self.color.map(i32::from);
        for (index, label) in ["Red", "Green", "Blue"].into_iter().enumerate() {
            if text_number_row(
                ui,
                label,
                &mut self.rgb_text[index],
                &mut rgb[index],
                RGB_MAX,
            ) {
                rgb_changed = true;
            }
        }
        if hsl_changed {
            self.color = rgb_of_hsl(self.hsl);
            self.sync_rgb_texts();
        }
        if rgb_changed {
            self.color = rgb.map(|channel| channel.clamp(0, RGB_MAX) as u8);
            self.hsl = hsl_of_rgb(self.color);
            self.sync_hsl_texts();
        }
        if widget_abi::button(ui, "Add to Custom Colors", [0.; 2]) {
            self.custom[self.next_slot] = self.color;
            self.next_slot = (self.next_slot + 1) % CUSTOM_SLOTS;
        }
    }

    /// A hue and saturation field, a brightness bar beside it and the color so far.
    fn color_field(&mut self, ui: &Ui) {
        let origin = ui.cursor_screen_pos();
        widget_abi::invisible_button(ui, c"##color-field", [FIELD_WIDTH_PX, FIELD_HEIGHT_PX]);
        let cell_w = FIELD_WIDTH_PX / FIELD_CELLS as f32;
        let cell_h = FIELD_HEIGHT_PX / FIELD_CELLS as f32;
        for row in 0..FIELD_CELLS {
            for column in 0..FIELD_CELLS {
                let hue = (column * HLS_MAX as usize / FIELD_CELLS) as i32;
                let saturation = HLS_MAX - (row * HLS_MAX as usize / FIELD_CELLS) as i32;
                let [r, g, b] = rgb_of_hsl([hue, saturation, HLS_MAX / 2]);
                let at = [
                    origin[0] + column as f32 * cell_w,
                    origin[1] + row as f32 * cell_h,
                ];
                widget_abi::filled_rect(
                    ui,
                    at,
                    [at[0] + cell_w, at[1] + cell_h],
                    ImColor32::from_rgba(r, g, b, 255),
                );
            }
        }
        if ui.is_item_active() {
            let [x, y] = ui.io().mouse_pos;
            let hue = ((x - origin[0]) / FIELD_WIDTH_PX * HLS_MAX as f32)
                .round()
                .clamp(0., HUE_MAX as f32) as i32;
            let sat = (HLS_MAX as f32 - (y - origin[1]) / FIELD_HEIGHT_PX * HLS_MAX as f32)
                .round()
                .clamp(0., HLS_MAX as f32) as i32;
            self.hsl[0] = hue;
            self.hsl[1] = sat;
            self.color = rgb_of_hsl(self.hsl);
            self.sync_texts();
        }
        ui.same_line();
        self.brightness_bar(ui);
    }

    fn brightness_bar(&mut self, ui: &Ui) {
        let origin = ui.cursor_screen_pos();
        let [hue, saturation, _] = self.hsl;
        widget_abi::invisible_button(ui, c"##color-brightness", [BAR_WIDTH, FIELD_HEIGHT_PX]);
        let cell_h = FIELD_HEIGHT_PX / FIELD_CELLS as f32;
        for row in 0..FIELD_CELLS {
            let level = HLS_MAX - (row * HLS_MAX as usize / FIELD_CELLS) as i32;
            let [r, g, b] = rgb_of_hsl([hue, saturation, level]);
            let top = origin[1] + row as f32 * cell_h;
            widget_abi::filled_rect(
                ui,
                [origin[0], top],
                [origin[0] + BAR_WIDTH, top + cell_h],
                ImColor32::from_rgba(r, g, b, 255),
            );
        }
        if ui.is_item_active() {
            let level = (HLS_MAX as f32
                - (ui.io().mouse_pos[1] - origin[1]) / FIELD_HEIGHT_PX * HLS_MAX as f32)
                .round()
                .clamp(0., HLS_MAX as f32) as i32;
            self.hsl[2] = level;
            self.color = rgb_of_hsl(self.hsl);
            self.sync_texts();
        }
        ui.same_line();
        let preview = ui.cursor_screen_pos();
        widget_abi::dummy(ui, [FIELD_WIDTH, FIELD_HEIGHT_PX]);
        let [r, g, b] = self.color;
        widget_abi::filled_rect(
            ui,
            preview,
            [preview[0] + FIELD_WIDTH, preview[1] + FIELD_HEIGHT_PX / 2.],
            ImColor32::from_rgba(r, g, b, 255),
        );
        widget_abi::literal_text(
            ui,
            [preview[0], preview[1] + FIELD_HEIGHT_PX / 2.],
            [1., 1., 1., 1.],
            "Preview",
        );
    }
}

fn text_number_row(ui: &Ui, label: &str, buffer: &mut String, value: &mut i32, limit: i32) -> bool {
    ui.set_next_item_width(FIELD_WIDTH);
    let edited = ui.input_text(label, buffer).chars_decimal(true).build();
    if !edited {
        return false;
    }
    buffer.retain(|ch| ch.is_ascii_digit());
    let parsed = buffer.parse::<i32>().unwrap_or(0);
    let clamped = parsed.clamp(0, limit);
    if clamped != parsed {
        *buffer = clamped.to_string();
    }
    let changed = clamped != *value;
    *value = clamped;
    changed
}

fn swatch_grid(
    ui: &Ui,
    group: &str,
    colors: &[[u8; 3]],
    highlighted: Option<usize>,
) -> Option<(usize, [u8; 3])> {
    let mut chosen = None;
    for (index, color) in colors.iter().enumerate() {
        let is_selected = highlighted == Some(index);
        let _tinted = [
            widget_abi::push_style_color(ui, StyleColor::Button, as_floats(*color)),
            widget_abi::push_style_color(ui, StyleColor::ButtonHovered, as_floats(*color)),
        ];
        let _border_color = is_selected
            .then(|| widget_abi::push_style_color(ui, StyleColor::Border, [1., 1., 1., 1.]));
        let _border_size = is_selected.then(|| ui.push_style_var(StyleVar::FrameBorderSize(2.)));
        if widget_abi::button(ui, &format!("##{group}-{index}"), SWATCH) {
            chosen = Some((index, *color));
        }
        if (index + 1) % SWATCHES_PER_ROW != 0 {
            ui.same_line();
        }
    }
    ui.new_line();
    chosen
}

fn answer_buttons(ui: &Ui, color: [u8; 3]) -> Option<ColorAnswer> {
    let chosen = widget_abi::button(ui, "OK##color", [80., 0.]);
    ui.same_line();
    if widget_abi::button(ui, "Cancel##color", [80., 0.]) {
        return Some(ColorAnswer::Cancelled);
    }
    chosen.then_some(ColorAnswer::Chosen(color))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_palette_keeps_the_answer_row_visible_at_both_pixel_densities() {
        for density in [1., 2.] {
            let mut context = crate::test_context::create();
            context.set_ini_filename(None);
            context.fonts().build_rgba32_texture();
            context.io_mut().display_size = [1440. / density, 900. / density];
            context.io_mut().display_framebuffer_scale = [density; 2];
            context.io_mut().delta_time = 1. / 60.;
            check_expanded_palette_frames(&mut context);
        }
    }

    fn check_expanded_palette_frames(context: &mut imgui::Context) {
        let mut dialog = ColorDialog {
            defining: true,
            ..Default::default()
        };
        for _ in 0..2 {
            let ui = context.frame();
            let size = dialog.fitted_size(ui);
            assert!(size[1] <= ui.io().display_size[1]);
            widget_abi::window_geometry(ui, [0.; 2], size, imgui::Condition::Always);
            ui.window("Color layout test").build(|| {
                dialog.contents(ui);
                assert!(answer_buttons(ui, dialog.color).is_none());
                assert!(
                    ui.is_item_visible(),
                    "expected Cancel inside the fitted dialog"
                );
            });
            context.render();
        }
    }

    #[test]
    fn a_new_dialog_is_basic_and_keeps_its_slots_when_it_starts_over() {
        let mut dialog = ColorDialog::default();
        assert!(!dialog.defining);
        assert_eq!(dialog.color, [0, 0, 0]);
        assert_eq!(dialog.highlighted, (SwatchGroup::Basic, BLACK_BASIC_INDEX));
        dialog.custom[0] = [1, 2, 3];
        dialog.defining = true;
        dialog.begin();
        assert!(!dialog.defining);
        assert_eq!(dialog.custom[0], [1, 2, 3]);
        assert_eq!(dialog.highlighted, (SwatchGroup::Basic, BLACK_BASIC_INDEX));
    }
}
