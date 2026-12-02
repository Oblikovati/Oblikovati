// SPDX-License-Identifier: GPL-2.0-only
//! Canvas overlay rendering for placed 2D sketch images and pending placement outline.
use crate::GuiCommandState;
use imgui::Ui;

/// Violet outline color matching the visual specification for pending image placement.
const PLACEMENT_OUTLINE: [f32; 4] = [0.68, 0.42, 0.96, 0.95];
const IMAGE_BORDER_NORMAL: [f32; 4] = [0.55, 0.62, 0.72, 0.85];
const IMAGE_BORDER_SELECTED: [f32; 4] = [0.24, 0.78, 1.0, 1.0];

pub(crate) fn draw(ui: &Ui, state: &GuiCommandState) {
    let draw = ui.get_background_draw_list();
    for item in &state.sketch_image.overlays {
        if !item.visible {
            continue;
        }
        let [bl, br, tr, tl] = item.screen_corners;
        if let Some(key) = item.texture_key {
            draw.add_image_quad(imgui::TextureId::new(key.raw()), tl, tr, br, bl)
                .build();
        }
        let border = if item.selected {
            IMAGE_BORDER_SELECTED
        } else {
            IMAGE_BORDER_NORMAL
        };
        let thickness = if item.selected { 2.0 } else { 1.0 };
        draw.add_line(bl, br, border).thickness(thickness).build();
        draw.add_line(br, tr, border).thickness(thickness).build();
        draw.add_line(tr, tl, border).thickness(thickness).build();
        draw.add_line(tl, bl, border).thickness(thickness).build();
    }
    if let Some(preview) = state.sketch_image.placement_preview.as_ref() {
        let [bl, br, tr, tl] = preview.screen_corners;
        draw.add_line(bl, br, PLACEMENT_OUTLINE)
            .thickness(1.5)
            .build();
        draw.add_line(br, tr, PLACEMENT_OUTLINE)
            .thickness(1.5)
            .build();
        draw.add_line(tr, tl, PLACEMENT_OUTLINE)
            .thickness(1.5)
            .build();
        draw.add_line(tl, bl, PLACEMENT_OUTLINE)
            .thickness(1.5)
            .build();
    }
}
