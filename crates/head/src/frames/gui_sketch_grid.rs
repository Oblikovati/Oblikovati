// SPDX-License-Identifier: GPL-2.0-only
//! Project active-sketch grid lines into framebuffer pixels according to options and document settings.
use super::HeadWindow;
use oblikovati_gui::{GuiCommandState, GuiSketchGrid};

const MAX_MINOR_LINES_PER_SIDE: i64 = 50;
const MAJOR_CELLS_PER_SIDE: i64 = 12;

/// Project minor and major grid lines on the active sketch plane when Grid lines is enabled.
/// Example: `commands.sketch_grid = projected_sketch_grid(window, &commands);`.
pub(super) fn projected_sketch_grid(
    window: &dyn HeadWindow,
    commands: &GuiCommandState,
) -> GuiSketchGrid {
    let Some(options) = commands
        .sketch_options
        .as_ref()
        .filter(|options| options.grid_visible)
    else {
        return GuiSketchGrid::default();
    };
    let Some(plane) = commands.active_sketch_plane else {
        return GuiSketchGrid::default();
    };
    let (step_x, step_y, major_every) = grid_parameters(options, commands);
    if !step_x.is_finite() || step_x <= 0. || !step_y.is_finite() || step_y <= 0. {
        return GuiSketchGrid::default();
    }
    let major_step_x = step_x * major_every as f64;
    let major_step_y = step_y * major_every as f64;
    let half_x = major_step_x * MAJOR_CELLS_PER_SIDE as f64;
    let half_y = major_step_y * MAJOR_CELLS_PER_SIDE as f64;
    let mut major_points = Vec::new();
    for index in -MAJOR_CELLS_PER_SIDE..=MAJOR_CELLS_PER_SIDE {
        let x = major_step_x * index as f64;
        major_points.push([x, -half_y]);
        major_points.push([x, half_y]);
        let y = major_step_y * index as f64;
        major_points.push([-half_x, y]);
        major_points.push([half_x, y]);
    }
    let mut minor_points = Vec::new();
    if options.minor_grid_visible {
        let minor_per_side = (major_every * MAJOR_CELLS_PER_SIDE).min(MAX_MINOR_LINES_PER_SIDE);
        for index in -minor_per_side..=minor_per_side {
            if index % major_every == 0 {
                continue;
            }
            let x = step_x * index as f64;
            minor_points.push([x, -half_y]);
            minor_points.push([x, half_y]);
            let y = step_y * index as f64;
            minor_points.push([-half_x, y]);
            minor_points.push([half_x, y]);
        }
    }
    GuiSketchGrid {
        minor: project_segments(window, plane, &minor_points),
        major: project_segments(window, plane, &major_points),
    }
}

fn grid_parameters(
    options: &oblikovati_model::application_options::SketchApplicationOptions,
    commands: &GuiCommandState,
) -> (f64, f64, i64) {
    if let Some(settings) = commands.document_sketch_settings.as_ref() {
        let snaps = settings.snaps_per_minor_grid.max(1) as f64;
        let step_x = if settings.x_snap_spacing.is_finite() && settings.x_snap_spacing > 0. {
            settings.x_snap_spacing * snaps
        } else {
            options.grid_spacing_cm
        };
        let step_y = if settings.y_snap_spacing.is_finite() && settings.y_snap_spacing > 0. {
            settings.y_snap_spacing * snaps
        } else {
            options.grid_spacing_cm
        };
        let major_every = settings.minor_lines_per_major_grid_line.max(1);
        return (step_x, step_y, major_every);
    }
    (
        options.grid_spacing_cm,
        options.grid_spacing_cm,
        options.grid_major_every.max(1),
    )
}

fn project_segments(
    window: &dyn HeadWindow,
    plane: oblikovati_model::sketch::SketchPlane,
    endpoints: &[[f64; 2]],
) -> Vec<[[i32; 2]; 2]> {
    if endpoints.is_empty() {
        return Vec::new();
    }
    let Ok(pixels) = window.sketch_pixels(plane, endpoints) else {
        return Vec::new();
    };
    pixels.as_chunks::<2>().0.to_vec()
}

pub(super) fn project_sketch_doctor_highlight(
    window: &dyn HeadWindow,
    commands: &mut oblikovati_gui::GuiCommandState,
) {
    let Some(plane) = commands.active_sketch_plane else {
        return;
    };
    let Some(highlight) = commands.sketch_doctor.highlight.as_mut() else {
        return;
    };
    highlight.screen_polylines = highlight
        .sketch_polylines
        .iter()
        .filter_map(|poly| window.sketch_pixels(plane, poly).ok())
        .collect();
    highlight.screen_crossings = if highlight.sketch_crossings.is_empty() {
        Vec::new()
    } else {
        window
            .sketch_pixels(plane, &highlight.sketch_crossings)
            .unwrap_or_default()
    };
}
