// SPDX-License-Identifier: GPL-2.0-only
//! The label beside the face that a click selected (#4042).
use crate::GuiFrameRequest;

pub(crate) fn draw_model_pick_cue(ui: &imgui::Ui, request: &GuiFrameRequest) {
    if let Some(pixel) = request.commands.face_toolbar_anchor {
        draw_positioned_cue(ui, request, pixel, "1. Face");
    }
}

fn draw_positioned_cue(ui: &imgui::Ui, request: &GuiFrameRequest, pixel: [i32; 2], text: &str) {
    let scale = request.layout_scale();
    let mouse = ui.io().mouse_pos;
    let anchor = [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    let size = ui.calc_text_size(text);
    let Some(position) = cue_position(anchor, mouse, size, ui.io().display_size, scale) else {
        return;
    };
    draw_cue(ui, position, size, text);
}

fn draw_cue(ui: &imgui::Ui, position: [f32; 2], size: [f32; 2], text: &str) {
    let end = [position[0] + size[0] + 12., position[1] + size[1] + 8.];
    let list = ui.get_background_draw_list();
    list.add_rect(position, end, ui.style_color(imgui::StyleColor::PopupBg))
        .filled(true)
        .build();
    list.add_text(
        [position[0] + 6., position[1] + 4.],
        ui.style_color(imgui::StyleColor::Text),
        text,
    );
    crate::accessibility::record_widget(
        crate::GuiAccessibleRole::StaticText,
        text,
        [position[0], position[1], end[0], end[1]],
        true,
        false,
    );
}

fn cue_position(
    anchor: [f32; 2],
    mouse: [f32; 2],
    text: [f32; 2],
    display: [f32; 2],
    scale: [f32; 2],
) -> Option<[f32; 2]> {
    if !valid_cue_position(anchor, mouse, text, display, scale) {
        return None;
    }
    let size = [text[0] + 12., text[1] + 8.];
    Some([
        (anchor[0] + 12.).clamp(0., display[0] - size[0]),
        (anchor[1] + 12.).clamp(0., display[1] - size[1]),
    ])
}

fn valid_cue_position(
    anchor: [f32; 2],
    mouse: [f32; 2],
    text: [f32; 2],
    display: [f32; 2],
    scale: [f32; 2],
) -> bool {
    if !anchor
        .into_iter()
        .chain(mouse)
        .chain(text)
        .chain(display)
        .chain(scale)
        .all(f32::is_finite)
    {
        return false;
    }
    if scale.into_iter().any(|value| value <= 0.) {
        return false;
    }
    if (0..2).any(|axis| anchor[axis] < 0. || anchor[axis] >= display[axis]) {
        return false;
    }
    if ((anchor[0] - mouse[0]) * scale[0]).hypot((anchor[1] - mouse[1]) * scale[1]) > 12. {
        return false;
    }
    let size = [text[0] + 12., text[1] + 8.];
    display[0] >= size[0] && display[1] >= size[1]
}

#[cfg(test)]
#[path = "model_pick_cue_tests.rs"]
mod tests;
