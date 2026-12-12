// SPDX-License-Identifier: GPL-2.0-only
//! Distance A drag for a certified numerical extrusion preview.
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiParameterEngineering, widget_abi};
use imgui::{Condition, MouseButton, StyleColor, WindowFlags};
use oblikovati_model::quantity::{Dimension, Quantity};

const SIDE: f32 = 18.;
const WINDOW: &str = "##extrude-distance-manipulator";
const MIN_ARROW_AXIS_PX: f32 = 1e-3; // tol:screen-px guard against zero-length projected axis
const END_ON_MIN_AXIS_SQ_PX: f32 = 64.;
const SECONDARY_MIN_AXIS_SQ_PX: f32 = 16.;
const END_ON_GUIDE_LENGTH_PX: f32 = 48.;

/// The authored axis and its current viewport projection, in framebuffer pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuiExtrudeHandle {
    pub axis: [[f64; 3]; 2],
    pub pixels: Option<[[i32; 2]; 2]>,
    pub depth_ratio: f64,
    /// Optional opposing axis for Symmetric / Asymmetric extrusion direction arrows (#4193).
    pub secondary_axis: Option<[[f64; 3]; 2]>,
    pub secondary_pixels: Option<[[i32; 2]; 2]>,
}

impl GuiExtrudeHandle {
    /// Construct the unprojected control from start and end axis endpoints.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiExtrudeHandle;
    /// let handle = GuiExtrudeHandle::new([[0., 0., 0.], [0., 0., 1.]]);
    /// assert!(handle.pixels.is_none());
    /// ```
    pub fn new(axis: [[f64; 3]; 2]) -> Self {
        Self {
            axis,
            pixels: None,
            depth_ratio: 1.,
            secondary_axis: None,
            secondary_pixels: None,
        }
    }

    /// Attach an opposing direction axis for Symmetric or Asymmetric previews (#4193).
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiExtrudeHandle;
    /// let handle = GuiExtrudeHandle::new([[0., 0., 0.], [0., 0., 1.]])
    ///     .with_secondary(Some([[0., 0., 0.], [0., 0., -1.]]));
    /// assert!(handle.secondary_axis.is_some());
    /// ```
    pub fn with_secondary(mut self, secondary_axis: Option<[[f64; 3]; 2]>) -> Self {
        self.secondary_axis = secondary_axis;
        self
    }
}

#[derive(Default)]
pub(crate) struct DistanceHandle {
    drag: Option<Drag>,
}

struct Drag {
    session: (u64, u64),
    points: [[f32; 2]; 2],
    pointer: [f32; 2],
    depth_ratio: f64,
    engineering: GuiParameterEngineering,
    last: String,
}

type ProjectedHandle<'a> = ([[f32; 2]; 2], f64, &'a GuiParameterEngineering);

impl DistanceHandle {
    pub(crate) fn draw(
        &mut self,
        ui: &imgui::Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
    ) -> Option<String> {
        let session = (state.document?, state.document_generation?);
        self.reset_stale_drag(session);
        let proj = cleared_projection(ui, state, area);
        let points = self.active_points(proj.as_ref())?;
        if self.drag.is_none() && !in_workspace(points[1], area) {
            return None;
        }
        let label = dimension_label(state, self.drag.as_ref());
        let arrow_points = proj.as_ref().map_or(points, |(p, _, _)| *p);
        draw_handle_overlay(ui, state, arrow_points, &label, self.drag.is_some());
        self.interact_handle_tip(ui, session, points[1], proj, label)
    }

    fn reset_stale_drag(&mut self, session: (u64, u64)) {
        if self.drag.as_ref().is_some_and(|d| d.session != session) {
            self.drag = None;
        }
    }

    fn active_points(&self, proj: Option<&ProjectedHandle<'_>>) -> Option<[[f32; 2]; 2]> {
        self.drag
            .as_ref()
            .map(|drag| drag.points)
            .or_else(|| proj.map(|(points, _, _)| *points))
    }

    fn interact_handle_tip(
        &mut self,
        ui: &imgui::Ui,
        session: (u64, u64),
        tip: [f32; 2],
        proj: Option<ProjectedHandle<'_>>,
        label: String,
    ) -> Option<String> {
        handle_window(ui, tip, || self.step_drag(ui, session, proj, label)).flatten()
    }

    fn step_drag(
        &mut self,
        ui: &imgui::Ui,
        session: (u64, u64),
        proj: Option<ProjectedHandle<'_>>,
        label: String,
    ) -> Option<String> {
        widget_abi::button(ui, "##distance-a-tip", [SIDE; 2]);
        self.begin_drag_if_activated(ui, session, proj, label);
        let changed = self.drag.as_mut().and_then(|d| d.update(ui.io().mouse_pos));
        if !ui.is_mouse_down(MouseButton::Left) {
            self.drag = None;
        }
        changed
    }

    fn begin_drag_if_activated(
        &mut self,
        ui: &imgui::Ui,
        session: (u64, u64),
        proj: Option<ProjectedHandle<'_>>,
        label: String,
    ) {
        if !ui.is_item_activated() {
            return;
        }
        if let Some((points, ratio, eng)) = proj {
            let drag = Drag::begin(session, points, ui.io().mouse_pos, ratio, eng, label);
            self.drag = Some(drag);
        }
    }
}

fn cleared_projection<'a>(
    ui: &imgui::Ui,
    state: &'a GuiCommandState,
    area: WorkspaceArea,
) -> Option<ProjectedHandle<'a>> {
    let (points, ratio, engineering) = projection(ui, state)?;
    let cleared = clear_properties_panel(points, area, ui.window_pos(), ui.window_size())?;
    Some((cleared, ratio, engineering))
}

fn draw_handle_overlay(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    arrow_points: [[f32; 2]; 2],
    label: &str,
    dragging: bool,
) {
    let unit = state
        .document_units
        .as_ref()
        .map_or("", |units| units.length_unit.as_str());
    let caption = format!("A {label} {unit}");
    let accent = crate::theme::selection_accent(ui);
    {
        let _mono = crate::ui_scale::mono_micro_font(ui);
        widget_abi::foreground_dimension(ui, arrow_points, accent, &caption);
    }
    draw_foreground_arrows(ui, state, arrow_points, accent, dragging);
}

fn draw_foreground_arrows(
    ui: &imgui::Ui,
    state: &GuiCommandState,
    arrow_points: [[f32; 2]; 2],
    accent: [f32; 4],
    dragging: bool,
) {
    let draw = ui.get_foreground_draw_list();
    draw_direction_arrowhead(&draw, arrow_points[0], arrow_points[1], accent, dragging);
    // Share the single foreground DrawListMut lock across primary and secondary arrows (#4345).
    if let Some(secondary) = secondary_projection(ui, state) {
        draw.add_line(secondary[0], secondary[1], accent)
            .thickness(2.0)
            .build();
        draw_direction_arrowhead(&draw, secondary[0], secondary[1], accent, false);
    }
}

fn projection<'a>(ui: &imgui::Ui, state: &'a GuiCommandState) -> Option<ProjectedHandle<'a>> {
    let draft = state.extrude_draft_preview.as_ref()?;
    let validation = state.extrude_distance_validation.as_ref()?;
    if validation.distance != draft.distance {
        return None;
    }
    let handle = state.extrude_handle?;
    let engineering = validation.engineering.as_ref()?;
    let points = scale_pixels(handle.pixels?, ui.io().display_framebuffer_scale);
    let (points, ratio) = stabilize_end_on_axis(points, handle.depth_ratio);
    Some((points, ratio, engineering))
}

fn scale_pixels(pixels: [[i32; 2]; 2], scale: [f32; 2]) -> [[f32; 2]; 2] {
    pixels.map(|[x, y]| [x as f32 / scale[0], y as f32 / scale[1]])
}

fn stabilize_end_on_axis(mut points: [[f32; 2]; 2], depth_ratio: f64) -> ([[f32; 2]; 2], f64) {
    let axis = delta(points[1], points[0]);
    if dot(axis, axis) >= END_ON_MIN_AXIS_SQ_PX {
        return (points, depth_ratio);
    }
    // An end-on view has no useful projected axis. Keep a vertical drag guide at the cap.
    points[0] = [points[1][0], points[1][1] + END_ON_GUIDE_LENGTH_PX];
    (points, 1.)
}

impl Drag {
    fn begin(
        session: (u64, u64),
        points: [[f32; 2]; 2],
        pointer: [f32; 2],
        depth_ratio: f64,
        engineering: &GuiParameterEngineering,
        last: String,
    ) -> Self {
        Self {
            session,
            points,
            pointer,
            depth_ratio,
            engineering: engineering.clone(),
            last,
        }
    }

    fn update(&mut self, pointer: [f32; 2]) -> Option<String> {
        let change = delta(pointer, self.pointer);
        let axis = delta(self.points[1], self.points[0]);
        let fraction = 1. + f64::from(dot(change, axis) / dot(axis, axis));
        // Undo perspective foreshortening before applying the distance ratio.
        let depth = self.depth_ratio + (1. - self.depth_ratio) * fraction;
        if depth <= 0. {
            return None;
        }
        let length = self.engineering.nominal.value * fraction / depth;
        if !length.is_finite() || length <= 0. {
            return None;
        }
        let text = numeric_distance(&self.engineering, length);
        if text == self.last || text.parse::<f64>().is_ok_and(|value| value <= 0.) {
            return None;
        }
        self.last.clone_from(&text);
        Some(text)
    }
}

fn numeric_distance(source: &GuiParameterEngineering, length: f64) -> String {
    let length = source
        .units
        .to_preferred(Quantity::new(length, Dimension::Length));
    format!("{length:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

fn dimension_label(state: &GuiCommandState, drag: Option<&Drag>) -> String {
    drag.map(|drag| drag.last.clone())
        .or_else(|| {
            let source = state
                .extrude_distance_validation
                .as_ref()?
                .engineering
                .as_ref()?;
            Some(numeric_distance(source, source.nominal.value))
        })
        .unwrap_or_default()
}

fn handle_window<T>(ui: &imgui::Ui, tip: [f32; 2], draw: impl FnOnce() -> T) -> Option<T> {
    let origin = tip.map(|value| value - SIDE / 2.);
    let _min = widget_abi::window_min_size(ui, [1.; 2]);
    let _padding = widget_abi::window_padding(ui, [0.; 2]);
    let _color = widget_abi::push_style_color(ui, StyleColor::Button, [0.; 4]);
    let _hover = widget_abi::push_style_color(ui, StyleColor::ButtonHovered, [0.; 4]);
    let _active = widget_abi::push_style_color(ui, StyleColor::ButtonActive, [0.; 4]);
    widget_abi::window_geometry(ui, origin, [SIDE; 2], Condition::Always);
    ui.window(WINDOW)
        .flags(
            WindowFlags::NO_DECORATION
                | WindowFlags::NO_BACKGROUND
                | WindowFlags::NO_SAVED_SETTINGS
                | WindowFlags::NO_DOCKING
                | WindowFlags::NO_NAV
                | WindowFlags::NO_FOCUS_ON_APPEARING
                | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS,
        )
        .build(draw)
}

fn clear_properties_panel(
    points: [[f32; 2]; 2],
    area: WorkspaceArea,
    [ox, oy]: [f32; 2],
    [w, h]: [f32; 2],
) -> Option<[[f32; 2]; 2]> {
    let [x, y] = points[1];
    let pad = SIDE / 2. + 4.;
    let bounds = [ox - pad, oy - pad, ox + w + pad, oy + h + pad];
    if !(bounds[0]..bounds[2]).contains(&x) || !(bounds[1]..bounds[3]).contains(&y) {
        return Some(points);
    }
    // Translate the whole projected axis so each pixel still represents the same depth.
    let shift = delta(nearest_clear_point([x, y], bounds, area)?, [x, y]);
    Some(points.map(|point| [point[0] + shift[0], point[1] + shift[1]]))
}

fn nearest_clear_point(
    tip: [f32; 2],
    [left, top, right, bottom]: [f32; 4],
    area: WorkspaceArea,
) -> Option<[f32; 2]> {
    [
        [right, tip[1]],
        [left, tip[1]],
        [tip[0], bottom],
        [tip[0], top],
    ]
    .into_iter()
    .filter(|point| in_workspace(*point, area))
    .min_by(|a, b| {
        let da = delta(*a, tip);
        let db = delta(*b, tip);
        dot(da, da).total_cmp(&dot(db, db))
    })
}

fn in_workspace([x, y]: [f32; 2], area: WorkspaceArea) -> bool {
    (area.left + SIDE..area.right - SIDE).contains(&x)
        && (area.top + SIDE..area.bottom - SIDE).contains(&y)
}

fn delta(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn secondary_projection(ui: &imgui::Ui, state: &GuiCommandState) -> Option<[[f32; 2]; 2]> {
    let pixels = state.extrude_handle?.secondary_pixels?;
    let points = scale_pixels(pixels, ui.io().display_framebuffer_scale);
    let axis = delta(points[1], points[0]);
    (dot(axis, axis) >= SECONDARY_MIN_AXIS_SQ_PX).then_some(points)
}

fn draw_direction_arrowhead(
    draw: &imgui::DrawListMut<'_>,
    from: [f32; 2],
    tip: [f32; 2],
    color: [f32; 4],
    active: bool,
) {
    let Some([apex, left, right]) = arrowhead_vertices(from, tip, if active { 16. } else { 13. })
    else {
        return;
    };
    draw.add_triangle(apex, left, right, color)
        .filled(true)
        .build();
}

fn arrowhead_vertices(from: [f32; 2], tip: [f32; 2], length: f32) -> Option<[[f32; 2]; 3]> {
    let along = delta(tip, from);
    let dist = dot(along, along).sqrt();
    if !dist.is_finite() || dist < MIN_ARROW_AXIS_PX {
        return None;
    }
    let dir = [along[0] / dist, along[1] / dist];
    let perp = [-dir[1], dir[0]];
    let half_w = length * 0.45;
    let apex = [tip[0] + dir[0] * half_w, tip[1] + dir[1] * half_w];
    let base = [apex[0] - dir[0] * length, apex[1] - dir[1] * length];
    let left = [base[0] + perp[0] * half_w, base[1] + perp[1] * half_w];
    let right = [base[0] - perp[0] * half_w, base[1] - perp[1] * half_w];
    Some([apex, left, right])
}

#[cfg(test)]
#[path = "extrude_handle_tests.rs"]
mod tests;
