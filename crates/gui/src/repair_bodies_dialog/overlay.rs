// SPDX-License-Identifier: GPL-2.0-only
//! Viewport overlay for the Repair environment `Reverse Normal` direction arrow (#3918).
use crate::GuiFrameRequest;
use imgui::Ui;

const ARROW_COLOR: [f32; 4] = [0.18, 0.88, 0.42, 1.0];
const ARROW_HEAD_LENGTH: f32 = 12.0;
const ARROW_HEAD_HALF_WIDTH: f32 = 5.5;

/// Draw the projected 3D face normal arrow when `Reverse Normal` has a selected face.
pub(crate) fn draw_repair_normal_arrow(ui: &Ui, request: &GuiFrameRequest) {
    let Some(arrow) = request
        .commands
        .repair_environment
        .as_ref()
        .and_then(|env| env.normal_arrow)
    else {
        return;
    };
    let scale = request.layout_scale();
    let from = [arrow.origin_px[0] / scale[0], arrow.origin_px[1] / scale[1]];
    let to = [arrow.tip_px[0] / scale[0], arrow.tip_px[1] / scale[1]];
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let len = (dx * dx + dy * dy).sqrt();
    if !len.is_finite() || len < 1.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let base = [
        to[0] - ux * ARROW_HEAD_LENGTH,
        to[1] - uy * ARROW_HEAD_LENGTH,
    ];
    let left = [
        base[0] + px * ARROW_HEAD_HALF_WIDTH,
        base[1] + py * ARROW_HEAD_HALF_WIDTH,
    ];
    let right = [
        base[0] - px * ARROW_HEAD_HALF_WIDTH,
        base[1] - py * ARROW_HEAD_HALF_WIDTH,
    ];
    let draw = ui.get_background_draw_list();
    draw.add_line(from, to, ARROW_COLOR).thickness(2.5).build();
    draw.add_triangle(to, left, right, ARROW_COLOR)
        .filled(true)
        .build();
    draw.add_circle(from, 3.5, ARROW_COLOR).filled(true).build();
}
