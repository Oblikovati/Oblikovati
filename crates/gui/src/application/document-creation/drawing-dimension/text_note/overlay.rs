// SPDX-License-Identifier: GPL-2.0-only
//! Sheet overlay rendering and pointer hit-testing for Drawing Text Notes.
use super::super::super::drawing_lines::screen_point;
use super::super::super::drawing_sheet_hit_test::screen_to_sheet_mm;
use super::super::draw_primitives::draw_grip;
use super::tool::{TextNoteStage, TextNoteTool};
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument,
    GuiDrawingTextNoteDefinition as DrawingTextNoteDefinition,
    GuiDrawingTextStyleRun as DrawingTextStyleRun,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, Ui};

const NOTE_INK: [f32; 4] = [0.10, 0.12, 0.16, 1.0];
const NOTE_HIGHLIGHT: [f32; 4] = [0.12, 0.48, 0.88, 1.0];
const GRIP_COLOR: [f32; 4] = [0.16, 0.72, 0.30, 1.0];

/// Render placed text notes, live Format Text preview, selection highlight, and corner grips.
pub(crate) fn draw_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &TextNoteTool,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let active_sheet = drawing.active_sheet();
    let editing_name = match &tool.stage {
        TextNoteStage::EditingExisting { original } => Some(original.name.as_str()),
        _ => None,
    };

    for note in drawing.text_notes_on_sheet(active_sheet) {
        let mut display = note.clone();
        let mut highlighted = tool.selected_note.as_deref() == Some(note.name.as_str());
        if editing_name == Some(note.name.as_str()) {
            let draft = tool.format_text.current_draft();
            display.text = draft.text;
            display.runs = draft.runs;
            display.alignment = draft.alignment;
            highlighted = true;
        }
        draw_text_note(
            ui,
            list,
            drawing,
            active_sheet,
            &display,
            highlighted,
            [minimum, maximum],
            dimensions,
        );
    }

    if let TextNoteStage::EditingNew { position_mm } = tool.stage {
        let draft = tool.format_text.current_draft();
        let mut preview = DrawingTextNoteDefinition::new("", position_mm, draft.text);
        preview.runs = draft.runs;
        preview.alignment = draft.alignment;
        draw_text_note(
            ui,
            list,
            drawing,
            active_sheet,
            &preview,
            true,
            [minimum, maximum],
            dimensions,
        );
    }
}

/// Handle sheet clicks for Text placement and placed-note selection/context menu.
pub(crate) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    (pointer, minimum, maximum, dimensions): ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    tool: &mut TextNoteTool,
    _actions: &mut Vec<GuiShellAction>,
) -> bool {
    let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
    tool.hover_sheet_mm = Some(sheet_mm);

    match tool.stage {
        TextNoteStage::SelectLocation => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(doc_id) = state.document
            {
                tool.open_new_at(doc_id, sheet_mm);
            }
            true
        }
        TextNoteStage::EditingNew { .. } | TextNoteStage::EditingExisting { .. } => true,
        TextNoteStage::Idle => {
            let Some(note_name) =
                hit_test_placed_note(ui, pointer, drawing, [minimum, maximum], dimensions)
            else {
                return false;
            };
            let Some(doc_id) = state.document else {
                return false;
            };
            if ui.is_mouse_double_clicked(MouseButton::Left) {
                if let Some(note) = drawing
                    .text_notes_on_sheet(drawing.active_sheet())
                    .into_iter()
                    .find(|n| n.name == note_name)
                    .cloned()
                {
                    tool.open_edit_existing(doc_id, note);
                    return true;
                }
            } else if ui.is_mouse_clicked(MouseButton::Left) {
                tool.document = Some(doc_id);
                tool.selected_note = Some(note_name);
                tool.redraw_frames = 2;
                return true;
            } else if ui.is_mouse_released(MouseButton::Right) {
                tool.document = Some(doc_id);
                tool.pending_placed_menu = Some(note_name);
                tool.redraw_frames = 3;
                return true;
            }
            false
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text_note(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    sheet: usize,
    note: &DrawingTextNoteDefinition,
    highlighted: bool,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let origin = screen_point(note.position_mm, minimum, maximum, dimensions);
    let runs = note.resolved_runs(drawing, sheet);
    let color = if highlighted {
        NOTE_HIGHLIGHT
    } else {
        NOTE_INK
    };
    let [box_min, box_max] = note_screen_bounds(ui, origin, &runs, note.rotation_deg);

    if highlighted {
        list.add_rect(box_min, box_max, [0.12, 0.48, 0.88, 0.14])
            .filled(true)
            .build();
        list.add_rect(box_min, box_max, NOTE_HIGHLIGHT)
            .thickness(1.2)
            .build();
    }

    if note.rotation_deg == 90 {
        draw_vertical_downward(ui, list, origin, &runs, color);
    } else {
        draw_horizontal_runs(ui, list, origin, &runs, color);
    }

    if highlighted {
        for corner in [
            box_min,
            [box_max[0], box_min[1]],
            box_max,
            [box_min[0], box_max[1]],
        ] {
            draw_grip(list, corner, GRIP_COLOR);
        }
    }
}

fn draw_horizontal_runs(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    origin: [f32; 2],
    runs: &[DrawingTextStyleRun],
    color: [f32; 4],
) {
    let mut x = origin[0];
    let y = origin[1];
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let size = ui.calc_text_size(&run.text);
        draw_styled_run(
            list,
            [x, y],
            &run.text,
            size,
            color,
            run.bold,
            run.italic,
            run.underline,
        );
        x += size[0];
    }
}

fn draw_vertical_downward(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    origin: [f32; 2],
    runs: &[DrawingTextStyleRun],
    color: [f32; 4],
) {
    let step = (ui.text_line_height() * 0.85).max(11.0);
    let mut y = origin[1];
    let mut buf = [0u8; 4];
    for run in runs {
        for ch in run.text.chars() {
            let s: &str = ch.encode_utf8(&mut buf);
            let size = ui.calc_text_size(s);
            draw_styled_run(
                list,
                [origin[0], y],
                s,
                size,
                color,
                run.bold,
                run.italic,
                run.underline,
            );
            y += step;
        }
    }
}

fn note_screen_bounds(
    ui: &Ui,
    origin: [f32; 2],
    runs: &[DrawingTextStyleRun],
    rotation_deg: i32,
) -> [[f32; 2]; 2] {
    let line_h = ui.text_line_height().max(14.0);
    if rotation_deg == 90 {
        let count: usize = runs.iter().map(|r| r.text.chars().count()).sum();
        let step = (line_h * 0.85).max(11.0);
        let h = (count.max(1) as f32) * step;
        let w = line_h.max(16.0);
        return [
            [origin[0] - 4.0, origin[1] - 4.0],
            [origin[0] + w + 4.0, origin[1] + h + 4.0],
        ];
    }
    let total_w: f32 = runs
        .iter()
        .filter(|r| !r.text.is_empty())
        .map(|r| ui.calc_text_size(&r.text)[0])
        .sum::<f32>()
        .max(24.0);
    [
        [origin[0] - 4.0, origin[1] - 4.0],
        [origin[0] + total_w + 4.0, origin[1] + line_h + 4.0],
    ]
}

fn hit_test_placed_note(
    ui: &Ui,
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let active_sheet = drawing.active_sheet();
    for note in drawing.text_notes_on_sheet(active_sheet) {
        let origin = screen_point(note.position_mm, minimum, maximum, dimensions);
        let runs = note.resolved_runs(drawing, active_sheet);
        let [bmin, bmax] = note_screen_bounds(ui, origin, &runs, note.rotation_deg);
        if pointer[0] >= bmin[0] - 8.0
            && pointer[0] <= bmax[0] + 8.0
            && pointer[1] >= bmin[1] - 8.0
            && pointer[1] <= bmax[1] + 8.0
        {
            return Some(note.name.clone());
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_styled_run(
    list: &imgui::DrawListMut<'_>,
    pos: [f32; 2],
    text: &str,
    size: [f32; 2],
    color: [f32; 4],
    bold: bool,
    italic: bool,
    underline: bool,
) {
    if text.is_empty() {
        return;
    }
    let draw_pos = if italic { [pos[0] + 1.5, pos[1]] } else { pos };
    list.add_text(draw_pos, color, text);
    if bold {
        list.add_text([draw_pos[0] + 1.0, draw_pos[1]], color, text);
    }
    if italic {
        let y = pos[1] + size[1] - 1.0;
        list.add_line(
            [pos[0] + 2.0, y],
            [pos[0] + size[0] + 1.0, y],
            [color[0], color[1], color[2], 0.35],
        )
        .thickness(0.8)
        .build();
    }
    if underline {
        let y = pos[1] + size[1] + 1.0;
        list.add_line([pos[0], y], [pos[0] + size[0], y], color)
            .thickness(1.0)
            .build();
    }
}
