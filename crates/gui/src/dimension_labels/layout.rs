// SPDX-License-Identifier: GPL-2.0-only
//! Place projected dimension text in logical screen coordinates without changing its model anchor.
use super::GuiDimensionLabel;
use crate::GuiFrameRequest;
use std::collections::HashMap;

const CELL: f32 = 64.;
const GAP: f32 = 6.;
const WITNESS_CLEARANCE: f32 = 7.;
const MAX_CANDIDATES: usize = 256;
const MAX_INDEX_CELLS: i64 = 64;

type Cell = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LabelPosition {
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub anchor: [f32; 2],
}

impl LabelPosition {
    pub(crate) fn contains(&self, point: [f32; 2]) -> bool {
        (0..2).all(|axis| (point[axis] - self.center[axis]).abs() <= self.size[axis] / 2. + 2.)
    }
}

#[derive(Clone, Copy, Debug)]
struct Box2 {
    min: [f32; 2],
    max: [f32; 2],
}

impl Box2 {
    fn around(center: [f32; 2], size: [f32; 2]) -> Self {
        Self {
            min: std::array::from_fn(|axis| center[axis] - size[axis] / 2. - GAP / 2.),
            max: std::array::from_fn(|axis| center[axis] + size[axis] / 2. + GAP / 2.),
        }
    }
    fn intersects(self, other: Self) -> bool {
        (0..2).all(|axis| self.min[axis] < other.max[axis] && other.min[axis] < self.max[axis])
    }
    fn cells(self) -> impl Iterator<Item = Cell> {
        let [left, right, top, bottom] = self.cell_bounds();
        (top..=bottom).flat_map(move |row| (left..=right).map(move |column| (column, row)))
    }
    fn fits_grid(self) -> bool {
        let [left, right, top, bottom] = self.cell_bounds();
        let width = i64::from(right) - i64::from(left) + 1;
        let height = i64::from(bottom) - i64::from(top) + 1;
        width
            .checked_mul(height)
            .is_some_and(|count| count <= MAX_INDEX_CELLS)
    }
    fn cell_bounds(self) -> [i32; 4] {
        [
            (self.min[0] / CELL).floor() as i32,
            (self.max[0] / CELL).floor() as i32,
            (self.min[1] / CELL).floor() as i32,
            (self.max[1] / CELL).floor() as i32,
        ]
    }
}

#[derive(Default)]
struct Occupancy {
    boxes: Vec<Box2>,
    cells: HashMap<Cell, Vec<usize>>,
    searches: HashMap<[u32; 4], usize>,
    broad: Vec<usize>,
}
impl Occupancy {
    fn collides(&self, candidate: Box2) -> bool {
        if !candidate.fits_grid() {
            return self.boxes.iter().any(|item| item.intersects(candidate));
        }
        if self
            .broad
            .iter()
            .any(|&index| self.boxes[index].intersects(candidate))
        {
            return true;
        }
        candidate.cells().any(|cell| {
            self.cells.get(&cell).is_some_and(|indices| {
                indices
                    .iter()
                    .any(|&index| self.boxes[index].intersects(candidate))
            })
        })
    }
    fn insert(&mut self, candidate: Box2) {
        let index = self.boxes.len();
        self.boxes.push(candidate);
        if !candidate.fits_grid() {
            self.broad.push(index);
            return;
        }
        for cell in candidate.cells() {
            self.cells.entry(cell).or_default().push(index);
        }
    }
}

#[derive(Clone, Copy)]
struct ViewportLayout {
    extent: [u32; 2],
    scale: [f32; 2],
    origin: [f32; 2],
    area: [f32; 2],
}

impl ViewportLayout {
    fn from_request(
        request: &GuiFrameRequest,
        viewport: crate::application::document_creation::workspaces::WorkspaceArea,
    ) -> Self {
        Self {
            extent: request.extent,
            scale: request.layout_scale(),
            origin: [viewport.left, viewport.top],
            area: [
                (viewport.right - viewport.left).max(0.),
                (viewport.bottom - viewport.top).max(0.),
            ],
        }
    }
}

pub(crate) fn dimension_label_layout(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    viewport: crate::application::document_creation::workspaces::WorkspaceArea,
) -> Vec<Option<LabelPosition>> {
    let _numeric = crate::ui_scale::numeric_font(ui);
    let layout = ViewportLayout::from_request(request, viewport);
    let mut occupancy = Occupancy::default();
    let labels = &request.commands.dimension_labels;
    let mut positions = vec![None; labels.len()];
    // A transient preview must not move already authored dimensions.
    // A label that has no place of its own goes around the ones that the user placed.
    for (editable, placed) in [(true, true), (true, false), (false, true), (false, false)] {
        let in_pass =
            |label: &GuiDimensionLabel| label.edit.is_some() == editable && label.placed == placed;
        layout_label_pass(ui, labels, in_pass, layout, &mut occupancy, &mut positions);
    }
    positions
}
fn layout_label_pass(
    ui: &imgui::Ui,
    labels: &[GuiDimensionLabel],
    in_pass: impl Fn(&GuiDimensionLabel) -> bool,
    layout: ViewportLayout,
    occupancy: &mut Occupancy,
    positions: &mut [Option<LabelPosition>],
) {
    for (index, label) in labels
        .iter()
        .enumerate()
        .filter(|(_, label)| in_pass(label))
    {
        positions[index] = layout_label(ui, label, layout, occupancy);
    }
}
fn layout_label(
    ui: &imgui::Ui,
    label: &GuiDimensionLabel,
    layout: ViewportLayout,
    occupancy: &mut Occupancy,
) -> Option<LabelPosition> {
    if !pixel_in_extent(label.pixel, layout.extent) {
        return None;
    }
    let anchor = std::array::from_fn(|axis| label.pixel[axis] as f32 / layout.scale[axis]);
    let size = ui.calc_text_size(label.caption());
    if !label_reaches_viewport(label, anchor, size, layout) {
        return None;
    }
    Some(place_visible_label(label, anchor, size, layout, occupancy))
}
fn place_visible_label(
    label: &GuiDimensionLabel,
    anchor: [f32; 2],
    size: [f32; 2],
    layout: ViewportLayout,
    occupancy: &mut Occupancy,
) -> LabelPosition {
    let collision_size = std::array::from_fn(|axis| size[axis].min(layout.area[axis]));
    let local_anchor = std::array::from_fn(|axis| anchor[axis] - layout.origin[axis]);
    let preferred = preferred_label_center(label, local_anchor, size, layout.scale);
    let local_center = free_center(label, preferred, collision_size, layout.area, occupancy);
    occupancy.insert(Box2::around(local_center, collision_size));
    let center = std::array::from_fn(|axis| local_center[axis] + layout.origin[axis]);
    LabelPosition {
        center,
        size,
        anchor,
    }
}
/// The place that the user chose stays, also when a different label is there
/// (dimension-expression-15).
fn free_center(
    label: &GuiDimensionLabel,
    preferred: [f32; 2],
    size: [f32; 2],
    area: [f32; 2],
    occupancy: &mut Occupancy,
) -> [f32; 2] {
    if label.placed {
        return clamp_center(preferred, size, area);
    }
    choose_center(preferred, size, area, occupancy)
}
fn pixel_in_extent(pixel: [i32; 2], extent: [u32; 2]) -> bool {
    pixel
        .iter()
        .zip(extent)
        .all(|(pixel, extent)| *pixel >= 0 && i64::from(*pixel) < i64::from(extent))
}
fn preferred_label_center(
    label: &GuiDimensionLabel,
    anchor: [f32; 2],
    size: [f32; 2],
    scale: [f32; 2],
) -> [f32; 2] {
    let Some([from, to]) = label.line else {
        return anchor;
    };
    let dx = (to[0] as f64 - from[0] as f64) as f32 / scale[0];
    let dy = (to[1] as f64 - from[1] as f64) as f32 / scale[1];
    // Prefer >= 6px clearance right of a vertical measure and above a horizontal measure.
    let [ox, oy] = size.map(|d| d / 2. + WITNESS_CLEARANCE);
    if dy.abs() > dx.abs() {
        [anchor[0] + ox, anchor[1]]
    } else {
        [anchor[0], anchor[1] - oy]
    }
}
fn label_reaches_viewport(
    label: &GuiDimensionLabel,
    anchor: [f32; 2],
    size: [f32; 2],
    layout: ViewportLayout,
) -> bool {
    let (scale, origin, area) = (layout.scale, layout.origin, layout.area);
    if area.iter().any(|dimension| *dimension <= 0.) {
        return false;
    }
    let local = |point: [f32; 2]| std::array::from_fn(|axis| point[axis] - origin[axis]);
    if box_reaches_viewport(local(anchor), size, area) {
        return true;
    }
    label.segments().any(|[a, b]| {
        let point = |p: [i32; 2]| local(std::array::from_fn(|axis| p[axis] as f32 / scale[axis]));
        segment_intersects_viewport(point(a), point(b), area)
    })
}
fn box_reaches_viewport(center: [f32; 2], size: [f32; 2], area: [f32; 2]) -> bool {
    (0..2).all(|axis| {
        center[axis] + size[axis] / 2. > 0. && center[axis] - size[axis] / 2. < area[axis]
    })
}
fn segment_intersects_viewport(start: [f32; 2], end: [f32; 2], area: [f32; 2]) -> bool {
    let mut bounds = (0_f32, 1_f32);
    (0..2).all(|axis| clip_axis(start[axis], end[axis], area[axis], &mut bounds))
}
fn clip_axis(start: f32, end: f32, limit: f32, bounds: &mut (f32, f32)) -> bool {
    let direction = end - start;
    if direction == 0. {
        return (0. ..=limit).contains(&start);
    }
    let a = -start / direction;
    let b = (limit - start) / direction;
    bounds.0 = bounds.0.max(a.min(b));
    bounds.1 = bounds.1.min(a.max(b));
    bounds.0 <= bounds.1
}
fn choose_center(
    anchor: [f32; 2],
    size: [f32; 2],
    area: [f32; 2],
    occupancy: &mut Occupancy,
) -> [f32; 2] {
    let first = clamp_center(anchor, size, area);
    if !occupancy.collides(Box2::around(first, size)) {
        return first;
    }
    search_spiral_center(first, size, area, occupancy)
}
fn search_spiral_center(
    first: [f32; 2],
    size: [f32; 2],
    area: [f32; 2],
    occupancy: &mut Occupancy,
) -> [f32; 2] {
    let step = size.map(|d| d + GAP);
    let key = spiral_cache_key(first, size);
    // Occupancy only grows during this frame, so a rejected candidate cannot become free.
    let start = occupancy.searches.get(&key).copied().unwrap_or(0);
    for index in start..MAX_CANDIDATES {
        let center = spiral_candidate(first, step, index, size, area);
        if !occupancy.collides(Box2::around(center, size)) {
            occupancy.searches.insert(key, index + 1);
            return center;
        }
    }
    occupancy.searches.insert(key, MAX_CANDIDATES);
    first
}

fn spiral_cache_key(first: [f32; 2], size: [f32; 2]) -> [u32; 4] {
    [
        first[0].to_bits(),
        first[1].to_bits(),
        size[0].to_bits(),
        size[1].to_bits(),
    ]
}

fn spiral_candidate(
    first: [f32; 2],
    step: [f32; 2],
    index: usize,
    size: [f32; 2],
    area: [f32; 2],
) -> [f32; 2] {
    let (x, y) = spiral_offset(index);
    let point = [first[0] + x as f32 * step[0], first[1] + y as f32 * step[1]];
    clamp_center(point, size, area)
}
fn clamp_center(point: [f32; 2], size: [f32; 2], area: [f32; 2]) -> [f32; 2] {
    std::array::from_fn(|axis| {
        let half = (size[axis] / 2.).min(area[axis] / 2.);
        point[axis].clamp(half, area[axis] - half)
    })
}
fn spiral_offset(index: usize) -> (i32, i32) {
    let mut remaining = index;
    let mut ring = 1_i32;
    loop {
        let side = 2 * ring;
        let count = (side * 4) as usize;
        if remaining < count {
            let position = remaining as i32;
            return match position / side {
                0 => (-ring + position, -ring),
                1 => (ring, -ring + position - side),
                2 => (ring - (position - 2 * side), ring),
                _ => (-ring, ring - (position - 3 * side)),
            };
        }
        remaining -= count;
        ring += 1;
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
