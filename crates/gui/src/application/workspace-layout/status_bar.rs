// SPDX-License-Identifier: GPL-2.0-only
//! The bottom status line: the current prompt, and how much an edited sketch still needs.
use crate::GuiFrameRequest;
use crate::accessible_controls::AccessibleControls;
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
    let [width, height] = ui.io().display_size;
    let _colors = push_status_colors(ui, request.commands.theme.as_ref());
    let _min = crate::widget_abi::window_min_size(ui, [1., 1.]);
    let rect = ([0., height - STATUS_BAR_HEIGHT], [width, STATUS_BAR_HEIGHT]);
    crate::widget_abi::window_geometry(ui, rect.0, rect.1, imgui::Condition::Always);
    let prompt = resolve_status_prompt(request, home, alias, tool_prompt);
    draw_status_window(ui, request, home, (&prompt, update_badge), width)
}

fn draw_status_window(
    ui: &Ui,
    request: &GuiFrameRequest,
    home: bool,
    (prompt, update_badge): (&str, Option<&str>),
    width: f32,
) -> bool {
    let mut clicked = false;
    ui.window("##status-bar")
        .flags(status_flags(update_badge.is_some()))
        .build(|| clicked = draw_status_contents(ui, request, home, (prompt, update_badge), width));
    clicked
}

fn draw_status_contents(
    ui: &Ui,
    request: &GuiFrameRequest,
    home: bool,
    (prompt, update_badge): (&str, Option<&str>),
    width: f32,
) -> bool {
    let mut prompt_right = draw_status_prompt(ui, prompt);
    let clicked = update_badge.is_some_and(|b| draw_update_badge(ui, b, &mut prompt_right));
    if !home {
        telemetry(ui, &request.commands, width, prompt_right);
    }
    clicked
}

fn push_status_colors<'ui>(
    ui: &'ui Ui,
    theme: Option<&crate::GuiThemeState>,
) -> Option<[crate::widget_abi::StyleColorGuard<'ui>; 2]> {
    let palette = theme?.palette();
    Some(
        [
            (StyleColor::WindowBg, TOKEN_CHROME_WINDOW_BG),
            (StyleColor::Text, TOKEN_DIMENSION_DRIVEN),
        ]
        .map(|(style, token)| {
            let c = &palette[&token];
            crate::widget_abi::push_style_color(ui, style, [c.r, c.g, c.b, c.a])
        }),
    )
}

fn resolve_status_prompt<'a>(
    request: &'a GuiFrameRequest,
    home: bool,
    alias: Option<&str>,
    tool_prompt: Option<&'a str>,
) -> std::borrow::Cow<'a, str> {
    if home {
        return command_status(request.status.as_deref(), None);
    }
    let spatial = request.commands.active_spatial_sketch.map(|_| "Ready");
    command_status(spatial.or(tool_prompt).or(request.status.as_deref()), alias)
}

fn draw_status_prompt(ui: &Ui, prompt: &str) -> f32 {
    let origin = ui.window_pos();
    let y = ((STATUS_BAR_HEIGHT - ui.current_font_size()) * 0.5).floor();
    let dot = [
        origin[0] + STATUS_LEFT_INSET + DOT_RADIUS,
        origin[1] + STATUS_BAR_HEIGHT / 2.,
    ];
    crate::widget_abi::filled_circle(
        ui,
        dot,
        DOT_RADIUS,
        ui.style_color(StyleColor::NavHighlight),
    );
    let prompt_x = STATUS_LEFT_INSET + 2. * DOT_RADIUS + 7.;
    crate::widget_abi::cursor_position(ui, [prompt_x, y]);
    ui.plain_text(prompt);
    crate::accessibility::record_current_window(ui, crate::GuiAccessibleRole::StatusBar, prompt);
    prompt_x + ui.calc_text_size(prompt)[0] + CELL_GAP
}

fn draw_update_badge(ui: &Ui, badge: &str, prompt_right: &mut f32) -> bool {
    crate::widget_abi::cursor_position(ui, [*prompt_right, 2.]);
    let clicked = ui.small_push_button(format!("{badge}##status-update-badge"));
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, badge, true);
    *prompt_right += ui.calc_text_size(badge)[0] + 18. + CELL_GAP;
    clicked
}

fn telemetry(ui: &Ui, commands: &crate::GuiCommandState, width: f32, prompt_right: f32) {
    let _numeric = crate::ui_scale::mono_micro_font(ui);
    let units = commands.document_units.as_ref();
    let coords = format_coordinates(commands.viewport_coordinates, units);
    let zoom = commands.viewport_zoom_percent.map(|p| format!("{p}%"));
    let sel = format_selection_or_constraints(commands);
    let dof = commands.dimensions_needed.map(|n| format!("DOF {n}"));
    let cells = build_telemetry_cells(
        commands,
        [
            commands.sketch_sizes.as_deref(),
            coords.as_deref(),
            dof.as_deref(),
            sel.as_deref(),
            zoom.as_deref(),
        ],
    );
    draw_telemetry(ui, cells, width - STATUS_RIGHT_INSET, prompt_right);
}

fn build_telemetry_cells<'a>(
    commands: &'a crate::GuiCommandState,
    [sizes, coords, dof, sel, zoom]: [Option<&'a str>; 5],
) -> [(Option<&'a str>, CellTone); 7] {
    let sel_tone = tone_if(commands.dimensions_needed == Some(0), CellTone::Success);
    let unit = commands
        .document_units
        .as_ref()
        .map(|u| u.length_unit.as_str());
    [
        (sizes, CellTone::Normal),
        (coords, CellTone::Normal),
        (dof, CellTone::Normal),
        (sel, sel_tone),
        snap_telemetry_cell(commands),
        (unit, CellTone::Normal),
        (zoom, CellTone::Normal),
    ]
}

fn snap_telemetry_cell(commands: &crate::GuiCommandState) -> (Option<&'static str>, CellTone) {
    let snap = commands
        .active_sketch_plane
        .and(commands.sketch_options.as_ref());
    let tone = tone_if(snap.is_some_and(|o| o.snap_to_grid), CellTone::Highlighted);
    (snap.map(|_| "Snap to Grid"), tone)
}

fn tone_if(active: bool, tone: CellTone) -> CellTone {
    if active { tone } else { CellTone::Normal }
}

fn format_coordinates(
    coords: Option<[f64; 2]>,
    units: Option<&oblikovati_api::wire::DocumentUnitsInfo>,
) -> Option<String> {
    let ([x, y], units) = coords.zip(units)?;
    let precision = units.length_display_precision.clamp(0, 6) as usize;
    Some(format!("X {x:.precision$}  Y {y:.precision$}"))
}

fn format_selection_or_constraints(commands: &crate::GuiCommandState) -> Option<String> {
    commands.dimensions_needed.map_or_else(
        || selected_entities_text(commands.selected_face_count, commands.selected_edge_count),
        |needed| Some(dimensions_needed_text(needed)),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellTone {
    Normal,
    Success,
    Highlighted,
}

fn draw_telemetry(ui: &Ui, cells: [(Option<&str>, CellTone); 7], trailing: f32, prompt_right: f32) {
    let mut right = trailing;
    let y = ((STATUS_BAR_HEIGHT - ui.current_font_size()) * 0.5).floor();
    for (cell, tone) in cells.into_iter().rev() {
        let Some(cell) = cell else { continue };
        let left = right - ui.calc_text_size(cell)[0];
        if left < prompt_right {
            continue;
        }
        if right < trailing {
            telemetry_separator(ui, right + CELL_GAP);
        }
        draw_telemetry_cell(ui, cell, tone, (left, right, y));
        right = left - 2. * CELL_GAP;
    }
}

fn draw_telemetry_cell(ui: &Ui, cell: &str, tone: CellTone, (left, right, y): (f32, f32, f32)) {
    if tone == CellTone::Highlighted {
        let [wx, wy] = ui.window_pos();
        let a = ui.style_color(StyleColor::NavHighlight);
        let bg = [a[0], a[1], a[2], 0.35];
        ui.get_window_draw_list()
            .add_rect(
                [wx + left - 5., wy + 2.],
                [wx + right + 5., wy + STATUS_BAR_HEIGHT - 2.],
                bg,
            )
            .filled(true)
            .rounding(3.)
            .build();
    }
    crate::widget_abi::cursor_position(ui, [left, y]);
    let _color = push_cell_tone(ui, tone);
    ui.plain_text(cell);
}

fn push_cell_tone(ui: &Ui, tone: CellTone) -> Option<crate::widget_abi::StyleColorGuard<'_>> {
    let color = match tone {
        CellTone::Normal => return None,
        CellTone::Success => constraint_success_color(ui),
        CellTone::Highlighted => ui.style_color(StyleColor::NavHighlight),
    };
    Some(crate::widget_abi::push_style_color(
        ui,
        StyleColor::Text,
        color,
    ))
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
