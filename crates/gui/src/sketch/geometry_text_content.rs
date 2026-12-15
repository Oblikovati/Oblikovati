// SPDX-License-Identifier: GPL-2.0-only
//! Multiline text editor, selection-aware formatting, color swatch, and symbol insertion for Geometry Text.
use super::GuiSketchGeometryTextDraft;
use crate::declarative::view_models::sketch::{
    GuiGeometryTextCharacterRun as GeometryTextCharacterRun, uniform_sketch_text_color,
};
use crate::{
    application::model_browser::color_dialog::{ColorAnswer, ColorDialog, TITLE as COLOR_TITLE},
    widget_abi::MultilineCallbackData,
};
use imgui::{StyleColor, Ui};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchTextRun};
use std::ops::Range;

use super::super::text::text_content::character_ranges::{
    self, TextFaceFlag, revise_runs, selection_has, toggle_face_flag,
};

const EDITOR_SIZE: [f32; 2] = [340.0, 76.0];
const SYMBOLS: [(&str, &str); 4] = [
    ("Degree (°)", "°"),
    ("Plus-Minus (±)", "±"),
    ("Diameter (Ø)", "Ø"),
    ("Squared (²)", "²"),
];

#[derive(Default)]
pub(super) struct GeometryTextContentEditor {
    pub(super) selection: Range<usize>,
    pub(super) cursor: usize,
    restore: Option<Range<usize>>,
    color_dialog: ColorDialog,
    pub(super) pending_insert_family: Option<String>,
}

impl GeometryTextContentEditor {
    pub(super) fn draw(&mut self, ui: &Ui, draft: &mut GuiSketchGeometryTextDraft) -> bool {
        self.keep_valid_selection(&draft.content);
        let style_changed = self.draw_style_bar(ui, draft);
        if self.restore.is_some() {
            ui.set_keyboard_focus_here();
        }
        let before = draft.content.clone();
        let typed = self.draw_multiline(ui, draft);
        if typed && before != draft.content {
            self.sync_runs_after_text_edit(draft, &before);
        }
        style_changed | typed
    }

    fn draw_style_bar(&mut self, ui: &Ui, draft: &mut GuiSketchGeometryTextDraft) -> bool {
        let mut changed = false;
        changed |= self.face_button(ui, draft, TextFaceFlag::Bold, false);
        changed |= self.face_button(ui, draft, TextFaceFlag::Italic, true);
        changed |= self.face_button(ui, draft, TextFaceFlag::Underline, true);
        changed |= self.color_button(ui, draft);
        changed |= self.symbol_button(ui, draft);
        changed
    }

    fn face_button(
        &mut self,
        ui: &Ui,
        draft: &mut GuiSketchGeometryTextDraft,
        flag: TextFaceFlag,
        same_line: bool,
    ) -> bool {
        if same_line {
            ui.same_line();
        }
        let range = self.active_scalar_range(&draft.content);
        let runs = draft.formatting.runs.as_deref().unwrap_or_default();
        let active = range
            .as_ref()
            .is_some_and(|r| selection_has(runs, r.clone(), flag));
        let enabled = range.is_some();
        let _disabled = ui.begin_disabled(!enabled);
        let clicked = crate::widget_abi::toggle_button(ui, flag.label(), [0.0; 2], active);
        let Some(range) = range.filter(|_| enabled && clicked) else {
            return false;
        };
        let edited = toggle_face_flag(runs, range, flag);
        draft.formatting.runs = (!edited.is_empty()).then_some(edited);
        if !self.selection.is_empty() {
            self.restore = Some(self.selection.clone());
        }
        true
    }

    fn color_button(&mut self, ui: &Ui, draft: &mut GuiSketchGeometryTextDraft) -> bool {
        ui.same_line();
        let range = self.active_scalar_range(&draft.content);
        let current = current_rgb(draft);
        let _swatch = current.map(|rgb| {
            let swatch = rgb.map_or_else(
                || [0.55, 0.25, 0.78, 1.0],
                |[r, g, b]| {
                    [
                        f32::from(r) / 255.0,
                        f32::from(g) / 255.0,
                        f32::from(b) / 255.0,
                        1.0,
                    ]
                },
            );
            ui.push_style_color(StyleColor::Button, swatch)
        });
        if ui.button("Color") {
            self.color_dialog.begin_with_color(current.flatten());
            ui.open_popup(COLOR_TITLE);
        }
        let Some(ColorAnswer::Chosen([r, g, b])) = self.color_dialog.panel(ui) else {
            return false;
        };
        let Some(range) = range else {
            return false;
        };
        let color = Color {
            r,
            g,
            b,
            opacity: 1.0,
            source: OVERRIDE_COLOR_SOURCE,
        };
        let runs = draft.formatting.runs.as_deref().unwrap_or_default();
        draft.formatting.runs = Some(revise_runs(runs, range, |run| {
            run.color = Some(Box::new(color.clone()));
        }));
        if !self.selection.is_empty() {
            self.restore = Some(self.selection.clone());
        }
        true
    }

    fn symbol_button(&mut self, ui: &Ui, draft: &mut GuiSketchGeometryTextDraft) -> bool {
        ui.same_line();
        if ui.button("Symbol") {
            ui.open_popup("##geometry-text-symbols");
        }
        let Some(_popup) = ui.begin_popup("##geometry-text-symbols") else {
            return false;
        };
        for (label, glyph) in SYMBOLS {
            if ui.menu_item(label) {
                self.insert_symbol(draft, glyph);
                return true;
            }
        }
        false
    }

    fn insert_symbol(&mut self, draft: &mut GuiSketchGeometryTextDraft, glyph: &str) {
        let range = if self.selection.is_empty() {
            self.cursor..self.cursor
        } else {
            self.selection.clone()
        };
        let start_byte = range.start.min(draft.content.len());
        let end_byte = range.end.min(draft.content.len());
        let before = draft.content.clone();
        let insert_char_start = byte_to_scalar(&draft.content, start_byte);
        draft.content.replace_range(start_byte..end_byte, glyph);
        let new_byte_end = start_byte + glyph.len();
        let insert_char_end = byte_to_scalar(&draft.content, new_byte_end);
        self.cursor = new_byte_end;
        self.selection = new_byte_end..new_byte_end;
        self.restore = Some(new_byte_end..new_byte_end);
        self.sync_runs_after_text_edit(draft, &before);
        if let Some(family) = self.pending_insert_family.clone() {
            set_char_run_family(
                &mut draft.character_runs,
                insert_char_start..insert_char_end,
                family,
            );
        }
    }

    fn draw_multiline(&mut self, ui: &Ui, draft: &mut GuiSketchGeometryTextDraft) -> bool {
        let runs = draft.formatting.runs.as_deref().unwrap_or_default();
        let all = all_scalars(&draft.content);
        let bold = all
            .as_ref()
            .is_some_and(|r| selection_has(runs, r.clone(), TextFaceFlag::Bold));
        let italic = all
            .as_ref()
            .is_some_and(|r| selection_has(runs, r.clone(), TextFaceFlag::Italic));
        let _font =
            crate::ui_scale::sketch_content_font(ui, bold, italic).map(|font| ui.push_font(font));
        let mut on_always = |data: &mut MultilineCallbackData| self.on_callback(data);
        let typed = crate::widget_abi::input_text_multiline_always(
            ui,
            "##GeometryTextContent",
            &mut draft.content,
            EDITOR_SIZE,
            &mut on_always,
        );
        ui.same_line();
        ui.text("Text");
        typed
    }

    fn on_callback(&mut self, data: &mut MultilineCallbackData) {
        if let Some(range) = self
            .restore
            .take()
            .filter(|r| data.str().get(r.clone()).is_some())
            && let (Ok(start), Ok(end)) = (i32::try_from(range.start), i32::try_from(range.end))
        {
            data.set_cursor_pos(range.end);
            *data.selection_start_mut() = start;
            *data.selection_end_mut() = end;
        }
        let len = data.str().len();
        self.cursor = data.cursor_pos().min(len);
        let sel = data.selection();
        self.selection = if !sel.is_empty() {
            sel
        } else {
            self.cursor..self.cursor
        };
    }

    fn keep_valid_selection(&mut self, content: &str) {
        let len = content.len();
        if self.cursor > len || !content.is_char_boundary(self.cursor) {
            self.cursor = len;
        }
        if self.selection.start > len
            || self.selection.end > len
            || self.selection.start > self.selection.end
            || !content.is_char_boundary(self.selection.start)
            || !content.is_char_boundary(self.selection.end)
        {
            self.selection = self.cursor..self.cursor;
        }
    }

    fn sync_runs_after_text_edit(&mut self, draft: &mut GuiSketchGeometryTextDraft, before: &str) {
        let runs = draft.formatting.runs.as_deref().unwrap_or_default();
        if !runs.is_empty() {
            let retained = character_ranges::retain_unchanged_runs(runs, before, &draft.content);
            draft.formatting.runs = (!retained.is_empty()).then_some(retained);
        }
        let new_len = u32::try_from(draft.content.chars().count()).unwrap_or(u32::MAX);
        draft.character_runs.retain_mut(|run| {
            run.start = run.start.min(new_len);
            run.end = run.end.min(new_len);
            run.start < run.end
        });
    }

    pub(super) fn active_scalar_range(&self, content: &str) -> Option<Range<u32>> {
        if content.is_empty() {
            return None;
        }
        if !self.selection.is_empty() {
            let start = byte_to_scalar(content, self.selection.start);
            let end = byte_to_scalar(content, self.selection.end);
            return (start < end).then_some(start..end);
        }
        all_scalars(content)
    }

    pub(super) fn selected_scalar_range(&self, content: &str) -> Option<Range<u32>> {
        if self.selection.is_empty() || content.is_empty() {
            return None;
        }
        let start = byte_to_scalar(content, self.selection.start);
        let end = byte_to_scalar(content, self.selection.end);
        (start < end).then_some(start..end)
    }

    pub(super) fn displayed_family(&self, draft: &GuiSketchGeometryTextDraft) -> String {
        if let Some(range) = self.selected_scalar_range(&draft.content) {
            return uniform_char_family(draft, range).unwrap_or_default();
        }
        if let Some(pending) = &self.pending_insert_family {
            return pending.clone();
        }
        let count = u32::try_from(draft.content.chars().count()).unwrap_or(0);
        if count > 0 {
            let idx = byte_to_scalar(&draft.content, self.cursor).min(count - 1);
            return char_family_at(draft, idx).to_owned();
        }
        draft.family.clone()
    }

    pub(super) fn displayed_height_mm(&self, draft: &GuiSketchGeometryTextDraft) -> String {
        if let Some(range) = self.selected_scalar_range(&draft.content) {
            if let Some(cm) = uniform_char_height_cm(draft, range) {
                return format_mm(cm * 10.0);
            }
            return draft.height_mm.clone();
        }
        let count = u32::try_from(draft.content.chars().count()).unwrap_or(0);
        if count > 0 {
            let idx = byte_to_scalar(&draft.content, self.cursor).min(count - 1);
            let cm = char_height_cm_at(draft, idx);
            return format_mm(cm * 10.0);
        }
        draft.height_mm.clone()
    }

    pub(super) fn apply_family(&mut self, draft: &mut GuiSketchGeometryTextDraft, family: String) {
        if let Some(range) = self.selected_scalar_range(&draft.content) {
            let all = all_scalars(&draft.content);
            if Some(range.clone()) == all {
                draft.family.clone_from(&family);
            }
            set_char_run_family(&mut draft.character_runs, range, family);
            self.pending_insert_family = None;
            self.restore = Some(self.selection.clone());
        } else if draft.content.is_empty() {
            draft.family = family;
            self.pending_insert_family = None;
        } else {
            self.pending_insert_family = Some(family);
        }
    }

    pub(super) fn apply_height_mm(
        &mut self,
        draft: &mut GuiSketchGeometryTextDraft,
        height_mm: String,
    ) {
        let Ok(mm) = height_mm.trim().parse::<f64>() else {
            return;
        };
        if let Some(range) = self.selected_scalar_range(&draft.content) {
            set_char_run_height_cm(&mut draft.character_runs, range, mm / 10.0);
            self.restore = Some(self.selection.clone());
        } else {
            draft.height_mm = height_mm;
        }
    }
}

pub(super) fn current_rgb(draft: &GuiSketchGeometryTextDraft) -> Option<Option<[u8; 3]>> {
    let runs = draft.formatting.runs.as_deref().unwrap_or_default();
    uniform_sketch_text_color(&draft.content, runs)
        .map(|uniform| uniform.map(|color| [color.r, color.g, color.b]))
        .or_else(|| {
            runs.iter()
                .find_map(|r| r.color.as_deref())
                .map(|color| Some([color.r, color.g, color.b]))
        })
}

fn all_scalars(content: &str) -> Option<Range<u32>> {
    let len = u32::try_from(content.chars().count()).ok()?;
    (len > 0).then_some(0..len)
}

fn byte_to_scalar(content: &str, byte_idx: usize) -> u32 {
    let clamped = byte_idx.min(content.len());
    u32::try_from(content[..clamped].chars().count()).unwrap_or(u32::MAX)
}

fn char_family_at(draft: &GuiSketchGeometryTextDraft, idx: u32) -> &str {
    draft
        .character_runs
        .iter()
        .find(|r| r.start <= idx && idx < r.end)
        .and_then(|r| r.family.as_deref())
        .unwrap_or(&draft.family)
}

fn char_height_cm_at(draft: &GuiSketchGeometryTextDraft, idx: u32) -> f64 {
    draft
        .character_runs
        .iter()
        .find(|r| r.start <= idx && idx < r.end)
        .and_then(|r| r.height_cm)
        .unwrap_or_else(|| draft.height_mm.trim().parse::<f64>().unwrap_or(3.05) / 10.0)
}

fn uniform_char_family(draft: &GuiSketchGeometryTextDraft, range: Range<u32>) -> Option<String> {
    let first = char_family_at(draft, range.start);
    for idx in (range.start + 1)..range.end {
        if char_family_at(draft, idx) != first {
            return None;
        }
    }
    Some(first.to_owned())
}

fn uniform_char_height_cm(draft: &GuiSketchGeometryTextDraft, range: Range<u32>) -> Option<f64> {
    let first = char_height_cm_at(draft, range.start);
    for idx in (range.start + 1)..range.end {
        if (char_height_cm_at(draft, idx) - first).abs() > 1e-6 {
            return None;
        }
    }
    Some(first)
}

pub(super) fn set_char_run_family(
    runs: &mut Vec<GeometryTextCharacterRun>,
    range: Range<u32>,
    family: String,
) {
    revise_char_runs(runs, range, |run| run.family = Some(family.clone()));
}

pub(super) fn set_char_run_height_cm(
    runs: &mut Vec<GeometryTextCharacterRun>,
    range: Range<u32>,
    height_cm: f64,
) {
    revise_char_runs(runs, range, |run| run.height_cm = Some(height_cm));
}

fn revise_char_runs(
    runs: &mut Vec<GeometryTextCharacterRun>,
    range: Range<u32>,
    apply: impl Fn(&mut GeometryTextCharacterRun),
) {
    if range.start >= range.end {
        return;
    }
    let mut edges = vec![range.start, range.end];
    for run in runs.iter() {
        edges.push(run.start);
        edges.push(run.end);
    }
    edges.sort_unstable();
    edges.dedup();
    let mut rebuilt = Vec::new();
    for pair in edges.windows(2) {
        let [start, end] = [pair[0], pair[1]];
        let mut cell = runs
            .iter()
            .find(|r| r.start <= start && end <= r.end)
            .cloned()
            .unwrap_or_default();
        cell.start = start;
        cell.end = end;
        if range.start <= start && end <= range.end {
            apply(&mut cell);
        }
        if cell.family.is_some() || cell.height_cm.is_some() {
            rebuilt.push(cell);
        }
    }
    *runs = rebuilt;
}

pub(super) fn format_mm(mm: f64) -> String {
    format!("{mm:.2}")
}

#[allow(dead_code)]
fn _touch(_: &SketchTextRun) {}
