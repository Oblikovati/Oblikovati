// SPDX-License-Identifier: GPL-2.0-only
//! Red arrows for the directions in which sketch geometry can still move.

use crate::{GuiFrameRequest, declarative::view_models::sketch::GuiFreedomIndicatorKind};
use imgui::DrawListMut;

/// One freedom mark in window pixels.
///
/// ```
/// use oblikovati_gui::{GuiFreedomMark, declarative::view_models::sketch::GuiFreedomIndicatorKind};
/// let mark = GuiFreedomMark {
///     kind: GuiFreedomIndicatorKind::Translation, pixel: [40, 30], axes: vec![[1.0, 0.0]],
/// };
/// assert_eq!(mark.axes.len(), 1);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreedomMark {
    pub kind: GuiFreedomIndicatorKind,
    pub pixel: [i32; 2],
    /// Unit directions in the window.
    pub axes: Vec<[f32; 2]>,
}

const FREEDOM_RED: [f32; 4] = [0.90, 0.14, 0.14, 1.0];
const ARROW_REACH: f32 = 13.0;
const HEAD_LENGTH: f32 = 5.0;
const HEAD_HALF_WIDTH: f32 = 3.5;
const THICKNESS: f32 = 2.0;
const TURN_RADIUS: f32 = 11.0;
const TURN_STEPS: usize = 12;
const TURN_HALF_SWEEP_DEGREES: f32 = 70.0;

pub(crate) fn draw_freedom_marks(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let scale = request.layout_scale();
    let list = ui.get_background_draw_list();
    for mark in &request.commands.freedom_marks {
        let center = std::array::from_fn(|axis| mark.pixel[axis] as f32 / scale[axis]);
        match mark.kind {
            GuiFreedomIndicatorKind::Translation => {
                let axes = mark.axes.iter();
                axes.for_each(|axis| draw_two_way_arrow(&list, center, *axis));
            }
            GuiFreedomIndicatorKind::Rotation => {
                let axis = mark.axes.first().copied().unwrap_or([0.0, -1.0]);
                draw_turn(&list, center, axis);
            }
        }
    }
}

fn moved(from: [f32; 2], direction: [f32; 2], distance: f32) -> [f32; 2] {
    std::array::from_fn(|axis| from[axis] + direction[axis] * distance)
}

fn draw_two_way_arrow(list: &DrawListMut<'_>, center: [f32; 2], axis: [f32; 2]) {
    let back = axis.map(|part| -part);
    let tips = [axis, back].map(|way| moved(center, way, ARROW_REACH));
    list.add_line(tips[0], tips[1], FREEDOM_RED)
        .thickness(THICKNESS)
        .build();
    draw_head(list, tips[0], axis);
    draw_head(list, tips[1], back);
}

fn draw_turn(list: &DrawListMut<'_>, center: [f32; 2], axis: [f32; 2]) {
    let middle = axis[1].atan2(axis[0]);
    let half = TURN_HALF_SWEEP_DEGREES.to_radians();
    let direction = |angle: f32| [angle.cos(), angle.sin()];
    let points: Vec<_> = (0..=TURN_STEPS)
        .map(|step| middle - half + 2.0 * half * step as f32 / TURN_STEPS as f32)
        .map(|angle| moved(center, direction(angle), TURN_RADIUS))
        .collect();
    for ends in points.windows(2) {
        list.add_line(ends[0], ends[1], FREEDOM_RED)
            .thickness(THICKNESS)
            .build();
    }
    let ([start_x, start_y], [end_x, end_y]) = (direction(middle - half), direction(middle + half));
    draw_head(list, points[0], [start_y, -start_x]);
    draw_head(list, points[TURN_STEPS], [-end_y, end_x]);
}

fn draw_head(list: &DrawListMut<'_>, tip: [f32; 2], direction: [f32; 2]) {
    let base = moved(tip, direction, -HEAD_LENGTH);
    let side = [-direction[1], direction[0]];
    let left = moved(base, side, HEAD_HALF_WIDTH);
    let right = moved(base, side, -HEAD_HALF_WIDTH);
    list.add_triangle(tip, left, right, FREEDOM_RED)
        .filled(true)
        .build();
}
