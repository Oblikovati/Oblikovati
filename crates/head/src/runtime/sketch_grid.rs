// SPDX-License-Identifier: GPL-2.0-only

//! Grid and axes of the open sketch as lines in the model (#4308, #4429).

use super::DesktopRuntime;
use oblikovati_api::types::{Rgba, SketchSettings};
use oblikovati_command_core::SketchApplicationOptions;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportGridLines, ViewportPlaneFrame};
use oblikovati_workspace::DocumentFiles;

/// The grid shows this many major cells on each side of the origin.
const MAJOR_CELLS_PER_SIDE: i64 = 12;
/// More minor lines than this on each side make the view gray.
const MAX_MINOR_LINES_PER_SIDE: i64 = 50;
/// The length of an axis on each side of the origin, in grid steps.
const AXIS_STEPS_PER_SIDE: f64 = 20.0;

// Match the global orientation triad so an axis keeps its identity (#4148).
const AXIS_COLORS: [Rgba; 2] = [rgba([0.92, 0.18, 0.18, 1.]), rgba([0.20, 0.80, 0.28, 1.])];
const MINOR_COLOR: Rgba = rgba([0.58, 0.64, 0.72, 0.18]);
const MAJOR_COLOR: Rgba = rgba([0.68, 0.76, 0.86, 0.35]);

type Segment = [[f64; 2]; 2];

/// What the grid in the view depends on. The camera does not change it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GridKey {
    plane: ViewportPlaneFrame,
    options: SketchApplicationOptions,
    settings: Option<SketchSettings>,
}

const fn rgba([r, g, b, a]: [f32; 4]) -> Rgba {
    Rgba { r, g, b, a }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Put the options and the plane of the open sketch into the state of this frame.
    pub(super) fn apply_sketch_grid(&self, commands: &mut GuiCommandState) {
        commands.active_sketch_plane = self.known_sketch_plane();
        commands.sketch_options = Some(self.workspace.sketch_options().clone());
    }

    /// The grid when it is not the one that the view shows, else `None`. No sketch has no lines.
    pub(super) fn take_sketch_grid(&mut self) -> Option<Vec<ViewportGridLines>> {
        let key = self.known_sketch_plane().map(|plane| GridKey {
            plane,
            options: self.workspace.sketch_options().clone(),
            settings: self.active_sketch_settings(),
        });
        if self.frame.sketch_grid == key {
            return None;
        }
        let grid = key.as_ref().map_or_else(Vec::new, grid_lines);
        self.frame.sketch_grid = key;
        Some(grid)
    }
}

/// The axes come last, thus they are over the grid.
fn grid_lines(key: &GridKey) -> Vec<ViewportGridLines> {
    let steps = GridSteps::of(&key.options, key.settings.as_ref());
    let batch = |color: &Rgba, segments: &[Segment]| ViewportGridLines {
        color: color.clone(),
        lines: segments
            .iter()
            .filter_map(|it| in_model(key.plane, it))
            .collect(),
    };
    let mut lines = vec![
        batch(&MINOR_COLOR, &steps.minor_segments(&key.options)),
        batch(&MAJOR_COLOR, &steps.major_segments(&key.options)),
    ];
    let axes = axis_segments(&key.options);
    let axes = axes.chunks(1).zip(&AXIS_COLORS);
    lines.extend(axes.map(|(axis, color)| batch(color, axis)));
    lines
}

/// A line with an end that is not a number is left out.
fn in_model(plane: ViewportPlaneFrame, [start, end]: &Segment) -> Option<[[f64; 3]; 2]> {
    Some([plane.to_model(*start).ok()?, plane.to_model(*end).ok()?])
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
