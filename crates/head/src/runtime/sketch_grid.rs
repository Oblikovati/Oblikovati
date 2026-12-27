// SPDX-License-Identifier: GPL-2.0-only

//! Grid and axes of the open sketch as window lines (#4308).

use super::DesktopRuntime;
use oblikovati_api::types::SketchSettings;
use oblikovati_command_core::SketchApplicationOptions;
use oblikovati_gui::{GuiCommandState, GuiSketchGrid};
use oblikovati_viewport::{ViewportCamera, ViewportPlaneFrame};
use oblikovati_workspace::DocumentFiles;

/// The grid shows this many major cells on each side of the origin.
const MAJOR_CELLS_PER_SIDE: i64 = 12;
/// More minor lines than this on each side make the view gray.
const MAX_MINOR_LINES_PER_SIDE: i64 = 50;
/// The length of an axis on each side of the origin, in grid steps.
const AXIS_STEPS_PER_SIDE: f64 = 20.0;

type Segment = [[f64; 2]; 2];
type PixelSegment = [[i32; 2]; 2];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Put the grid, the axes, and the plane of the open sketch into the state of this frame.
    pub(super) fn apply_sketch_grid(&self, commands: &mut GuiCommandState) {
        let options = self.workspace.sketch_options().clone();
        if let Some(plane) = self.known_sketch_plane() {
            let extent = self.frame.pick.extent.unwrap_or_default();
            let screen = SketchScreen {
                camera: self.current_camera,
                plane,
                extent,
            };
            let grid = GridSteps::of(&options, commands.document_sketch_settings.as_ref());
            commands.active_sketch_plane = Some(plane);
            commands.sketch_axes = screen.lines(&axis_segments(&options));
            commands.sketch_grid = GuiSketchGrid {
                minor: screen.lines(&grid.minor_segments(&options)),
                major: screen.lines(&grid.major_segments(&options)),
            };
        }
        commands.sketch_options = Some(options);
    }
}

/// The view through which the user sees the sketch plane.
struct SketchScreen {
    camera: ViewportCamera,
    plane: ViewportPlaneFrame,
    extent: [u32; 2],
}

impl SketchScreen {
    /// A line with an end that the view cannot show is left out.
    fn lines(&self, segments: &[Segment]) -> Vec<PixelSegment> {
        let ends = segments.iter();
        ends.filter_map(|[start, end]| Some([self.pixel(*start)?, self.pixel(*end)?]))
            .collect()
    }

    fn pixel(&self, point: [f64; 2]) -> Option<[i32; 2]> {
        let model = self.plane.to_model(point).ok()?;
        self.camera.model_pixel(model, self.extent).ok().flatten()
    }
}

fn axis_segments(options: &SketchApplicationOptions) -> Vec<Segment> {
    if !options.axes_visible {
        return Vec::new();
    }
    let half = options.grid_spacing_cm * AXIS_STEPS_PER_SIDE;
    vec![[[-half, 0.0], [half, 0.0]], [[0.0, -half], [0.0, half]]]
}

/// Distances between the grid lines in centimeters, and the minor lines for each major line.
struct GridSteps {
    minor: [f64; 2],
    major_every: i64,
}

impl GridSteps {
    /// The document sets the grid; a spacing that is not positive uses the application option.
    fn of(options: &SketchApplicationOptions, document: Option<&SketchSettings>) -> Self {
        let Some(settings) = document else {
            return Self {
                minor: [options.grid_spacing_cm; 2],
                major_every: options.grid_major_every.max(1),
            };
        };
        let snaps = settings.snaps_per_minor_grid.max(1) as f64;
        let fallback = options.grid_spacing_cm;
        Self {
            minor: [
                valid_grid_step(settings.x_snap_spacing, snaps, fallback),
                valid_grid_step(settings.y_snap_spacing, snaps, fallback),
            ],
            major_every: settings.minor_lines_per_major_grid_line.max(1),
        }
    }

    fn major_segments(&self, options: &SketchApplicationOptions) -> Vec<Segment> {
        if !options.grid_visible {
            return Vec::new();
        }
        let steps = -MAJOR_CELLS_PER_SIDE..=MAJOR_CELLS_PER_SIDE;
        self.crosses(steps.map(|index| index * self.major_every))
    }

    fn minor_segments(&self, options: &SketchApplicationOptions) -> Vec<Segment> {
        if !options.grid_visible || !options.minor_grid_visible {
            return Vec::new();
        }
        let last = (self.major_every * MAJOR_CELLS_PER_SIDE).min(MAX_MINOR_LINES_PER_SIDE);
        self.crosses((-last..=last).filter(|index| index % self.major_every != 0))
    }

    /// One line in each direction for each index, as long as the major grid.
    fn crosses(&self, indexes: impl Iterator<Item = i64>) -> Vec<Segment> {
        let reach = (self.major_every * MAJOR_CELLS_PER_SIDE) as f64;
        let [half_x, half_y] = self.minor.map(|step| step * reach);
        let cross = |index: i64| {
            let [x, y] = self.minor.map(|step| step * index as f64);
            [[[x, -half_y], [x, half_y]], [[-half_x, y], [half_x, y]]]
        };
        indexes.flat_map(cross).collect()
    }
}

fn valid_grid_step(snap: f64, snaps: f64, fallback: f64) -> f64 {
    if snap.is_finite() && snap > 0.0 {
        snap * snaps
    } else {
        fallback
    }
}
