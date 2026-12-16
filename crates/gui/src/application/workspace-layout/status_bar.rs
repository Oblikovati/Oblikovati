// SPDX-License-Identifier: GPL-2.0-only
//! The bottom status line: the current prompt, and how much an edited sketch still needs.
use crate::GuiFrameRequest;
use imgui::{StyleColor, Ui, WindowFlags};
use oblikovati_api::types::{TOKEN_CHROME_WINDOW_BG, TOKEN_DIMENSION_DRIVEN};

pub(crate) const STATUS_BAR_HEIGHT: f32 = 24.;
const STATUS_LEFT_INSET: f32 = 10.;
const STATUS_RIGHT_INSET: f32 = 12.;
const DOT_RADIUS: f32 = 3.;
const CELL_GAP: f32 = 9.;

/// Draw the status line across the window's foot; example: `Ready` and `4 dimensions needed`.
pub(crate) fn status_bar(
    ui: &Ui,
    request: &GuiFrameRequest,
    home: bool,
    alias: Option<&str>,
    tool_prompt: Option<&str>,
    update_badge: Option<&str>,
) -> bool {
    let mut badge_clicked = false;
    let [width, height] = ui.io().display_size;
    let _colors = request.commands.theme.as_ref().map(|theme| {
        let palette = theme.palette();
        [
            (StyleColor::WindowBg, TOKEN_CHROME_WINDOW_BG),
            (StyleColor::Text, TOKEN_DIMENSION_DRIVEN),
        ]
        .map(|(style, token)| {
            let color = &palette[&token];
            crate::widget_abi::push_style_color(ui, style, [color.r, color.g, color.b, color.a])
        })
    });
    // The status line is shorter than ImGui's default minimum window height (#4141).
    let _minimum = crate::widget_abi::window_min_size(ui, [1., 1.]);
    crate::widget_abi::window_geometry(
        ui,
        [0., height - STATUS_BAR_HEIGHT],
        [width, STATUS_BAR_HEIGHT],
        imgui::Condition::Always,
    );
    ui.window("##status-bar")
        .flags(status_flags(update_badge.is_some()))
        .build(|| {
            let copy_prompt = request
                .commands
                .copy_components
                .as_ref()
                .filter(|copy| copy.stage == crate::GuiCopyComponentsStage::Placing)
                .map(|_| "Place components");
            let spatial_prompt = request
                .commands
                .spatial_line
                .as_ref()
                .and_then(|line| line.status_prompt.as_deref())
                .or_else(|| request.commands.active_spatial_sketch.map(|_| "Ready"));
            let prompt = if home {
                command_status(request.status.as_deref(), None)
            } else {
                command_status(
                    copy_prompt
                        .or(spatial_prompt)
                        .or(tool_prompt)
                        .or(request.commands.work_axis_prompt.as_deref())
                        .or(request.status.as_deref()),
                    alias,
                )
            };
            let origin = ui.window_pos();
            let y = ((STATUS_BAR_HEIGHT - ui.current_font_size()) * 0.5).floor();
            crate::widget_abi::filled_circle(
                ui,
                [
                    origin[0] + STATUS_LEFT_INSET + DOT_RADIUS,
                    origin[1] + STATUS_BAR_HEIGHT / 2.,
                ],
                DOT_RADIUS,
                ui.style_color(StyleColor::NavHighlight),
            );
            let prompt_x = STATUS_LEFT_INSET + 2. * DOT_RADIUS + 7.;
            crate::widget_abi::cursor_position(ui, [prompt_x, y]);
            ui.text(&prompt);
            crate::accessibility::record_current_window(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                &prompt,
            );
            let mut prompt_right = prompt_x + ui.calc_text_size(&prompt)[0] + CELL_GAP;
            if let Some(badge) = update_badge {
                crate::widget_abi::cursor_position(ui, [prompt_right, 2.]);
                badge_clicked = ui.small_button(format!("{badge}##status-update-badge"));
                crate::accessibility::record_last_item(
                    ui,
                    crate::GuiAccessibleRole::Button,
                    badge,
                    true,
                );
                prompt_right += ui.calc_text_size(badge)[0] + 18. + CELL_GAP;
            }
            if !home {
                telemetry(ui, &request.commands, width, prompt_right);
            }
        });
    badge_clicked
}
fn telemetry(ui: &Ui, commands: &crate::GuiCommandState, width: f32, prompt_right: f32) {
    let _numeric = crate::ui_scale::mono_micro_font(ui);
    let units = commands.document_units.as_ref();
    let coordinates = commands
        .viewport_coordinates
        .zip(units)
        .map(|([x, y], units)| {
            let precision = units.length_display_precision.clamp(0, 6) as usize;
            format!("X {x:.precision$}  Y {y:.precision$}")
        });
    let zoom = commands
        .viewport_zoom_percent
        .map(|percent| format!("{percent}%"));
    let selection_or_constraint = commands.dimensions_needed.map_or_else(
        || {
            selected_entities_text(
                commands.selected_face_appearances.len(),
                commands.selected_edge_count,
            )
        },
        |needed| Some(dimensions_needed_text(needed)),
    );
    let dof = commands
        .dimensions_needed
        .map(|needed| format!("DOF {needed}"));
    let snap_control = commands
        .active_sketch_plane
        .and(commands.sketch_options.as_ref())
        .map(|options| ("Snap to Grid", options.snap_to_grid));
    let cells = [
        (coordinates.as_deref(), CellTone::Normal),
        (dof.as_deref(), CellTone::Normal),
        (
            selection_or_constraint.as_deref(),
            if commands.dimensions_needed == Some(0) {
                CellTone::Success
            } else {
                CellTone::Normal
            },
        ),
        (
            snap_control.map(|(label, _)| label),
            if snap_control.is_some_and(|(_, active)| active) {
                CellTone::Highlighted
            } else {
                CellTone::Normal
            },
        ),
        (
            units.map(|units| units.length_unit.as_str()),
            CellTone::Normal,
        ),
        (zoom.as_deref(), CellTone::Normal),
    ];
    draw_telemetry(ui, cells, width - STATUS_RIGHT_INSET, prompt_right);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellTone {
    Normal,
    Success,
    Highlighted,
}

fn draw_telemetry(
    ui: &Ui,
    cells: [(Option<&str>, CellTone); 6],
    trailing_edge: f32,
    prompt_right: f32,
) {
    let mut right = trailing_edge;
    let y = ((STATUS_BAR_HEIGHT - ui.current_font_size()) * 0.5).floor();
    let [win_x, win_y] = ui.window_pos();
    for (cell, tone) in cells.into_iter().rev() {
        let Some(cell) = cell else { continue };
        let text_width = ui.calc_text_size(cell)[0];
        let left = right - text_width;
        if left < prompt_right {
            continue;
        }
        if right < trailing_edge {
            telemetry_separator(ui, right + CELL_GAP);
        }
        if tone == CellTone::Highlighted {
            let accent = ui.style_color(StyleColor::NavHighlight);
            ui.get_window_draw_list()
                .add_rect(
                    [win_x + left - 5., win_y + 2.],
                    [win_x + right + 5., win_y + STATUS_BAR_HEIGHT - 2.],
                    [accent[0], accent[1], accent[2], 0.35],
                )
                .filled(true)
                .rounding(3.)
                .build();
        }
        crate::widget_abi::cursor_position(ui, [left, y]);
        let _color = match tone {
            CellTone::Normal => None,
            CellTone::Success => Some(crate::widget_abi::push_style_color(
                ui,
                StyleColor::Text,
                constraint_success_color(ui),
            )),
            CellTone::Highlighted => Some(crate::widget_abi::push_style_color(
                ui,
                StyleColor::Text,
                ui.style_color(StyleColor::NavHighlight),
            )),
        };
        ui.text(cell);
        right = left - 2. * CELL_GAP;
    }
}

fn telemetry_separator(ui: &Ui, offset: f32) {
    let [left, top] = ui.window_pos();
    let x = left + offset;
    crate::widget_abi::line(
        ui,
        [x, top + 5.],
        [x, top + STATUS_BAR_HEIGHT - 5.],
        ui.style_color(StyleColor::Border),
    );
}

fn constraint_success_color(ui: &Ui) -> [f32; 4] {
    let [r, g, b, _] = ui.style_color(StyleColor::WindowBg);
    let surface = r.max(g).max(b);
    crate::theme::hex_rgb(if surface < 0.01 {
        0x4ade80
    } else if surface > 0.5 {
        0x16a34a
    } else {
        0x22c55e
    })
}

fn selected_entities_text(faces: usize, edges: usize) -> Option<String> {
    let face_text = selection_count_text(faces, "Face", "Faces");
    let edge_text = selection_count_text(edges, "Edge", "Edges");
    match (face_text, edge_text) {
        (Some(faces), Some(edges)) => Some(format!("{faces}, {edges}")),
        (Some(text), None) | (None, Some(text)) => Some(text),
        (None, None) => None,
    }
}
fn selection_count_text(count: usize, singular: &str, plural: &str) -> Option<String> {
    match count {
        0 => None,
        1 => Some(format!("1 {singular}")),
        count => Some(format!("{count} {plural}")),
    }
}
fn command_status<'a>(prompt: Option<&'a str>, alias: Option<&str>) -> std::borrow::Cow<'a, str> {
    match alias {
        Some(text) => format!("Command alias input: {text}").into(),
        None => prompt.unwrap_or("Ready").into(),
    }
}
fn status_flags(interactive: bool) -> WindowFlags {
    let base = WindowFlags::NO_DECORATION
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV;
    if interactive {
        base
    } else {
        // It only reads: the pointer passes through to the view beneath its edge.
        base | WindowFlags::NO_INPUTS
    }
}
/// A count of free directions reads as the dimensions it would take to remove them.
pub(crate) fn dimensions_needed_text(needed: usize) -> String {
    match needed {
        0 => "Fully Constrained".into(),
        1 => "1 dimension needed".into(),
        count => format!("{count} dimensions needed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_selection_status_reports_count() {
        assert_eq!(selected_entities_text(0, 0), None);
        assert_eq!(selected_entities_text(0, 1).as_deref(), Some("1 Edge"));
        assert_eq!(selected_entities_text(0, 2).as_deref(), Some("2 Edges"));
        assert_eq!(selected_entities_text(1, 0).as_deref(), Some("1 Face"));
        assert_eq!(
            selected_entities_text(2, 1).as_deref(),
            Some("2 Faces, 1 Edge")
        );
    }
    #[test]
    fn status_feedback_reads_the_existing_alias_before_the_tool_prompt() {
        assert_eq!(
            command_status(Some("Select first axis point"), Some("8")),
            "Command alias input: 8"
        );
        assert_eq!(
            command_status(Some("Select first axis point"), None),
            "Select first axis point"
        );
        assert_eq!(command_status(None, None), "Ready");
    }
    #[test]
    fn the_count_reads_as_dimensions_with_a_named_finished_state() {
        assert_eq!(dimensions_needed_text(0), "Fully Constrained");
        assert_eq!(dimensions_needed_text(1), "1 dimension needed");
        assert_eq!(dimensions_needed_text(215), "215 dimensions needed");
    }
}
