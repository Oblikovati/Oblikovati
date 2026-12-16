// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Format Text editor for creating and editing drawing general text notes.
use super::property_catalog::{PRECISIONS, PROPERTY_TYPES, dependent_items};
use crate::declarative::view_models::drawing::{
    GuiDrawingTextAlignment as DrawingTextAlignment,
    GuiDrawingTextNoteDefinition as DrawingTextNoteDefinition,
    GuiDrawingTextStyleRun as DrawingTextStyleRun, apply_style_to_char_range, sync_runs_with_text,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingModelSource, GuiDrawingProjection};
use imgui::Ui;

pub(crate) const TEXT_NOTE_FORMAT_WINDOW: &str = "Format Text###drawing-text-note-format-text";
const WINDOW_WIDTH: f32 = 520.0;
const WINDOW_HEIGHT: f32 = 380.0;
const PRESETS: [&str; 1] = ["No Preset"];
const NOTE_STYLES: [&str; 2] = ["Note Text (ISO)", "Note Text (ANSI)"];
const FONTS: [&str; 3] = ["Tahoma", "ISOPEUR", "Arial"];
const SIZES: [&str; 5] = ["0.120 in", "2.5 mm", "3.5 mm", "5.0 mm", "7.0 mm"];

/// Accepted result of the Format Text editor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextNoteFormatDraft {
    pub text: String,
    pub runs: Vec<DrawingTextStyleRun>,
    pub font_name: String,
    pub text_height_label: String,
    pub style_name: String,
    pub alignment: DrawingTextAlignment,
}

/// Outcome reported when the Format Text editor finishes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TextNoteFormatOutcome {
    Accepted(TextNoteFormatDraft),
    Cancelled,
}

/// Dockable Format Text editor with rich-text formatting and property/parameter insertion.
pub(crate) struct TextNoteFormatTextDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    text: String,
    runs: Vec<DrawingTextStyleRun>,
    last_selection: Option<(usize, usize)>,
    preset: usize,
    style: usize,
    font: usize,
    size: usize,
    alignment: DrawingTextAlignment,
    prop_type: usize,
    source_index: usize,
    item_index: usize,
    precision: usize,
    focus_input: bool,
}

impl Default for TextNoteFormatTextDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            text: String::new(),
            runs: Vec::new(),
            last_selection: None,
            preset: 0,
            style: 0,
            font: 0,
            size: 0,
            alignment: DrawingTextAlignment::Left,
            prop_type: 0,
            source_index: 0,
            item_index: 0,
            precision: 3,
            focus_input: false,
        }
    }
}

impl DockableWindow for TextNoteFormatTextDialog {}

impl TextNoteFormatTextDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TEXT_NOTE_FORMAT_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn current_draft(&self) -> TextNoteFormatDraft {
        TextNoteFormatDraft {
            text: self.text.clone(),
            runs: sync_runs_with_text(&self.runs, &self.text),
            font_name: FONTS[self.font].into(),
            text_height_label: SIZES[self.size].into(),
            style_name: NOTE_STYLES[self.style].into(),
            alignment: self.alignment,
        }
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn open_new(&mut self, document: u64) {
        self.document = Some(document);
        self.text.clear();
        self.runs.clear();
        self.last_selection = None;
        self.preset = 0;
        self.style = 0;
        self.font = 0;
        self.size = 0;
        self.alignment = DrawingTextAlignment::Left;
        self.prop_type = 0;
        self.source_index = 0;
        self.item_index = 0;
        self.precision = 3;
        self.open = true;
        self.focus_input = true;
    }

    pub(crate) fn open_existing(&mut self, document: u64, note: &DrawingTextNoteDefinition) {
        self.document = Some(document);
        self.text = note.text.clone();
        self.runs = sync_runs_with_text(&note.runs, &note.text);
        self.last_selection = None;
        self.font = FONTS.iter().position(|f| *f == note.font_name).unwrap_or(0);
        self.size = SIZES
            .iter()
            .position(|s| *s == note.text_height_label)
            .unwrap_or(0);
        self.style = NOTE_STYLES
            .iter()
            .position(|s| *s == note.style_name)
            .unwrap_or(0);
        self.alignment = note.alignment;
        self.open = true;
        self.focus_input = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.text.clear();
        self.runs.clear();
        self.last_selection = None;
        self.focus_input = false;
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        projection: Option<&GuiDrawingProjection>,
    ) -> Option<TextNoteFormatOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, TEXT_NOTE_FORMAT_WINDOW, &mut keep_open)
            .size(
                [WINDOW_WIDTH, WINDOW_HEIGHT],
                imgui::Condition::FirstUseEver,
            )
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TEXT_NOTE_FORMAT_WINDOW);
            self.draw_style_toolbar(ui);
            ui.separator();
            self.draw_property_toolbar(ui, state, projection);
            ui.separator();
            self.draw_text_area(ui);
            ui.separator();
            let can_accept = !self.text.trim().is_empty();
            let disabled = ui.begin_disabled(!can_accept);
            if crate::accessibility::button(ui, "OK", [0., 0.], can_accept) {
                outcome = Some(TextNoteFormatOutcome::Accepted(self.current_draft()));
            }
            drop(disabled);
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true)
                || (!ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape))
            {
                outcome = Some(TextNoteFormatOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            outcome = Some(TextNoteFormatOutcome::Cancelled);
        }
        if outcome.is_some() {
            self.close();
        }
        outcome
    }

    fn draw_style_toolbar(&mut self, ui: &Ui) {
        ui.set_next_item_width(110.0);
        crate::accessibility::combo_simple_string(ui, "Preset", &mut self.preset, &PRESETS, true);
        ui.same_line();
        ui.set_next_item_width(155.0);
        crate::accessibility::combo_simple_string(
            ui,
            "Note Style",
            &mut self.style,
            &NOTE_STYLES,
            true,
        );

        ui.set_next_item_width(110.0);
        crate::accessibility::combo_simple_string(ui, "Font", &mut self.font, &FONTS, true);
        ui.same_line();
        ui.set_next_item_width(90.0);
        crate::accessibility::combo_simple_string(ui, "Size", &mut self.size, &SIZES, true);
        ui.same_line();
        ui.text("Paragraph:");
        ui.same_line();
        for (label, align) in [
            ("Left", DrawingTextAlignment::Left),
            ("Center", DrawingTextAlignment::Center),
            ("Right", DrawingTextAlignment::Right),
        ] {
            let active = self.alignment == align;
            let _col = active
                .then(|| ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]));
            let clicked = ui.small_button(label);
            crate::accessibility::record_button(ui, label, true);
            if clicked {
                self.alignment = align;
            }
            drop(_col);
            ui.same_line();
        }
        ui.new_line();

        let (sel_bold, sel_italic, sel_underline) = self.selection_style_flags();
        if style_toggle_button(ui, "Bold", sel_bold) {
            self.apply_format_toggle(true, false, false);
        }
        ui.same_line();
        if style_toggle_button(ui, "Italic", sel_italic) {
            self.apply_format_toggle(false, true, false);
        }
        ui.same_line();
        if style_toggle_button(ui, "Underline", sel_underline) {
            self.apply_format_toggle(false, false, true);
        }
    }

    fn draw_property_toolbar(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        projection: Option<&GuiDrawingProjection>,
    ) {
        let prev_type = self.prop_type;
        ui.set_next_item_width(195.0);
        if let Some(_combo) = ui.begin_combo_with_flags(
            "Type",
            PROPERTY_TYPES[self.prop_type],
            imgui::ComboBoxFlags::HEIGHT_LARGE,
        ) {
            for (idx, label) in PROPERTY_TYPES.iter().enumerate() {
                let picked = ui
                    .selectable_config(label)
                    .selected(idx == self.prop_type)
                    .build();
                crate::accessibility::record_list_item(ui, label, true);
                if picked {
                    self.prop_type = idx;
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Type", true);
        if self.prop_type != prev_type {
            self.source_index = 0;
            self.item_index = 0;
        }

        let current_drawing = active_drawing_name(state);
        let model_sources: &[GuiDrawingModelSource] = projection
            .map(|p| p.model_sources.as_slice())
            .unwrap_or(&[]);
        let is_param_type = matches!(self.prop_type, 0..=2);

        let sources: Vec<String> = if is_param_type || self.prop_type == 7 {
            if model_sources.is_empty() {
                vec![current_drawing.clone()]
            } else {
                model_sources.iter().map(|m| m.name.clone()).collect()
            }
        } else {
            vec![current_drawing.clone()]
        };
        if self.source_index >= sources.len() {
            self.source_index = 0;
        }
        ui.same_line();
        ui.set_next_item_width(185.0);
        let source_refs: Vec<&str> = sources.iter().map(String::as_str).collect();
        crate::accessibility::combo_simple_string(
            ui,
            "Source",
            &mut self.source_index,
            &source_refs,
            true,
        );

        let (dep_label, items, insert_values) = dependent_items(
            self.prop_type,
            model_sources,
            self.source_index,
            self.precision,
        );
        if self.item_index >= items.len() {
            self.item_index = 0;
        }
        ui.set_next_item_width(195.0);
        let item_refs: Vec<&str> = items.iter().map(String::as_str).collect();
        crate::accessibility::combo_simple_string(
            ui,
            dep_label,
            &mut self.item_index,
            &item_refs,
            true,
        );

        ui.same_line();
        ui.set_next_item_width(68.0);
        crate::accessibility::combo_simple_string(
            ui,
            "Precision",
            &mut self.precision,
            &PRECISIONS,
            true,
        );

        ui.same_line();
        let can_insert = !insert_values.is_empty();
        let disabled = ui.begin_disabled(!can_insert);
        if crate::accessibility::button(ui, "Insert", [0., 0.], can_insert)
            && let Some(snippet) = insert_values.get(self.item_index)
        {
            self.text.push_str(snippet);
            self.runs = sync_runs_with_text(&self.runs, &self.text);
        }
        drop(disabled);
    }

    fn draw_text_area(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.focus_input) {
            ui.set_keyboard_focus_here();
        }
        let mut live_sel: Option<(usize, usize)> = None;
        let changed = crate::widget_abi::input_text_multiline_always(
            ui,
            "##text-note-format-body",
            &mut self.text,
            [496.0, 96.0],
            |data| {
                let start = *data.selection_start_mut();
                let end = *data.selection_end_mut();
                if start != end && start >= 0 && end >= 0 {
                    let text = data.str();
                    let lo_b = (start.min(end) as usize).min(text.len());
                    let hi_b = (start.max(end) as usize).min(text.len());
                    if text.is_char_boundary(lo_b) && text.is_char_boundary(hi_b) {
                        let lo_c = text[..lo_b].chars().count();
                        let hi_c = text[..hi_b].chars().count();
                        live_sel = Some((lo_c, hi_c));
                    }
                }
            },
        );
        crate::accessibility::record_input(ui, "Format Text Body", true);
        if let Some(sel) = live_sel {
            self.last_selection = Some(sel);
        }
        if changed {
            self.runs = sync_runs_with_text(&self.runs, &self.text);
        }
        self.draw_styled_editor_preview(ui);
    }

    fn draw_styled_editor_preview(&self, ui: &Ui) {
        let runs = sync_runs_with_text(&self.runs, &self.text);
        if runs.is_empty() {
            return;
        }
        let origin = ui.cursor_screen_pos();
        let list = ui.get_window_draw_list();
        let mut x = origin[0];
        let y = origin[1];
        let ink = [0.90, 0.92, 0.96, 1.0];
        for run in &runs {
            let size = ui.calc_text_size(&run.text);
            super::overlay::draw_styled_run(
                &list,
                [x, y],
                &run.text,
                size,
                ink,
                run.bold,
                run.italic,
                run.underline,
            );
            x += size[0];
        }
        ui.dummy([(x - origin[0]).max(1.0), ui.text_line_height() + 2.0]);
    }

    fn selection_style_flags(&self) -> (bool, bool, bool) {
        let runs = sync_runs_with_text(&self.runs, &self.text);
        let chars: Vec<(bool, bool, bool)> = runs
            .iter()
            .flat_map(|r| r.text.chars().map(move |_| (r.bold, r.italic, r.underline)))
            .collect();
        if chars.is_empty() {
            return (false, false, false);
        }
        let (lo, hi) = self
            .last_selection
            .filter(|(a, b)| a < b && *b <= chars.len())
            .unwrap_or((0, chars.len()));
        let slice = &chars[lo..hi];
        (
            !slice.is_empty() && slice.iter().all(|c| c.0),
            !slice.is_empty() && slice.iter().all(|c| c.1),
            !slice.is_empty() && slice.iter().all(|c| c.2),
        )
    }

    fn apply_format_toggle(&mut self, bold: bool, italic: bool, underline: bool) {
        let total = self.text.chars().count();
        if total == 0 {
            return;
        }
        let (lo, hi) = self
            .last_selection
            .filter(|(a, b)| a < b && *b <= total)
            .unwrap_or((0, total));
        self.runs =
            apply_style_to_char_range(&self.text, &self.runs, lo, hi, bold, italic, underline);
    }
}

fn style_toggle_button(ui: &Ui, label: &str, active: bool) -> bool {
    let _col =
        active.then(|| ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]));
    crate::accessibility::button(ui, label, [0., 0.], true)
}

fn active_drawing_name(state: &GuiCommandState) -> String {
    state
        .document
        .and_then(|id| state.documents.iter().find(|d| d.id == id))
        .map(|d| d.name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Drawing1.odd".into())
}
