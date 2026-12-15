// SPDX-License-Identifier: GPL-2.0-only
//! Red degrees-of-freedom display arrows and canvas context menu toggle for 2D sketches.
use crate::declarative::view_models::sketch::GuiFreedomIndicatorKind as FreedomIndicatorKind;
use crate::{GuiCommandState, GuiFrameRequest, GuiInspectAction, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;

/// One degrees-of-freedom indicator on the active edited sketch.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFreedomIndicator {
    pub entity: SketchEntityId,
    pub kind: FreedomIndicatorKind,
    pub position: [f64; 2],
    pub axes: Vec<[f64; 2]>,
    pub pixel: Option<[i32; 2]>,
    pub screen_axes: Vec<[f32; 2]>,
}

const FREEDOM_RED: [f32; 4] = [0.90, 0.14, 0.14, 1.0];
const ARROW_HALF_LEN: f32 = 13.0;
const ARROW_HEAD_LEN: f32 = 5.0;
const ARROW_HEAD_WING: f32 = 3.5;
const ARROW_THICKNESS: f32 = 2.0;
const ROTATION_RADIUS: f32 = 11.0;
const ROTATION_SEGMENTS: usize = 12;

/// Offer Show/Hide All Degrees of Freedom in the sketch canvas context menu.
pub(crate) fn context_menu_row(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let label = if state.degrees_of_freedom_shown {
        "Hide All Degrees of Freedom"
    } else {
        "Show All Degrees of Freedom"
    };
    let action = GuiShellAction::Inspect(GuiInspectAction::SetDegreesOfFreedomShown(
        !state.degrees_of_freedom_shown,
    ));
    if ui
        .menu_item_config(label)
        .enabled(action.enabled(state))
        .build()
    {
        actions.push(action);
    }
}

/// Draw projected red translation and rotation indicators on the background draw list.
pub(crate) fn draw_freedom_indicators(ui: &Ui, request: &GuiFrameRequest) {
    if !request.commands.degrees_of_freedom_shown || request.commands.freedom_indicators.is_empty()
    {
        return;
    }
    let scale = request.layout_scale();
    let list = ui.get_background_draw_list();
    for indicator in &request.commands.freedom_indicators {
        let Some(pixel) = indicator.pixel else {
            continue;
        };
        let center = [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
        match indicator.kind {
            FreedomIndicatorKind::Translation => {
                draw_translation(&list, center, &indicator.screen_axes);
            }
            FreedomIndicatorKind::Rotation => {
                let axis = indicator
                    .screen_axes
                    .first()
                    .copied()
                    .unwrap_or([0.0, -1.0]);
                draw_rotation(&list, center, axis);
            }
        }
    }
}

fn draw_translation(list: &imgui::DrawListMut<'_>, center: [f32; 2], axes: &[[f32; 2]]) {
    for &[dx, dy] in axes {
        let len = dx.hypot(dy);
        if !len.is_finite() || len <= 1e-4 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let start = [
            center[0] - ux * ARROW_HALF_LEN,
            center[1] - uy * ARROW_HALF_LEN,
        ];
        let end = [
            center[0] + ux * ARROW_HALF_LEN,
            center[1] + uy * ARROW_HALF_LEN,
        ];
        list.add_line(start, end, FREEDOM_RED)
            .thickness(ARROW_THICKNESS)
            .build();
        draw_arrowhead(list, end, [ux, uy]);
        draw_arrowhead(list, start, [-ux, -uy]);
    }
}

fn draw_rotation(list: &imgui::DrawListMut<'_>, center: [f32; 2], axis: [f32; 2]) {
    let base_angle = axis[1].atan2(axis[0]);
    let half_sweep = 70.0_f32.to_radians();
    let start_angle = base_angle - half_sweep;
    let end_angle = base_angle + half_sweep;
    let mut prev = arc_point(center, start_angle);
    for step in 1..=ROTATION_SEGMENTS {
        let t = step as f32 / ROTATION_SEGMENTS as f32;
        let angle = start_angle + (end_angle - start_angle) * t;
        let next = arc_point(center, angle);
        list.add_line(prev, next, FREEDOM_RED)
            .thickness(ARROW_THICKNESS)
            .build();
        prev = next;
    }
    let start_pt = arc_point(center, start_angle);
    let end_pt = arc_point(center, end_angle);
    draw_arrowhead(list, end_pt, [-end_angle.sin(), end_angle.cos()]);
    draw_arrowhead(list, start_pt, [start_angle.sin(), -start_angle.cos()]);
}

fn arc_point(center: [f32; 2], angle: f32) -> [f32; 2] {
    [
        center[0] + ROTATION_RADIUS * angle.cos(),
        center[1] + ROTATION_RADIUS * angle.sin(),
    ]
}

fn draw_arrowhead(list: &imgui::DrawListMut<'_>, tip: [f32; 2], dir: [f32; 2]) {
    let [ux, uy] = dir;
    let px = -uy;
    let py = ux;
    let base = [tip[0] - ux * ARROW_HEAD_LEN, tip[1] - uy * ARROW_HEAD_LEN];
    let left = [
        base[0] + px * ARROW_HEAD_WING,
        base[1] + py * ARROW_HEAD_WING,
    ];
    let right = [
        base[0] - px * ARROW_HEAD_WING,
        base[1] - py * ARROW_HEAD_WING,
    ];
    list.add_triangle(tip, left, right, FREEDOM_RED)
        .filled(true)
        .build();
}
