// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for preview picture grid sampling.

use super::*;

#[test]
fn preview_draw_grid_bounds_hidpi_images_for_imgui_vertices() {
    assert_eq!(preview_draw_grid(64, 36), [64, 36]);
    assert_eq!(preview_draw_grid(256, 144), [64, 36]);
    assert_eq!(preview_draw_grid(2048, 2048), [64, 64]);
}

#[test]
fn a_cell_takes_the_color_at_its_middle() {
    let image = crate::GuiPreviewImage {
        extent: [2, 1],
        rgb: std::sync::Arc::new(vec![[255, 0, 0], [0, 0, 255]]),
    };
    assert_eq!(sample_preview_rgba(&image, 0, 0, [2, 1]), [1., 0., 0., 1.]);
    assert_eq!(sample_preview_rgba(&image, 1, 0, [2, 1]), [0., 0., 1., 1.]);
}
