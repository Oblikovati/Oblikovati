// SPDX-License-Identifier: GPL-2.0-only
//! Breaks of a view: remove a middle part and move the two sides together.

use super::{
    ViewCurves,
    shading::{Fill, clip},
};
use crate::{
    model::{
        DrawingBaseViewDefinition, DrawingBreakOrientation, DrawingBreakSpec, DrawingBreakStyle,
        drawing_view_bounds,
    },
    tolerances::GEOM_EPS,
};
use oblikovati_foundation::{PlanarBorder, PlanarCurve};

const OVERSHOOT_MM: f64 = 2.0;

/// One break on the sheet: the axis that it shortens, and the ends of the removed part.
#[derive(Clone, Copy)]
struct SheetBreak {
    axis: usize,
    start: f64,
    end: f64,
    /// Each side moves by this distance to the middle.
    shift: f64,
}

pub(super) fn shorten(shown: &mut ViewCurves, view: &DrawingBaseViewDefinition) {
    for spec in &view.breaks {
        let cut = sheet_break(view, spec);
        let points = shown.curves.iter();
        let points = points.flat_map(|c| c.curve.display_points(crate::DISPLAY_MESH.chord_error));
        let Some(bounds) = drawing_view_bounds(points) else {
            return;
        };
        shown.replace_each(|curve| cut.sides_of(curve));
        shown.fills = shown
            .fills
            .iter()
            .flat_map(|fill| cut.fills_of(fill))
            .collect();
        for at in cut.lines_at() {
            let line = PlanarCurve::Path(break_line(spec, cut.axis, at, bounds));
            shown.symbols.push(line);
        }
    }
}

/// The two lines of a break on the sheet, in a view with these corners. The view has its breaks
/// already, thus its corners contain the space that each line has outside of the model.
pub(crate) fn break_lines(
    view: &DrawingBaseViewDefinition,
    spec: &DrawingBreakSpec,
    corners: [[f64; 2]; 2],
) -> [Vec<[f64; 2]>; 2] {
    let cut = sheet_break(view, spec);
    let model = [1.0, -1.0].map(|side| side * OVERSHOOT_MM);
    let corners = [0, 1].map(|end| corners[end].map(|at| at + model[end]));
    cut.lines_at()
        .map(|at| break_line(spec, cut.axis, at, corners))
}

/// The place of a point of the whole view on the view with its breaks; a point in a removed part
/// has no place.
pub(crate) fn place_with_breaks(
    view: &DrawingBaseViewDefinition,
    point: [f64; 2],
) -> Option<[f64; 2]> {
    view.breaks.iter().try_fold(point, |mut point, spec| {
        let cut = sheet_break(view, spec);
        let at = &mut point[cut.axis];
        if *at <= cut.start + GEOM_EPS {
            *at += cut.shift;
        } else if *at >= cut.end - GEOM_EPS {
            *at -= cut.shift;
        } else {
            return None;
        }
        Some(point)
    })
}

fn sheet_break(view: &DrawingBaseViewDefinition, spec: &DrawingBreakSpec) -> SheetBreak {
    let (axis, middle) = match spec.orientation {
        DrawingBreakOrientation::Horizontal => (0, view.center_x_mm),
        DrawingBreakOrientation::Vertical => (1, view.center_y_mm),
    };
    SheetBreak {
        axis,
        start: middle + spec.start_offset_mm,
        end: middle + spec.end_offset_mm,
        shift: 0.5 * spec.removed_span_mm(),
    }
}

impl SheetBreak {
    /// Where the two sides of the view end after they moved together.
    fn lines_at(self) -> [f64; 2] {
        [self.start + self.shift, self.end - self.shift]
    }

    /// The border of each side that stays, with the movement of that side.
    fn sides(self) -> [(PlanarBorder, [f64; 2]); 2] {
        let direction = |sign: f64| {
            let mut normal = [0.0; 2];
            normal[self.axis] = sign;
            normal
        };
        [(1.0, self.start), (-1.0, self.end)].map(|(sign, limit)| {
            let border = PlanarBorder::HalfPlane {
                normal: direction(sign),
                offset: sign * limit,
            };
            (border, direction(sign * self.shift))
        })
    }

    fn fills_of(self, fill: &Fill) -> Vec<Fill> {
        let side = |(border, shift): (PlanarBorder, [f64; 2])| {
            let (shade, points) = clip(fill, border)?;
            let moved = points
                .into_iter()
                .map(|p| [p[0] + shift[0], p[1] + shift[1]]);
            Some((shade, moved.collect()))
        };
        self.sides().into_iter().filter_map(side).collect()
    }

    fn sides_of(self, curve: &PlanarCurve) -> Vec<PlanarCurve> {
        self.sides()
            .into_iter()
            .flat_map(|(border, shift)| {
                curve
                    .clip(&[border], GEOM_EPS)
                    .into_iter()
                    .map(move |kept| kept.map_similar(|p| [p[0] + shift[0], p[1] + shift[1]]))
            })
            .collect()
    }
}

/// The line that shows the break, across the axis at `at`, for a model between two corners.
pub(crate) fn break_line(
    spec: &DrawingBreakSpec,
    axis: usize,
    at: f64,
    corners: [[f64; 2]; 2],
) -> Vec<[f64; 2]> {
    let across = 1 - axis;
    let low = corners[0][across] - OVERSHOOT_MM;
    let high = corners[1][across] + OVERSHOOT_MM;
    let offsets = break_offsets(spec, (high - low).max(1.0));
    offsets
        .into_iter()
        .map(|(along, delta)| {
            let mut point = [low + along; 2];
            point[axis] = at + delta;
            point
        })
        .collect()
}

fn break_offsets(spec: &DrawingBreakSpec, span: f64) -> Offsets {
    let reach = (1.6 * spec.display_amplitude).clamp(0.4, 4.5);
    match spec.style {
        DrawingBreakStyle::Rectangular => teeth(span, reach),
        DrawingBreakStyle::Structural => kinks(span, reach, spec.symbols),
    }
}

/// Distances along the break line and out of it.
type Offsets = Vec<(f64, f64)>;

fn teeth(span: f64, reach: f64) -> Offsets {
    let count = 2 * (span / 3.8).round().clamp(4.0, 24.0) as u32;
    let tooth = |step: u32| {
        let side = if step % 2 == 1 { reach } else { -reach };
        (span * f64::from(step) / f64::from(count), side)
    };
    let ends = [(0.0, 0.0), (span, 0.0)];
    let mut offsets: Offsets = (1..count).map(tooth).collect();
    offsets.insert(0, ends[0]);
    offsets.push(ends[1]);
    offsets
}

fn kinks(span: f64, reach: f64, symbols: u8) -> Offsets {
    let count = f64::from(symbols.clamp(1, 3));
    let half = (span / (count * 4.5)).clamp(0.6, 2.2);
    let mut offsets = vec![(0.0, 0.0)];
    for symbol in 0..symbols.clamp(1, 3) {
        let middle = span * (f64::from(symbol) + 0.5) / count;
        offsets.extend([
            (middle - half, 0.0),
            (middle - 0.35 * half, reach),
            (middle + 0.35 * half, -reach),
            (middle + half, 0.0),
        ]);
    }
    offsets.push((span, 0.0));
    offsets
}
