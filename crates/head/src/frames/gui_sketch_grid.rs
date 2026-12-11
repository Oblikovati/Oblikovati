// SPDX-License-Identifier: GPL-2.0-only
//! Project active-sketch grid lines into framebuffer pixels according to options and document settings.
use super::HeadWindow;
use oblikovati_gui::{GuiCommandState, GuiSketchGrid};
use std::cell::RefCell;

const MAX_MINOR_LINES_PER_SIDE: i64 = 50;
const MAJOR_CELLS_PER_SIDE: i64 = 12;

struct GridCacheKey {
    camera_bits: [u64; 10],
    perspective: bool,
    plane: oblikovati_model::sketch::SketchPlane,
    origin_px: [i32; 2],
    step_px: [i32; 2],
    step_x: u64,
    step_y: u64,
    major_every: i64,
    minor_visible: bool,
}

impl GridCacheKey {
    fn matches(&self, other: &Self) -> bool {
        self.camera_bits == other.camera_bits
            && self.perspective == other.perspective
            && self.plane.same_recipe(other.plane)
            && self.origin_px == other.origin_px
            && self.step_px == other.step_px
            && self.step_x == other.step_x
            && self.step_y == other.step_y
            && self.major_every == other.major_every
            && self.minor_visible == other.minor_visible
    }
}

thread_local! {
    static GRID_CACHE: RefCell<Option<(GridCacheKey, GuiSketchGrid)>> = const { RefCell::new(None) };
}

fn cache_key(
    window: &dyn HeadWindow,
    plane: oblikovati_model::sketch::SketchPlane,
    step_x: f64,
    step_y: f64,
    major_every: i64,
    minor_visible: bool,
) -> Option<GridCacheKey> {
    let cam = window.view_camera().ok()?;
    let camera_bits = [
        cam.eye[0].to_bits(),
        cam.eye[1].to_bits(),
        cam.eye[2].to_bits(),
        cam.target[0].to_bits(),
        cam.target[1].to_bits(),
        cam.target[2].to_bits(),
        cam.up[0].to_bits(),
        cam.up[1].to_bits(),
        cam.up[2].to_bits(),
        cam.scale.to_bits(),
    ];
    let origin_px = window.sketch_pixel(plane, [0., 0.]).ok()?;
    let step_px = window.sketch_pixel(plane, [step_x, step_y]).ok()?;
    Some(GridCacheKey {
        camera_bits,
        perspective: cam.perspective,
        plane,
        origin_px,
        step_px,
        step_x: step_x.to_bits(),
        step_y: step_y.to_bits(),
        major_every,
        minor_visible,
    })
}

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
    let Some(plane) = commands
        .active_sketch_plane
        .map(crate::native::sketch_plane_from_viewport)
    else {
        return GuiSketchGrid::default();
    };
    let (step_x, step_y, major_every) = grid_parameters(options, commands);
    if !step_x.is_finite() || step_x <= 0. || !step_y.is_finite() || step_y <= 0. {
        return GuiSketchGrid::default();
    }
    let key = cache_key(
        window,
        plane,
        step_x,
        step_y,
        major_every,
        options.minor_grid_visible,
    );
    if let Some(ref key) = key
        && let Some(cached) = GRID_CACHE.with(|cell| {
            cell.borrow()
                .as_ref()
                .filter(|(prev, _)| prev.matches(key))
                .map(|(_, grid)| grid.clone())
        })
    {
        return cached;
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
    let grid = GuiSketchGrid {
        minor: project_segments(window, plane, &minor_points),
        major: project_segments(window, plane, &major_points),
    };
    if let Some(key) = key {
        GRID_CACHE.with(|cell| *cell.borrow_mut() = Some((key, grid.clone())));
    }
    grid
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
    let Some(plane) = commands
        .active_sketch_plane
        .map(crate::native::sketch_plane_from_viewport)
    else {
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
