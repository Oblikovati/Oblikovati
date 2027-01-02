// SPDX-License-Identifier: GPL-2.0-only
//! Background draw-list rendering for origin plane selection quads, axes, and labels.
use super::plane_label::PlaneLabel;
use super::{GuiOriginPlaneKind, PickerPlane, origin_axis_rgb, signed_edge};
use crate::GuiCommandState;
use crate::application::document_creation::workspaces::WorkspaceArea;
use imgui::Ui;

pub(super) fn draw_planes(
    ui: &Ui,
    planes: &[PickerPlane],
    hovered: Option<GuiOriginPlaneKind>,
    (scale, area): ([f32; 2], WorkspaceArea),
    state: &GuiCommandState,
) {
    let draw = ui.get_background_draw_list();
    let surface = ui.style_color(imgui::StyleColor::WindowBg);
    let backdrop = reference_backdrop(state, surface);
    let source = [(area.left + area.right) / 2., (area.top + area.bottom) / 2.];
    draw.with_clip_rect([area.left, area.top], [area.right, area.bottom], || {
        draw_plane_quads(&draw, planes, hovered, (surface[0] > 0.5, backdrop));
        draw_plane_axes(&draw, &state.origin_axes, scale);
        draw_plane_labels(ui, &draw, source, planes, hovered);
    });
}

fn draw_plane_quads(
    draw: &imgui::DrawListMut<'_>,
    planes: &[PickerPlane],
    hovered: Option<GuiOriginPlaneKind>,
    (light, backdrop): (bool, [f32; 3]),
) {
    for pass in [false, true] {
        for plane in planes.iter().filter(|p| (hovered == Some(p.kind)) == pass) {
            let [fill, edge] = plane_style(plane.kind, light, pass, hovered.is_some(), backdrop);
            let width = if pass { 3.0 } else { 1.5 };
            draw_quad(draw, plane.corners, fill, edge, width);
        }
    }
}

fn draw_plane_axes(
    draw: &imgui::DrawListMut<'_>,
    axes: &[crate::application::workspace_layout::browser_origin::GuiOriginAxis],
    scale: [f32; 2],
) {
    let logical = |p: [i32; 2]| [p[0] as f32 / scale[0], p[1] as f32 / scale[1]];
    for axis in axes {
        if let Some([r, g, b]) = origin_axis_rgb(axis.label) {
            draw.add_line(
                logical(axis.ends[0]),
                logical(axis.ends[1]),
                [r, g, b, 0.90],
            )
            .thickness(1.75)
            .build();
        }
    }
}

fn draw_plane_labels(
    ui: &Ui,
    draw: &imgui::DrawListMut<'_>,
    source: [f32; 2],
    planes: &[PickerPlane],
    hovered: Option<GuiOriginPlaneKind>,
) {
    for plane in planes {
        if let Some(label) = &plane.label {
            let border = (hovered == Some(plane.kind)).then(|| {
                let [r, g, b] = plane.kind.tint_rgb();
                [r, g, b, 1.0]
            });
            draw_label(ui, draw, source, (plane.kind.label(), label), border);
        }
    }
}

fn reference_backdrop(state: &GuiCommandState, [r, g, b, _]: [f32; 4]) -> [f32; 3] {
    use oblikovati_viewport::ViewportBackground;
    match state.color_scheme.as_ref().map(|s| s.background()) {
        Some(ViewportBackground::Solid(rgb)) => rgb.map(|c| f32::from(c) / 255.),
        Some(ViewportBackground::VerticalGradient { top, bottom }) => {
            std::array::from_fn(|a| (f32::from(top[a]) + f32::from(bottom[a])) / 510.)
        }
        None => [r, g, b],
    }
}

fn display_fill_alpha([r, g, b, opacity]: [f32; 4], backdrop: [f32; 3]) -> f32 {
    use crate::color_scheme_state::linear_channel;
    // The design opacity is authored in display RGB. Calibrate its dominant
    // channel against the backdrop before the renderer blends in linear light.
    let Some((base, ink)) = backdrop
        .into_iter()
        .zip([r, g, b])
        .max_by(|(a, b), (c, d)| (b - a).abs().total_cmp(&(d - c).abs()))
    else {
        return opacity;
    };
    let range = linear_channel(ink) - linear_channel(base);
    if range.abs() < f32::EPSILON {
        return opacity;
    }
    let display_mix = base + (ink - base) * opacity;
    ((linear_channel(display_mix) - linear_channel(base)) / range).clamp(0., 1.)
}

fn draw_label(
    ui: &Ui,
    draw: &imgui::DrawListMut<'_>,
    source: [f32; 2],
    (text, label): (&str, &PlaneLabel),
    border: Option<[f32; 4]>,
) {
    let opacity = if border.is_some() { 1.0 } else { label.opacity };
    let mut backing = ui.style_color(imgui::StyleColor::PopupBg);
    backing[3] = opacity;
    let footprint = label.footprint();
    draw.add_polyline(footprint.to_vec(), backing)
        .filled(true)
        .build();
    if let Some(border) = border {
        draw_closed_loop(draw, footprint, border, 1.5);
    }
    draw_label_text(ui, draw, source, (text, label), opacity);
}

fn draw_label_text(
    ui: &Ui,
    draw: &imgui::DrawListMut<'_>,
    source: [f32; 2],
    (text, label): (&str, &PlaneLabel),
    opacity: f32,
) {
    let mut ink = ui.style_color(imgui::StyleColor::Text);
    ink[3] *= opacity;
    crate::widget_abi::projected_background_text(ui, draw, source, ink, text, |p| label.point(p));
}

fn draw_closed_loop(
    draw: &imgui::DrawListMut<'_>,
    pts: [[f32; 2]; 4],
    color: [f32; 4],
    thickness: f32,
) {
    draw.add_polyline(vec![pts[0], pts[1], pts[2], pts[3], pts[0]], color)
        .thickness(thickness)
        .build();
}

fn plane_style(
    kind: GuiOriginPlaneKind,
    light: bool,
    is_hovered: bool,
    any_hovered: bool,
    backdrop: [f32; 3],
) -> [[f32; 4]; 2] {
    let [r, g, b] = kind.tint_rgb();
    let alpha = plane_fill_opacity(is_hovered, any_hovered, light);
    let fill = [r, g, b, display_fill_alpha([r, g, b, alpha], backdrop)];
    let edge = plane_edge_color([r, g, b], is_hovered, any_hovered);
    [fill, edge]
}

fn plane_fill_opacity(is_hovered: bool, any_hovered: bool, light: bool) -> f32 {
    match (is_hovered, any_hovered, light) {
        (true, _, true) => 0.30,
        (true, _, false) => 0.34,
        (false, true, true) => 0.08,
        (false, true, false) => 0.10,
        (false, false, true) => 0.12,
        (false, false, false) => 0.14,
    }
}

fn plane_edge_color([r, g, b]: [f32; 3], is_hovered: bool, any_hovered: bool) -> [f32; 4] {
    if is_hovered {
        [
            r + (1. - r) * 0.35,
            g + (1. - g) * 0.35,
            b + (1. - b) * 0.35,
            1.0,
        ]
    } else if any_hovered {
        [r, g, b, 0.55]
    } else {
        [r, g, b, 0.92]
    }
}

fn draw_quad(
    draw: &imgui::DrawListMut<'_>,
    mut corners: [[f32; 2]; 4],
    fill: [f32; 4],
    edge: [f32; 4],
    thickness: f32,
) {
    // The antialias fringe assumes clockwise winding in screen coordinates.
    if signed_edge(corners[0], corners[1], corners[2]) < 0. {
        corners.reverse();
    }
    draw.add_polyline(corners.to_vec(), fill)
        .filled(true)
        .build();
    draw_closed_loop(draw, corners, edge, thickness);
}
