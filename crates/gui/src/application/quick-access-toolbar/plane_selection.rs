// SPDX-License-Identifier: GPL-2.0-only
//! Choosing an origin plane to sketch on: Start 2D Sketch, or Extrude with nothing to extrude.
#[path = "plane_label.rs"]
mod plane_label;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, MouseCursor, Ui};
use plane_label::PlaneLabel;

/// Canonical RGB colors for the three origin axes (`X` = Red, `Y` = Green, `Z` = Blue).
pub(crate) fn origin_axis_rgb(label: &str) -> Option<[f32; 3]> {
    match label {
        "X Axis" => Some([0.92, 0.22, 0.22]),
        "Y Axis" => Some([0.20, 0.80, 0.30]),
        "Z Axis" => Some([0.24, 0.54, 0.96]),
        _ => None,
    }
}

/// Fill, border, and border thickness for a browser-visible or highlighted origin plane.
pub(crate) fn origin_plane_browser_style(
    kind: GuiOriginPlaneKind,
    highlighted: bool,
) -> ([f32; 4], [f32; 4], f32) {
    let [r, g, b] = kind.tint_rgb();
    if highlighted {
        let lift = |c: f32| c + (1. - c) * 0.3;
        ([r, g, b, 0.34], [lift(r), lift(g), lift(b), 1.0], 2.5)
    } else {
        ([r, g, b, 0.16], [r, g, b, 0.85], 1.25)
    }
}

/// Color and thickness for a browser-visible or highlighted origin axis.
pub(crate) fn origin_axis_browser_style(label: &str, highlighted: bool) -> Option<([f32; 4], f32)> {
    let [r, g, b] = origin_axis_rgb(label)?;
    if highlighted {
        let lift = |c: f32| c + (1. - c) * 0.25;
        Some(([lift(r), lift(g), lift(b), 1.0], 3.0))
    } else {
        Some(([r, g, b, 0.95], 2.0))
    }
}

/// One origin plane; each is a sketch plane the owner can start on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiOriginPlaneKind {
    Xy,
    Xz,
    Yz,
}
impl GuiOriginPlaneKind {
    pub(crate) fn work_reference(self) -> &'static str {
        use oblikovati_api::types::{WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_YZ_PLANE};
        match self {
            Self::Xy => WORK_REF_XY_PLANE,
            Self::Xz => WORK_REF_XZ_PLANE,
            Self::Yz => WORK_REF_YZ_PLANE,
        }
    }

    /// Name the plane as the browser does; example: `GuiOriginPlaneKind::Xy.label()`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY Plane",
            Self::Xz => "XZ Plane",
            Self::Yz => "YZ Plane",
        }
    }

    /// RGB tint matching the plane's normal axis (`YZ` = Red/X, `XZ` = Green/Y, `XY` = Blue/Z).
    pub(crate) fn tint_rgb(self) -> [f32; 3] {
        match self {
            Self::Yz => [0.92, 0.24, 0.24],
            Self::Xz => [0.20, 0.80, 0.32],
            Self::Xy => [0.24, 0.54, 0.96],
        }
    }
}
/// A plane's outline in window pixels, projected by the owner's current camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiOriginPlane {
    pub kind: GuiOriginPlaneKind,
    pub corners: [[i32; 2]; 4],
    /// Scene-sized outline for an automatically resized browser datum.
    pub automatic_corners: [[i32; 2]; 4],
    /// Scene-sized outline used while choosing a sketch plane.
    pub picker_corners: [[i32; 2]; 4],
}
/// Whether the display is up; while it is, Start 2D Sketch stays highlighted on the ribbon.
#[derive(Default)]
pub(crate) struct PlaneSelection {
    pub active: bool,
}
impl PlaneSelection {
    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        if state.document.is_none()
            || state.origin_planes.is_empty()
            || state.authoring == crate::GuiAuthoringContext::Sketch
            || state.active_spatial_sketch.is_some()
        {
            self.active = false;
        }
    }

    pub(crate) fn take_browser_choice(
        &mut self,
        workspace: &mut crate::application::workspace_layout::WorkspaceLayout,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.active
            && let Some(plane) = workspace.take_selected_origin_plane()
        {
            self.active = false;
            actions.push(GuiShellAction::StartSketchOn(plane));
        }
    }

    /// Draw the planes and take a choice; Escape closes without starting anything.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        scale: [f32; 2],
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state);
        if !self.active {
            return;
        }
        let planes: Vec<PickerPlane> = state
            .origin_planes
            .iter()
            .map(|plane| PickerPlane::projected(ui, plane, scale, area, state))
            .collect();
        let (hovered, chosen) = plane_interaction_over_workspace(ui, &planes, area);
        if hovered.is_some() {
            ui.set_mouse_cursor(Some(MouseCursor::Hand));
        }
        draw_planes(ui, &planes, hovered, scale, area, state);
        if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            self.active = false;
            return;
        }
        if let Some((point, origin_plane)) = chosen {
            actions.push(GuiShellAction::StartSketchAt {
                document: state.document.unwrap(),
                pixel: [(point[0] * scale[0]) as i32, (point[1] * scale[1]) as i32],
                origin_plane,
            });
        }
    }
}
type PlaneClick = ([f32; 2], Option<GuiOriginPlaneKind>);

/// A clear window over the document area owns hover and clicks so the view never reads them.
fn plane_interaction_over_workspace(
    ui: &Ui,
    planes: &[PickerPlane],
    area: WorkspaceArea,
) -> (Option<GuiOriginPlaneKind>, Option<PlaneClick>) {
    crate::widget_abi::window_geometry(
        ui,
        [area.left, area.top],
        [area.right - area.left, area.bottom - area.top],
        imgui::Condition::Always,
    );
    ui.window("##plane-selection")
        .flags(
            imgui::WindowFlags::NO_DECORATION
                | imgui::WindowFlags::NO_BACKGROUND
                | imgui::WindowFlags::NO_MOVE
                | imgui::WindowFlags::NO_SAVED_SETTINGS
                | imgui::WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS,
        )
        .build(|| {
            if !ui.is_window_hovered() {
                return (None, None);
            }
            let pointer = ui.io().mouse_pos;
            let hovered = chosen_plane(planes, pointer);
            let clicked = ui
                .is_mouse_clicked(MouseButton::Left)
                .then_some((pointer, hovered));
            (hovered, clicked)
        })
        .unwrap_or((None, None))
}
struct PickerPlane {
    corners: [[f32; 2]; 4],
    kind: GuiOriginPlaneKind,
    label: Option<PlaneLabel>,
}

impl PickerPlane {
    fn projected(
        ui: &Ui,
        plane: &GuiOriginPlane,
        scale: [f32; 2],
        area: WorkspaceArea,
        state: &GuiCommandState,
    ) -> Self {
        let corners = plane
            .picker_corners
            .map(|corner| [corner[0] as f32 / scale[0], corner[1] as f32 / scale[1]]);
        let facing = state.view_axes.map_or(1., |axes| match plane.kind {
            GuiOriginPlaneKind::Xy => axes.toward[2],
            GuiOriginPlaneKind::Xz => axes.toward[1],
            GuiOriginPlaneKind::Yz => axes.toward[0],
        });
        let [width, height] = ui.calc_text_size(plane.kind.label());
        let label = PlaneLabel::place(corners, [width + 8., height + 4.], facing, area);
        Self {
            corners,
            kind: plane.kind,
            label,
        }
    }
}

fn draw_planes(
    ui: &Ui,
    planes: &[PickerPlane],
    hovered: Option<GuiOriginPlaneKind>,
    scale: [f32; 2],
    workspace: WorkspaceArea,
    state: &GuiCommandState,
) {
    // The background list clips at the viewport perimeter and also runs beneath the HUD.
    let draw = ui.get_background_draw_list();
    let surface = ui.style_color(imgui::StyleColor::WindowBg);
    let light = surface[0] > 0.5;
    let backdrop = reference_backdrop(state, surface);
    let source = [
        (workspace.left + workspace.right) / 2.,
        (workspace.top + workspace.bottom) / 2.,
    ];
    let logical = |pixel: [i32; 2]| [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    draw.with_clip_rect(
        [workspace.left, workspace.top],
        [workspace.right, workspace.bottom],
        || {
            // Draw non-hovered planes first, then the hovered plane on top so its highlight pops.
            for pass_hovered in [false, true] {
                for plane in planes {
                    let is_hovered = hovered == Some(plane.kind);
                    if is_hovered != pass_hovered {
                        continue;
                    }
                    let [fill, edge] =
                        plane_style(plane.kind, light, is_hovered, hovered.is_some(), backdrop);
                    let thickness = if is_hovered { 3.0 } else { 1.5 };
                    draw_quad(&draw, plane.corners, fill, edge, thickness);
                }
            }
            for axis in &state.origin_axes {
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
            for plane in planes {
                if let Some(label) = &plane.label {
                    let is_hovered = hovered == Some(plane.kind);
                    let border = is_hovered.then(|| {
                        let [r, g, b] = plane.kind.tint_rgb();
                        [r, g, b, 1.0]
                    });
                    draw_label(ui, &draw, source, plane.kind.label(), label, border);
                }
            }
        },
    );
}

fn reference_backdrop(state: &GuiCommandState, [r, g, b, _]: [f32; 4]) -> [f32; 3] {
    use oblikovati_viewport::ViewportBackground;
    match state
        .color_scheme
        .as_ref()
        .map(|scheme| scheme.background())
    {
        Some(ViewportBackground::Solid(rgb)) => rgb.map(|channel| f32::from(channel) / 255.),
        Some(ViewportBackground::VerticalGradient { top, bottom }) => {
            std::array::from_fn(|axis| (f32::from(top[axis]) + f32::from(bottom[axis])) / 510.)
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
    text: &str,
    label: &PlaneLabel,
    highlight_border: Option<[f32; 4]>,
) {
    let mut backing = ui.style_color(imgui::StyleColor::PopupBg);
    let opacity = if highlight_border.is_some() {
        1.0
    } else {
        label.opacity
    };
    backing[3] = opacity;
    let footprint = label.footprint();
    draw.add_polyline(footprint.to_vec(), backing)
        .filled(true)
        .build();
    if let Some(border) = highlight_border {
        draw.add_polyline(
            [
                footprint[0],
                footprint[1],
                footprint[2],
                footprint[3],
                footprint[0],
            ]
            .to_vec(),
            border,
        )
        .thickness(1.5)
        .build();
    }
    let mut ink = ui.style_color(imgui::StyleColor::Text);
    ink[3] *= opacity;
    crate::widget_abi::projected_background_text(ui, draw, source, ink, text, |point| {
        label.point(point)
    });
}

fn plane_style(
    kind: GuiOriginPlaneKind,
    light: bool,
    is_hovered: bool,
    any_hovered: bool,
    backdrop: [f32; 3],
) -> [[f32; 4]; 2] {
    let [r, g, b] = kind.tint_rgb();
    let base_opacity = if is_hovered {
        if light { 0.30 } else { 0.34 }
    } else if any_hovered {
        if light { 0.08 } else { 0.10 }
    } else if light {
        0.12
    } else {
        0.14
    };
    let fill_alpha = display_fill_alpha([r, g, b, base_opacity], backdrop);
    let fill = [r, g, b, fill_alpha];
    let edge = if is_hovered {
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
    };
    [fill, edge]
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
    draw.add_polyline(
        [corners[0], corners[1], corners[2], corners[3], corners[0]].to_vec(),
        edge,
    )
    .thickness(thickness)
    .build();
}
/// Prefer the rendered label among overlaps, then pick the most face-on surface.
fn chosen_plane(planes: &[PickerPlane], pointer: [f32; 2]) -> Option<GuiOriginPlaneKind> {
    if let Some(plane) = planes
        .iter()
        .find(|plane| plane.label.is_some_and(|label| label.contains(pointer)))
    {
        return Some(plane.kind);
    }
    planes
        .iter()
        .filter(|plane| inside(&plane.corners, pointer))
        .map(|plane| (plane.kind, area(&plane.corners)))
        .filter(|&(_, area)| area > 1.)
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(kind, _)| kind)
}
fn signed_edge(from: [f32; 2], to: [f32; 2], at: [f32; 2]) -> f32 {
    (to[0] - from[0]) * (at[1] - from[1]) - (to[1] - from[1]) * (at[0] - from[0])
}
/// Inside a convex outline: on the same side of all four edges.
pub(crate) fn inside(corners: &[[f32; 2]; 4], at: [f32; 2]) -> bool {
    let signs: Vec<f32> = (0..4)
        .map(|index| signed_edge(corners[index], corners[(index + 1) % 4], at))
        .collect();
    signs.iter().all(|sign| *sign >= 0.) || signs.iter().all(|sign| *sign <= 0.)
}
pub(crate) fn area(corners: &[[f32; 2]; 4]) -> f32 {
    let mut twice = 0.;
    for index in 0..4 {
        let (a, b) = (corners[index], corners[(index + 1) % 4]);
        twice += a[0] * b[1] - b[0] * a[1];
    }
    twice.abs() * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::document_sketch::DocumentSketchId;

    #[test]
    fn synchronize_retires_picker_when_entering_spatial_sketch() {
        let mut state = GuiCommandState {
            document: Some(1),
            authoring: crate::GuiAuthoringContext::Part,
            origin_planes: vec![GuiOriginPlane {
                kind: GuiOriginPlaneKind::Xy,
                automatic_corners: [[0, 0], [10, 0], [10, 10], [0, 10]],
                corners: [[0, 0], [10, 0], [10, 10], [0, 10]],
                picker_corners: [[0, 0], [10, 0], [10, 10], [0, 10]],
            }],
            ..Default::default()
        };
        let mut selection = PlaneSelection { active: true };
        selection.synchronize(&state);
        assert!(selection.active);

        state.active_spatial_sketch = Some(DocumentSketchId(7));
        selection.synchronize(&state);
        assert!(!selection.active);
    }

    #[test]
    fn origin_planes_and_axes_use_distinct_rgb_colors() {
        let [yr, yg, yb] = GuiOriginPlaneKind::Yz.tint_rgb();
        assert!(yr > yg && yr > yb, "YZ Plane should be red-tinted");
        let [xr, xg, xb] = GuiOriginPlaneKind::Xz.tint_rgb();
        assert!(xg > xr && xg > xb, "XZ Plane should be green-tinted");
        let [zr, zg, zb] = GuiOriginPlaneKind::Xy.tint_rgb();
        assert!(zb > zr && zb > zg, "XY Plane should be blue-tinted");

        let [ax_r, ax_g, ax_b] = origin_axis_rgb("X Axis").unwrap();
        assert!(ax_r > ax_g && ax_r > ax_b, "X Axis should be red");
        let [ay_r, ay_g, ay_b] = origin_axis_rgb("Y Axis").unwrap();
        assert!(ay_g > ay_r && ay_g > ay_b, "Y Axis should be green");
        let [az_r, az_g, az_b] = origin_axis_rgb("Z Axis").unwrap();
        assert!(az_b > az_r && az_b > az_g, "Z Axis should be blue");
        assert!(origin_axis_rgb("Other").is_none());

        let (idle_fill, _, idle_w) = origin_plane_browser_style(GuiOriginPlaneKind::Xy, false);
        let (hi_fill, _, hi_w) = origin_plane_browser_style(GuiOriginPlaneKind::Xy, true);
        assert!(hi_fill[3] > idle_fill[3] && hi_w > idle_w);
    }
}
