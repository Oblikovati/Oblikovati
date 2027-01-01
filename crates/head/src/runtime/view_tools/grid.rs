// SPDX-License-Identifier: GPL-2.0-only
//! The grid of a part view without an open sketch, and its preset (#4405). The lines come from the
//! engine of the sketch grid.

use super::{MM_PER_CM, ViewTool, form};
use crate::runtime::object_looks::shown_kinds::ShownKind;
use crate::runtime::{
    DesktopRuntime, prompt_preferences,
    sketch_grid::{Segment, lines_across},
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_viewport::ViewportPlaneFrame;
use oblikovati_workspace::{CameraState, DocumentFiles};
use serde::{Deserialize, Serialize};
use std::path::Path;

const TITLE: &str = "Preset Grid Options";
const SPACING: &str = "Grid Spacing";
const SUBDIVISIONS: &str = "Subdivisions";
const EXTENT: &str = "Perspective Grid Extent";
/// The key of the preset in `options.yaml`.
const SECTION: &str = "part_grid";
/// The limits of the three values; the lengths are in millimeters.
const SPACINGS: [f64; 2] = [0.001, 100_000.0];
const PARTS: [f64; 2] = [1.0, 100.0];
const EXTENTS: [f64; 2] = [1.0, 1_000_000.0];
/// More lines than this along one axis make the view gray, thus only each tenth one is drawn.
const MOST_LINES: f64 = 1200.0;

/// The grid that the user wants in each session. The lengths are in millimeters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct GridPreset {
    spacing: f64,
    /// The number of parts of one cell; 1 has no minor lines.
    subdivisions: i64,
    /// The full width of the grid in a perspective view.
    extent: f64,
}

impl Default for GridPreset {
    fn default() -> Self {
        Self {
            spacing: 100.0,
            subdivisions: 1,
            extent: 1000.0,
        }
    }
}

impl GridPreset {
    fn valid(self) -> Result<Self, String> {
        in_limits(SPACING, self.spacing, SPACINGS)?;
        in_limits(SUBDIVISIONS, self.subdivisions as f64, PARTS)?;
        in_limits(EXTENT, self.extent, EXTENTS)?;
        if self.extent < self.spacing {
            let Self {
                extent, spacing, ..
            } = self;
            return Err(format!(
                "{EXTENT} {extent}: expected the grid spacing {spacing} or more"
            ));
        }
        Ok(self)
    }

    fn of_panel(panel: &PropertyPanelSpec) -> Result<Self, String> {
        let parts = form::number_in(panel, SUBDIVISIONS)?;
        if parts.fract() != 0.0 {
            return Err(format!("{SUBDIVISIONS} {parts}: expected a whole number"));
        }
        let preset = Self {
            spacing: form::number_in(panel, SPACING)?,
            subdivisions: parts as i64,
            extent: form::number_in(panel, EXTENT)?,
        };
        preset.valid()
    }

    pub(super) fn panel(self, tool: &ViewTool) -> PropertyPanelSpec {
        let controls = vec![
            form::field(SPACING.into(), format!("{:.4}", self.spacing)),
            form::field(SUBDIVISIONS.into(), self.subdivisions.to_string()),
            form::field(EXTENT.into(), format!("{:.2}", self.extent)),
            form::button(form::RESET),
        ];
        form::panel(tool, TITLE.into(), controls)
    }
}

fn in_limits(name: &str, value: f64, [least, most]: [f64; 2]) -> Result<(), String> {
    let message = || format!("{name} {value}: expected a number from {least} to {most}");
    let is_valid = (least..=most).contains(&value);
    is_valid.then_some(()).ok_or_else(message)
}

/// The part of the plane that has lines, in centimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    center: [f64; 2],
    half: f64,
}

impl Area {
    /// An orthographic view has a grid without an end. The area is larger than the window, and it
    /// changes only after a large pan or zoom, because each change makes all lines again.
    fn of(camera: &CameraState, target: [f64; 2], extent_mm: f64, aspect: f64) -> Self {
        if !camera.orthographic {
            return Self {
                center: [0.0; 2],
                half: extent_mm / MM_PER_CM / 2.0,
            };
        }
        let shown = camera.frustum_bounds().0 / 2.0 * aspect.hypot(1.0);
        let reach = shown.log2().ceil().exp2();
        let place = |axis: usize| (target[axis] / reach).round() * reach;
        Self {
            center: [place(0), place(1)],
            half: 2.0 * reach,
        }
    }

    fn ends(self, axis: usize) -> [f64; 2] {
        [self.center[axis] - self.half, self.center[axis] + self.half]
    }

    /// The multiples of `step` along `axis` that are in the area.
    fn indexes(self, axis: usize, step: f64) -> std::ops::RangeInclusive<i64> {
        let [start, end] = self.ends(axis).map(|end| end / step);
        start.ceil() as i64..=end.floor() as i64
    }

    fn is_too_dense(self, step: f64) -> bool {
        2.0 * self.half / step > MOST_LINES
    }
}

/// The grid of the construction plane, or of the XY plane, as the view draws it.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::runtime) struct PartGrid {
    pub(in crate::runtime) plane: ViewportPlaneFrame,
    preset: GridPreset,
    area: Area,
}

impl PartGrid {
    /// The minor and the major lines.
    pub(in crate::runtime) fn segments(&self) -> [Vec<Segment>; 2] {
        let parts = self.preset.subdivisions;
        let mut major = self.preset.spacing / MM_PER_CM;
        let minor = major / parts as f64;
        while self.area.is_too_dense(major) {
            major *= 10.0;
        }
        let minor = if self.area.is_too_dense(minor) {
            Vec::new()
        } else {
            self.lines(minor, |index| index % parts != 0)
        };
        [minor, self.lines(major, |_| true)]
    }

    fn lines(&self, step: f64, is_drawn: impl Fn(&i64) -> bool) -> Vec<Segment> {
        let mut lines = Vec::new();
        for axis in [0, 1] {
            let indexes = self.area.indexes(axis, step).filter(&is_drawn);
            let indexes: Vec<i64> = indexes.collect();
            lines.extend(lines_across(axis, step, &indexes, self.area.ends(1 - axis)));
        }
        lines
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The grid that the front window shows of the open part; `None` before the first use of Grid
    /// Preset or Toggles.
    pub(in crate::runtime) fn part_grid(&self) -> Option<PartGrid> {
        if self.hides(ShownKind::Grid) {
            return None;
        }
        self.part_grid_for(self.workspace.camera())
    }

    pub(in crate::runtime) fn has_part_grid(&self) -> bool {
        self.frame.view_tools.grid.is_some()
    }

    /// Toggles and Show can show the grid before the user sets its options.
    pub(in crate::runtime) fn start_part_grid(&mut self) -> Result<(), String> {
        if self.has_part_grid() {
            return Ok(());
        }
        self.keep_grid(GridPreset::default())
    }

    /// The grid of the open part as `camera` shows it.
    pub(in crate::runtime) fn part_grid_for(&self, camera: &CameraState) -> Option<PartGrid> {
        let preset = self.frame.view_tools.grid?;
        if !self.is_active_part() {
            return None;
        }
        let [width, height] = self.view_extent().map(f64::from);
        let plane = self.working_plane().unwrap_or(ViewportPlaneFrame::xy());
        let target = plane.to_sketch(camera.target).ok()?;
        let aspect = width / height.max(1.0);
        Some(PartGrid {
            plane,
            preset,
            area: Area::of(camera, target, preset.extent, aspect),
        })
    }

    pub(super) fn accept_grid(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        self.keep_grid(GridPreset::of_panel(panel)?)
    }

    /// The typed number is the grid spacing.
    pub(super) fn type_grid_spacing(&mut self, spacing: f64) -> Result<(), String> {
        let present = self.frame.view_tools.grid.unwrap_or_default();
        let preset = GridPreset { spacing, ..present };
        self.keep_grid(preset.valid()?)
    }

    fn keep_grid(&mut self, preset: GridPreset) -> Result<(), String> {
        self.frame.view_tools.grid = Some(preset);
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &preset)
    }

    /// Read the preset from the options of the user. A wrong one gives no grid.
    pub(in crate::runtime) fn load_part_grid(&mut self, options: &Path) -> Result<(), String> {
        let stored: Option<GridPreset> = prompt_preferences::load_section(options, SECTION)?;
        self.frame.view_tools.grid = stored.and_then(|preset| preset.valid().ok());
        Ok(())
    }
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
