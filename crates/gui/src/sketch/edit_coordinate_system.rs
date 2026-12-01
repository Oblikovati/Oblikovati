// SPDX-License-Identifier: GPL-2.0-only
//! Interactive finished-sketch Edit Coordinate System triad, menu, and prompts (#3907).
use crate::{GuiAuthoringContext, GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{MouseButton, Ui};
use oblikovati_model::{document_sketch::DocumentSketchId, feature::work_axis::WorkAxisReference};

const X_COLOR: [f32; 4] = [0.94, 0.27, 0.27, 1.0];
const Y_COLOR: [f32; 4] = [0.20, 0.84, 0.36, 1.0];
const Z_COLOR: [f32; 4] = [0.25, 0.56, 0.96, 1.0];
const ACTIVE_RING: [f32; 4] = [1.0, 0.88, 0.25, 1.0];
const ORIGIN_FILL: [f32; 4] = [0.98, 0.96, 0.85, 1.0];
const ORIGIN_STROKE: [f32; 4] = [0.12, 0.14, 0.18, 1.0];
const AXIS_THICKNESS: f32 = 2.5;
const ACTIVE_THICKNESS: f32 = 3.5;
const ORIGIN_HIT_RADIUS: f32 = 14.0;
const AXIS_HIT_RADIUS: f32 = 12.0;

/// Which manipulator handle is currently active for reference picking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCoordTarget {
    Origin,
    XAxis,
    YAxis,
}

impl GuiSketchCoordTarget {
    /// Human-readable status prompt for this manipulator target.
    pub fn prompt(target: Option<Self>) -> &'static str {
        match target {
            None => "Select Origin, X-axis, or Y-axis",
            Some(Self::Origin) => "Select vertex, circular edge, work point, or sketch point",
            Some(Self::XAxis) => "Select Edge, WorkAxis, or SketchLine for X-axis",
            Some(Self::YAxis) => "Select Edge, WorkAxis, or SketchLine for Y-axis",
        }
    }
}

/// Commands dispatched for finished-sketch coordinate system editing.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiSketchCoordAction {
    Start {
        document: u64,
        sketch: DocumentSketchId,
    },
    SelectTarget(GuiSketchCoordTarget),
    PickOriginAxis(WorkAxisReference),
    FlipAxis,
    Commit,
    Cancel,
}

impl GuiSketchCoordAction {
    /// Whether this action can be invoked in the current command state.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start { document, .. } => {
                state.document == Some(*document)
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::SelectTarget(_) | Self::PickOriginAxis(_) | Self::Commit | Self::Cancel => {
                state.sketch_coordinate_system.active.is_some()
            }
            Self::FlipAxis => state
                .sketch_coordinate_system
                .active
                .as_ref()
                .is_some_and(|view| view.can_flip),
        }
    }
}

/// Active Edit Coordinate System viewport triad and prompt state.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiSketchCoordView {
    pub document: u64,
    pub sketch: DocumentSketchId,
    pub target: Option<GuiSketchCoordTarget>,
    pub can_flip: bool,
    pub prompt: String,
    pub origin_world: [f64; 3],
    pub x_tip_world: [f64; 3],
    pub y_tip_world: [f64; 3],
    pub z_tip_world: [f64; 3],
    pub origin_pixel: Option<[i32; 2]>,
    pub x_pixel: Option<[i32; 2]>,
    pub y_pixel: Option<[i32; 2]>,
    pub z_pixel: Option<[i32; 2]>,
}

/// Per-frame Edit Coordinate System state carried on `GuiCommandState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiSketchCoordState {
    pub active: Option<GuiSketchCoordView>,
}

impl GuiSketchCoordState {
    /// Current status bar prompt while Edit Coordinate System is active.
    pub fn status_prompt(&self) -> Option<&str> {
        self.active.as_ref().map(|view| view.prompt.as_str())
    }
}

/// Draw the interactive sketch coordinate system triad and handle Escape / manipulator clicks.
pub(crate) fn draw_triad(ui: &Ui, request: &GuiFrameRequest, actions: &mut Vec<GuiShellAction>) {
    let Some(view) = request.commands.sketch_coordinate_system.active.as_ref() else {
        return;
    };
    if !crate::widget_abi::any_popup_open(ui) && ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        actions.push(GuiShellAction::SketchCoordinateSystem(
            GuiSketchCoordAction::Cancel,
        ));
        return;
    }
    let Some(origin_px) = view.origin_pixel else {
        return;
    };
    let scale = request.layout_scale();
    let logical = |pixel: [i32; 2]| [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    let origin = logical(origin_px);
    let x_tip = view.x_pixel.map(logical);
    let y_tip = view.y_pixel.map(logical);
    let z_tip = view.z_pixel.map(logical);

    if !crate::widget_abi::any_popup_open(ui)
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_clicked(MouseButton::Left)
    {
        let mouse = ui.io().mouse_pos;
        if let Some(target) = hit_test_triad(mouse, origin, x_tip, y_tip) {
            actions.push(GuiShellAction::SketchCoordinateSystem(
                GuiSketchCoordAction::SelectTarget(target),
            ));
        }
    }

    let list = ui.get_background_draw_list();
    if let Some(tip) = x_tip {
        draw_axis(
            &list,
            origin,
            tip,
            X_COLOR,
            "X",
            view.target == Some(GuiSketchCoordTarget::XAxis),
        );
    }
    if let Some(tip) = y_tip {
        draw_axis(
            &list,
            origin,
            tip,
            Y_COLOR,
            "Y",
            view.target == Some(GuiSketchCoordTarget::YAxis),
        );
    }
    if let Some(tip) = z_tip {
        draw_axis(&list, origin, tip, Z_COLOR, "Z", false);
    }

    list.add_circle(origin, 6.0, ORIGIN_FILL)
        .filled(true)
        .build();
    list.add_circle(origin, 6.0, ORIGIN_STROKE)
        .thickness(1.5)
        .build();
    if view.target == Some(GuiSketchCoordTarget::Origin) {
        list.add_circle(origin, 10.0, ACTIVE_RING)
            .thickness(2.0)
            .build();
    }
}

/// Render the right-click context menu when Edit Coordinate System is active.
pub(crate) fn context_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(view) = state.sketch_coordinate_system.active.as_ref() else {
        return false;
    };
    if ui.menu_item("OK") {
        actions.push(GuiShellAction::SketchCoordinateSystem(
            GuiSketchCoordAction::Commit,
        ));
    }
    if view.can_flip && ui.menu_item("Flip Axis") {
        actions.push(GuiShellAction::SketchCoordinateSystem(
            GuiSketchCoordAction::FlipAxis,
        ));
    }
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchCoordinateSystem(
            GuiSketchCoordAction::Cancel,
        ));
    }
    true
}

/// Forward a browser Origin axis selection while an axis manipulator is active.
pub(crate) fn forward_origin_pick(
    state: &GuiCommandState,
    picked_axis: Option<WorkAxisReference>,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(view) = state.sketch_coordinate_system.active.as_ref() else {
        return;
    };
    if matches!(
        view.target,
        Some(GuiSketchCoordTarget::XAxis | GuiSketchCoordTarget::YAxis)
    ) && let Some(axis) = picked_axis
    {
        actions.push(GuiShellAction::SketchCoordinateSystem(
            GuiSketchCoordAction::PickOriginAxis(axis),
        ));
    }
}

fn hit_test_triad(
    mouse: [f32; 2],
    origin: [f32; 2],
    x_tip: Option<[f32; 2]>,
    y_tip: Option<[f32; 2]>,
) -> Option<GuiSketchCoordTarget> {
    if (mouse[0] - origin[0]).hypot(mouse[1] - origin[1]) <= ORIGIN_HIT_RADIUS {
        return Some(GuiSketchCoordTarget::Origin);
    }
    let x_dist = x_tip.map(|tip| point_segment_distance(mouse, origin, tip));
    let y_dist = y_tip.map(|tip| point_segment_distance(mouse, origin, tip));
    match (x_dist, y_dist) {
        (Some(xd), Some(yd)) if xd <= AXIS_HIT_RADIUS && xd <= yd => {
            Some(GuiSketchCoordTarget::XAxis)
        }
        (_, Some(yd)) if yd <= AXIS_HIT_RADIUS => Some(GuiSketchCoordTarget::YAxis),
        (Some(xd), _) if xd <= AXIS_HIT_RADIUS => Some(GuiSketchCoordTarget::XAxis),
        _ => None,
    }
}

fn point_segment_distance(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let len_sq = abx * abx + aby * aby;
    if len_sq <= 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / len_sq).clamp(0.0, 1.0);
    let proj_x = a[0] + t * abx;
    let proj_y = a[1] + t * aby;
    (p[0] - proj_x).hypot(p[1] - proj_y)
}

fn draw_axis(
    list: &imgui::DrawListMut<'_>,
    origin: [f32; 2],
    tip: [f32; 2],
    color: [f32; 4],
    label: &str,
    active_handle: bool,
) {
    let thickness = if active_handle {
        ACTIVE_THICKNESS
    } else {
        AXIS_THICKNESS
    };
    list.add_line(origin, tip, color)
        .thickness(thickness)
        .build();

    let dx = tip[0] - origin[0];
    let dy = tip[1] - origin[1];
    let len = dx.hypot(dy);
    if len > 6.0 {
        let ux = dx / len;
        let uy = dy / len;
        let px = -uy;
        let py = ux;
        let head = 9.0;
        let wing = 4.5;
        let base = [tip[0] - ux * head, tip[1] - uy * head];
        let left = [base[0] + px * wing, base[1] + py * wing];
        let right = [base[0] - px * wing, base[1] - py * wing];
        list.add_triangle(tip, left, right, color)
            .filled(true)
            .build();
        let label_pos = [tip[0] + ux * 8.0 - 4.0, tip[1] + uy * 8.0 - 6.0];
        list.add_text(label_pos, color, label);
    }
    if active_handle {
        list.add_circle(tip, 8.0, ACTIVE_RING)
            .thickness(2.0)
            .build();
    }
}
