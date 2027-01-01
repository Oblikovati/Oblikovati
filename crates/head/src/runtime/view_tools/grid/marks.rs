// SPDX-License-Identifier: GPL-2.0-only
//! The marks that belong to the grid of the front window: the coordinates of its major lines, and
//! the small grid in the corner of a perspective view (#4405).

use super::PartGrid;
use crate::runtime::{DesktopRuntime, navigation::ViewFrame};
use oblikovati_foundation::{Dimension, Quantity, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const COLOR: [f32; 4] = [0.5, 0.5, 0.5, 1.0];
/// The least distance in pixels between two labels of one axis.
const LABEL_GAP: f64 = 40.0;
/// The corner grid has this number of cells in each direction; a cell is this wide in pixels.
const CELLS: i32 = 4;
const CELL: f64 = 10.0;
/// The center of the corner grid from the right and the lower edge of the view.
const CORNER: [f64; 2] = [70.0, 90.0];

impl PartGrid {
    /// The coordinate in centimeters of each major line, with its place on the axis of the plane.
    fn major_coordinates(&self, axis: usize) -> Vec<(f64, [f64; 2])> {
        let step = self.major_step();
        let indexes = self.area.indexes(axis, step);
        let places = indexes.map(|index| {
            let mut place = [0.0; 2];
            place[axis] = index as f64 * step;
            (place[axis], place)
        });
        places.collect()
    }
}

/// The items that are at least `LABEL_GAP` from the one before.
fn thinned<T>(items: impl Iterator<Item = (T, [i32; 2])>) -> Vec<(T, [i32; 2])> {
    let mut kept: Vec<(T, [i32; 2])> = Vec::new();
    for (item, [x, y]) in items {
        let is_far = |last: &(T, [i32; 2])| {
            f64::from(x - last.1[0]).hypot(f64::from(y - last.1[1])) >= LABEL_GAP
        };
        if kept.last().is_none_or(is_far) {
            kept.push((item, [x, y]));
        }
    }
    kept
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Draw the marks of the grid that the front window shows.
    pub(in crate::runtime) fn draw_grid_marks(&self, commands: &mut GuiCommandState) {
        if self.known_sketch_plane().is_some() {
            return;
        }
        let Some(grid) = self.part_grid() else {
            return;
        };
        if grid.preset.labels {
            self.draw_grid_labels(&grid, commands);
        }
        if grid.preset.corner && !self.workspace.camera().orthographic {
            self.draw_corner_grid(&grid, commands);
        }
    }

    fn draw_grid_labels(&self, grid: &PartGrid, commands: &mut GuiCommandState) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else {
            return;
        };
        let units = part.document().parameters().units();
        for (at, pixel) in [0, 1]
            .into_iter()
            .flat_map(|axis| self.seen_labels(grid, axis))
        {
            let shown = units.to_preferred(Quantity::new(at, Dimension::Length));
            let text = crate::runtime::view_tools::length_text(shown);
            commands.gizmo_lines.push((vec![pixel], COLOR, text));
        }
    }

    /// The coordinates on one axis that the view has space for, with their pixels.
    fn seen_labels(&self, grid: &PartGrid, axis: usize) -> Vec<(f64, [i32; 2])> {
        let [width, height] = self.view_extent().map(|size| size as i32);
        let places = grid.major_coordinates(axis).into_iter();
        thinned(places.filter_map(|(at, place)| {
            let [x, y] = self.badge_pixel(grid.plane.to_model(place).ok()?)?;
            let is_inside = (0..width).contains(&x) && (0..height).contains(&y);
            is_inside.then_some((at, [x, y]))
        }))
    }

    /// The lines go along the axes of the plane, as the view shows their directions.
    fn draw_corner_grid(&self, grid: &PartGrid, commands: &mut GuiCommandState) {
        let Some(view) = ViewFrame::of(self.workspace.camera()) else {
            return;
        };
        let [width, height] = self.view_extent().map(f64::from);
        let center = [width - CORNER[0], height - CORNER[1]];
        let cell = |axis: [f64; 3]| {
            [
                Vec3::dot(axis, view.right) * CELL,
                -Vec3::dot(axis, view.up) * CELL,
            ]
        };
        let sides = [cell(grid.plane.x_axis), cell(grid.plane.y_axis)];
        let lines = corner_lines(center, sides).into_iter();
        let lines = lines.map(|line| (line.to_vec(), COLOR, String::new()));
        commands.gizmo_lines.extend(lines);
    }
}

/// The lines in pixels of a grid with the cell `sides` about `center`.
fn corner_lines(center: [f64; 2], sides: [[f64; 2]; 2]) -> Vec<[[i32; 2]; 2]> {
    let half = f64::from(CELLS) / 2.0;
    let at = |along: f64, across: f64, [a, b]: [[f64; 2]; 2]| -> [i32; 2] {
        std::array::from_fn(|i| (center[i] + along * a[i] + across * b[i]).round() as i32)
    };
    let [x, y] = sides;
    let offsets = (0..=CELLS).map(|index| f64::from(index) - half);
    let pair = |offset: f64| {
        [[x, y], [y, x]].map(|sides| [at(-half, offset, sides), at(half, offset, sides)])
    };
    offsets.flat_map(pair).collect()
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
