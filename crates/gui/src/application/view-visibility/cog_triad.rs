// SPDX-License-Identifier: GPL-2.0-only
//! Render the 3D-projected colored Center of Gravity triad over the part viewport.
use super::types::GuiCogTriad;
use crate::GuiFrameRequest;
use imgui::Ui;

const X_COLOR: [f32; 4] = [0.94, 0.24, 0.24, 1.0];
const Y_COLOR: [f32; 4] = [0.18, 0.84, 0.34, 1.0];
const Z_COLOR: [f32; 4] = [0.22, 0.54, 0.96, 1.0];
const COG_FILL: [f32; 4] = [0.98, 0.84, 0.14, 1.0];
const COG_STROKE: [f32; 4] = [0.10, 0.10, 0.12, 1.0];
const AXIS_THICKNESS: f32 = 2.5;
const SPHERE_RADIUS: f32 = 6.0;

/// Draw the colored Center of Gravity triad when visible on the active document.
pub(crate) fn draw_cog_triad(ui: &Ui, request: &GuiFrameRequest) {
    let view = &request.commands.view_visibility;
    if !view.cog_visible {
        return;
    }
    let Some(triad) = view.cog_triad.as_ref() else {
        return;
    };
    draw_triad(ui, request.layout_scale(), triad);
}

fn draw_triad(ui: &Ui, scale: [f32; 2], triad: &GuiCogTriad) {
    let Some(origin_px) = triad.origin_pixel else {
        return;
    };
    let logical = |pixel: [i32; 2]| [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    let origin = logical(origin_px);
    let list = ui.get_background_draw_list();
    if let Some(x_px) = triad.x_pixel {
        draw_axis(&list, origin, logical(x_px), X_COLOR, "X");
    }
    if let Some(y_px) = triad.y_pixel {
        draw_axis(&list, origin, logical(y_px), Y_COLOR, "Y");
    }
    if let Some(z_px) = triad.z_pixel {
        draw_axis(&list, origin, logical(z_px), Z_COLOR, "Z");
    }
    list.add_circle(origin, SPHERE_RADIUS, COG_FILL)
        .filled(true)
        .build();
    list.add_circle(origin, SPHERE_RADIUS, COG_STROKE)
        .thickness(1.5)
        .build();
}

fn draw_axis(
    list: &imgui::DrawListMut<'_>,
    origin: [f32; 2],
    tip: [f32; 2],
    color: [f32; 4],
    label: &str,
) {
    list.add_line(origin, tip, color)
        .thickness(AXIS_THICKNESS)
        .build();
    let dx = tip[0] - origin[0];
    let dy = tip[1] - origin[1];
    let len = dx.hypot(dy);
    if len <= 6.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let base = [tip[0] - ux * 9.0, tip[1] - uy * 9.0];
    let left = [base[0] + px * 4.5, base[1] + py * 4.5];
    let right = [base[0] - px * 4.5, base[1] - py * 4.5];
    list.add_triangle(tip, left, right, color)
        .filled(true)
        .build();
    list.add_text(
        [tip[0] + ux * 8.0 - 4.0, tip[1] + uy * 8.0 - 6.0],
        color,
        label,
    );
}
