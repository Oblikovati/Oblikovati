// SPDX-License-Identifier: GPL-2.0-only

//! Grid and axes of the open sketch as lines in the model (#4308, #4429).

use super::{DesktopRuntime, object_looks::shown_kinds::ShownKind, view_tools::grid::PartGrid};
use oblikovati_api::types::{Rgba, SketchSettings};
use oblikovati_command_core::SketchApplicationOptions;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportBackground, ViewportGridLines, ViewportPlaneFrame};
use oblikovati_workspace::{CameraState, DocumentFiles};

/// The grid shows this many major cells on each side of the origin.
const MAJOR_CELLS_PER_SIDE: i64 = 12;
/// More minor lines than this on each side make the view gray.
const MAX_MINOR_LINES_PER_SIDE: i64 = 50;
/// The length of an axis on each side of the origin, in grid steps.
const AXIS_STEPS_PER_SIDE: f64 = 20.0;

// Match the global orientation triad so an axis keeps its identity (#4148).
const AXIS_COLORS: [Rgba; 2] = [rgba([0.92, 0.18, 0.18, 1.]), rgba([0.20, 0.80, 0.28, 1.])];
/// The minor and the major lines on a dark background.
const LIGHT_LINES: [Rgba; 2] = [
    rgba([0.58, 0.64, 0.72, 0.18]),
    rgba([0.68, 0.76, 0.86, 0.35]),
];
/// As `LIGHT_LINES`, on a light background, where light lines are not visible.
const DARK_LINES: [Rgba; 2] = [
    rgba([0.20, 0.25, 0.32, 0.25]),
    rgba([0.12, 0.16, 0.22, 0.50]),
];

pub(super) type Segment = [[f64; 2]; 2];

/// What the grid in the view depends on.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum GridKey {
    /// The camera does not change the grid of a sketch.
    Sketch {
        plane: ViewportPlaneFrame,
        options: SketchApplicationOptions,
        settings: Option<SketchSettings>,
    },
    Part(PartGrid),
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

    /// The grid when it is not the one that the view shows, else `None`. A part without an open
    /// sketch has a grid only after Grid Preset.
    pub(super) fn take_sketch_grid(&mut self) -> Option<Vec<ViewportGridLines>> {
        let sketch = self.known_sketch_plane().map(|plane| GridKey::Sketch {
            plane,
            options: self.workspace.sketch_options().clone(),
            settings: self.active_sketch_settings(),
        });
        let grid = sketch.or_else(|| self.part_grid().map(GridKey::Part));
        let key = grid.map(|grid| (grid, self.has_light_background()));
        if self.frame.sketch_grid == key {
            return None;
        }
        let grid = key.as_ref().map_or_else(Vec::new, |(grid, is_light)| {
            grid_lines(grid, line_colors(*is_light))
        });
        self.frame.sketch_grid = key;
        Some(grid)
    }

    fn has_light_background(&self) -> bool {
        let scheme = self.color_scheme();
        scheme.is_ok_and(|scheme| is_light(scheme.background()))
    }

    /// The part grid of a window behind the front one, as its camera shows it.
    pub(super) fn window_grid(&self, window: u64, camera: &CameraState) -> Option<PartGrid> {
        let hidden = self.frame.object_looks.shown_kinds.hidden_in(window);
        if hidden.contains(&ShownKind::Grid) || !self.window_shows_front_document(window) {
            return None;
        }
        self.part_grid_for(camera)
    }

    pub(super) fn lines_of_grid(&self, grid: Option<&PartGrid>) -> Vec<ViewportGridLines> {
        let colors = line_colors(self.has_light_background());
        let lines = grid.map(|grid| grid_lines(&GridKey::Part(grid.clone()), colors));
        lines.unwrap_or_default()
    }
}

fn line_colors(is_light: bool) -> &'static [Rgba; 2] {
    if is_light { &DARK_LINES } else { &LIGHT_LINES }
}

/// The middle of the background is nearer to white than to black.
fn is_light(background: ViewportBackground) -> bool {
    let [top, bottom] = match background {
        ViewportBackground::Solid(color) => [color; 2],
        ViewportBackground::VerticalGradient { top, bottom } => [top, bottom],
    };
    let parts = top.into_iter().chain(bottom).map(u32::from);
    parts.sum::<u32>() > 6 * 128
}

fn grid_lines(key: &GridKey, colors: &[Rgba; 2]) -> Vec<ViewportGridLines> {
    match key {
        GridKey::Part(grid) => {
            let [minor, major] = grid.segments();
            line_batches(grid.plane, ([&minor, &major], colors), &[])
        }
        GridKey::Sketch {
            plane,
            options,
            settings,
        } => {
            let steps = GridSteps::of(options, settings.as_ref());
            let [minor, major] = [steps.minor_segments(options), steps.major_segments(options)];
            line_batches(*plane, ([&minor, &major], colors), &axis_segments(options))
        }
    }
}

/// The axes come last, thus they are over the grid.
fn line_batches(
    plane: ViewportPlaneFrame,
    (segments, colors): ([&[Segment]; 2], &[Rgba; 2]),
    axes: &[Segment],
) -> Vec<ViewportGridLines> {
    let batch = |color: &Rgba, segments: &[Segment]| ViewportGridLines {
        color: color.clone(),
        lines: segments
            .iter()
            .filter_map(|it| in_model(plane, it))
            .collect(),
    };
    let lines = colors.iter().zip(segments);
    let mut lines: Vec<_> = lines.map(|(color, it)| batch(color, it)).collect();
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
        let ends = self.minor.map(|step| [-step * reach, step * reach]);
        let indexes: Vec<i64> = indexes.collect();
        let line = |axis| lines_across(axis, self.minor[axis], &indexes, ends[1 - axis]);
        [0, 1].into_iter().flat_map(line).collect()
    }
}

/// Lines at the multiples `indexes` of `step` along `axis`, each between `ends` of the other axis.
pub(super) fn lines_across(
    axis: usize,
    step: f64,
    indexes: &[i64],
    ends: [f64; 2],
) -> impl Iterator<Item = Segment> {
    indexes.iter().map(move |index| {
        let mut line = [[ends[0]; 2], [ends[1]; 2]];
        for end in &mut line {
            end[axis] = step * *index as f64;
        }
        line
    })
}

fn valid_grid_step(snap: f64, snaps: f64, fallback: f64) -> f64 {
    if snap.is_finite() && snap > 0.0 {
        snap * snaps
    } else {
        fallback
    }
}
