// SPDX-License-Identifier: GPL-2.0-only
//! Draw the visible regions of a navigation wheel.
use super::{HOVER_FILL, HUB_SHARE, RING_SHARE, tool_direction};
use imgui::DrawListMut;
use std::f32::consts::TAU;

/// Locate the center of a hub region; example: `hub_direction(0, 4)` points northeast.
pub(super) fn hub_direction(place: usize, count: usize) -> [f32; 2] {
    let angle = TAU * (place as f32 + 0.5) / count as f32;
    [angle.sin(), -angle.cos()]
}

/// Draw ring and hub boundaries; example: draw_partitions(&list, center, side, 4, true).
pub(super) fn draw_partitions(
    list: &DrawListMut,
    center: [f32; 2],
    side: f32,
    count: usize,
    hub: bool,
) {
    let color = [0.8, 0.8, 0.8, 0.8];
    let inner = if hub { side * HUB_SHARE } else { 0. };
    if hub {
        draw_hub_spokes(list, center, inner, count, color);
    }
    let outer = side * RING_SHARE;
    for index in 0..count {
        let dir = hub_direction(index, count);
        let start = [center[0] + dir[0] * inner, center[1] + dir[1] * inner];
        let end = [center[0] + dir[0] * outer, center[1] + dir[1] * outer];
        list.add_line(start, end, color).build();
    }
}

fn draw_hub_spokes(
    list: &DrawListMut,
    center: [f32; 2],
    inner: f32,
    count: usize,
    color: [f32; 4],
) {
    list.add_circle(center, inner, color)
        .num_segments(48)
        .build();
    for index in 0..count {
        let dir = tool_direction(index, count);
        let end = [center[0] + dir[0] * inner, center[1] + dir[1] * inner];
        list.add_line(center, end, color).build();
    }
}

pub(super) fn draw_mini_segments(
    list: &imgui::DrawListMut,
    center: [f32; 2],
    side: f32,
    count: usize,
    under: Option<usize>,
) {
    let radius = side * RING_SHARE;
    if let Some(place) = under {
        draw_mini_hover_dot(list, center, radius, place, count);
    }
    let (sin, cos) = (std::f32::consts::TAU / count as f32 / 2.).sin_cos();
    for place in 0..count {
        let [dx, dy] = tool_direction(place, count);
        let edge = [dx * cos - dy * sin, dx * sin + dy * cos];
        let end = [center[0] + edge[0] * radius, center[1] + edge[1] * radius];
        list.add_line(center, end, HOVER_FILL).build();
    }
}

fn draw_mini_hover_dot(
    list: &imgui::DrawListMut,
    center: [f32; 2],
    radius: f32,
    place: usize,
    count: usize,
) {
    let [dx, dy] = tool_direction(place, count);
    let at = [center[0] + dx * radius * 0.6, center[1] + dy * radius * 0.6];
    list.add_circle(at, radius * 0.3, HOVER_FILL)
        .num_segments(12)
        .filled(true)
        .build();
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_labels_use_distinct_quadrants() {
        let directions = (0..4)
            .map(|place| hub_direction(place, 4))
            .collect::<Vec<_>>();
        assert!(directions[0][0] > 0. && directions[0][1] < 0.);
        assert!(directions[1][0] > 0. && directions[1][1] > 0.);
        assert!(directions[2][0] < 0. && directions[2][1] > 0.);
        assert!(directions[3][0] < 0. && directions[3][1] < 0.);
    }
}
