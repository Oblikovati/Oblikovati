// SPDX-License-Identifier: GPL-2.0-only
//! Draw a stored picture of a document in a dialog or in a file list.
use imgui::Ui;

/// A grid of filled cells: the GUI binds one font texture, and a preview needs no other.
pub(crate) fn draw_preview_image(ui: &Ui, image: &crate::GuiPreviewImage) {
    draw_preview_cells(ui, image, ui.cursor_screen_pos(), ui.content_region_avail());
}
const MAX_DRAW_CELLS: u32 = 64;

fn preview_draw_grid(width: u32, height: u32) -> [u32; 2] {
    let longest = width.max(height);
    if longest <= MAX_DRAW_CELLS {
        return [width, height];
    }
    [
        (u64::from(width) * u64::from(MAX_DRAW_CELLS) / u64::from(longest)).max(1) as u32,
        (u64::from(height) * u64::from(MAX_DRAW_CELLS) / u64::from(longest)).max(1) as u32,
    ]
}

fn sample_preview_rgba(
    image: &crate::GuiPreviewImage,
    col: u32,
    row: u32,
    grid: [u32; 2],
) -> [f32; 4] {
    let [src_w, src_h] = image.extent;
    let sx = ((2 * u64::from(col) + 1) * u64::from(src_w) / (2 * u64::from(grid[0]))) as usize;
    let sy = ((2 * u64::from(row) + 1) * u64::from(src_h) / (2 * u64::from(grid[1]))) as usize;
    let [r, g, b] = image.rgb[sy * src_w as usize + sx];
    [
        f32::from(r) / 255.,
        f32::from(g) / 255.,
        f32::from(b) / 255.,
        1.,
    ]
}

/// The same picture at a place and size of the caller's; example: a tile in a file list.
/// Caps ImGui cell rectangles to `MAX_DRAW_CELLS` on the long edge so HiDPI previews (#4288)
/// stay well within ImGui's 16-bit vertex index budget.
pub(crate) fn draw_preview_cells(
    ui: &Ui,
    image: &crate::GuiPreviewImage,
    origin: [f32; 2],
    size: [f32; 2],
) {
    let [src_w, src_h] = image.extent;
    if src_w == 0 || src_h == 0 || image.rgb.len() < (src_w as usize).saturating_mul(src_h as usize)
    {
        return;
    }
    let grid @ [cols, rows] = preview_draw_grid(src_w, src_h);
    let cell = (size[0] / cols as f32).min(size[1] / rows as f32);
    let list = ui.get_window_draw_list();
    for row in 0..rows {
        for col in 0..cols {
            let pos = [origin[0] + col as f32 * cell, origin[1] + row as f32 * cell];
            let rgba = sample_preview_rgba(image, col, row, grid);
            list.add_rect(pos, [pos[0] + cell, pos[1] + cell], rgba)
                .filled(true)
                .build();
        }
    }
}

#[cfg(test)]
mod tests {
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
}
