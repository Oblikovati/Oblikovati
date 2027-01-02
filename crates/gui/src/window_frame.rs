// SPDX-License-Identifier: GPL-2.0-only
//! The application-owned window controls share the top bar with quick access.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiFrameRequest, GuiShellAction, GuiWindowAction};
use imgui::{Condition, MouseButton, Ui};

const CONTROL_WIDTH: f32 = 46.;

#[derive(Default)]
pub(crate) struct FrameInteraction {
    drag_armed: bool,
    popup_press: crate::popup_press::PopupPress<usize>,
}

#[derive(Default)]
struct ControlResults {
    bounds: [[f32; 4]; 3],
    focused: Option<usize>,
}

pub(crate) fn draw(
    ui: &Ui,
    req: &GuiFrameRequest,
    bar_h: f32,
    acts: &mut Vec<GuiShellAction>,
    inter: &mut FrameInteraction,
    focus: Option<usize>,
) -> (Option<GuiWindowAction>, crate::GuiWindowControls) {
    if req.commands.window_chrome == crate::GuiWindowChrome::Browser {
        return (None, browser_window_controls());
    }
    let scale = req.layout_scale();
    let dims = (req.extent[0] as f32 / scale[0], bar_h);
    let (act, mut ctrls) = draw_controls_window(ui, req, dims, acts, inter, focus);
    finish_window_frame(ui, scale, dims, act, &mut ctrls, inter)
}

fn finish_window_frame(
    ui: &Ui,
    scale: [f32; 2],
    (width, bar_height): (f32, f32),
    act: Option<GuiWindowAction>,
    ctrls: &mut ControlResults,
    interaction: &mut FrameInteraction,
) -> (Option<GuiWindowAction>, crate::GuiWindowControls) {
    interaction.popup_press.finish_frame(ui);
    scale_control_bounds(&mut ctrls.bounds, scale);
    let gesture = || bar_gesture(ui, width, bar_height, &mut interaction.drag_armed);
    let out = crate::GuiWindowControls {
        bounds: ctrls.bounds,
        focused: ctrls.focused,
    };
    (act.or_else(gesture), out)
}

fn draw_controls_window(
    ui: &Ui,
    request: &GuiFrameRequest,
    (width, height): (f32, f32),
    actions: &mut Vec<GuiShellAction>,
    interaction: &mut FrameInteraction,
    focus: Option<usize>,
) -> (Option<GuiWindowAction>, ControlResults) {
    let (mut action, mut controls) = (None, ControlResults::default());
    let w = CONTROL_WIDTH * 3.;
    crate::widget_abi::window_geometry(ui, [width - w, 0.], [w, height], Condition::Always);
    let _pad = ui.push_style_var(imgui::StyleVar::WindowPadding([0., 0.]));
    let _gap = ui.push_style_var(imgui::StyleVar::ItemSpacing([0., 0.]));
    let cfg = (request.commands.window_maximized, height, focus);
    controls_window(ui, focus.is_some()).build(|| {
        action = draw_control_buttons(ui, cfg, actions, &mut controls, interaction);
    });
    (action, controls)
}

fn controls_window(ui: &Ui, focused: bool) -> imgui::Window<'_, '_, &'static str> {
    ui.window("##application-window-controls")
        .focused(focused)
        .title_bar(false)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .scroll_bar(false)
        .scrollable(false)
}

fn draw_control_buttons(
    ui: &Ui,
    (maximized, height, focus): (bool, f32, Option<usize>),
    acts: &mut Vec<GuiShellAction>,
    ctrls: &mut ControlResults,
    inter: &mut FrameInteraction,
) -> Option<GuiWindowAction> {
    let mut act = None;
    for item in control_items(maximized) {
        draw_control_item(ui, item, (height, focus), &mut act, acts, ctrls, inter);
    }
    act
}

fn draw_control_item(
    ui: &Ui,
    (idx, id, title): (usize, &str, &str),
    (height, focus): (f32, Option<usize>),
    action: &mut Option<GuiWindowAction>,
    actions: &mut Vec<GuiShellAction>,
    controls: &mut ControlResults,
    interaction: &mut FrameInteraction,
) {
    if idx > 0 {
        ui.same_line();
    }
    if focus == Some(idx) {
        ui.set_keyboard_focus_here();
    }
    if control(ui, (id, title), (idx, height), controls, interaction) {
        apply_control_click(idx, action, actions);
    }
}

fn control_items(maximized: bool) -> [(usize, &'static str, &'static str); 3] {
    let max_title = if maximized { "Restore" } else { "Maximize" };
    [
        (0, "###window-minimize", "Minimize"),
        (1, "###window-maximize", max_title),
        (2, "###window-close", "Close"),
    ]
}

fn apply_control_click(
    idx: usize,
    action: &mut Option<GuiWindowAction>,
    actions: &mut Vec<GuiShellAction>,
) {
    match idx {
        0 => *action = Some(GuiWindowAction::Minimize),
        1 => *action = Some(GuiWindowAction::ToggleMaximize),
        _ => actions.push(GuiShellAction::Exit),
    }
}

fn scale_control_bounds(bounds: &mut [[f32; 4]; 3], scale: [f32; 2]) {
    for rect in bounds {
        for axis in 0..2 {
            rect[axis] *= scale[axis];
            rect[axis + 2] *= scale[axis];
        }
    }
}
/// A browser tab cannot be minimized, maximized, closed, or moved by the page, so the
/// application draws no frame controls and exposes none to keyboard focus.
fn browser_window_controls() -> crate::GuiWindowControls {
    crate::GuiWindowControls {
        bounds: [[0.; 4]; 3],
        focused: None,
    }
}
fn control(
    ui: &Ui,
    (label, accessible): (&str, &str),
    (index, bar_height): (usize, f32),
    controls: &mut ControlResults,
    interaction: &mut FrameInteraction,
) -> bool {
    let _flat = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let _danger = push_close_colors(ui, index == 2);
    let clicked = crate::widget_abi::button(ui, label, [CONTROL_WIDTH, bar_height])
        || interaction.popup_press.released(ui, index)
        || crate::accessibility::focused_activation(ui);
    record_control(ui, index, &mut controls.bounds, &mut controls.focused);
    draw_icon(ui, accessible);
    if ui.is_item_hovered() {
        draw_control_tooltip(ui, accessible, bar_height);
    }
    clicked
}

fn push_close_colors(
    ui: &Ui,
    close: bool,
) -> Option<(imgui::ColorStackToken<'_>, imgui::ColorStackToken<'_>)> {
    let hover = [225. / 255., 29. / 255., 72. / 255., 1.];
    let active = [190. / 255., 18. / 255., 60. / 255., 1.];
    close.then(|| {
        (
            ui.push_style_color(imgui::StyleColor::ButtonHovered, hover),
            ui.push_style_color(imgui::StyleColor::ButtonActive, active),
        )
    })
}

fn draw_control_tooltip(ui: &Ui, accessible: &str, bar_height: f32) {
    let [x, y] = ui.item_rect_min();
    // The controls touch the viewport edge; leave room for the full tooltip (#4063).
    let text = ui.calc_text_size(accessible);
    crate::widget_abi::window_geometry(
        ui,
        [(x - text[0] - 16.).max(0.), y + bar_height],
        [text[0] + 16., text[1] + 12.],
        Condition::Always,
    );
    ui.tooltip(|| {
        ui.indent_by(4.);
        ui.plain_text(accessible);
    });
}
fn draw_icon(ui: &Ui, kind: &str) {
    let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
    let center = [(min[0] + max[0]) / 2., (min[1] + max[1]) / 2.];
    let color = if kind == "Close" && (ui.is_item_hovered() || ui.is_item_active()) {
        [1.; 4]
    } else {
        ui.style_color(imgui::StyleColor::Text)
    };
    draw_icon_strokes(&ui.get_window_draw_list(), kind, center, color);
}

fn draw_icon_strokes(draw: &imgui::DrawListMut<'_>, kind: &str, center: [f32; 2], color: [f32; 4]) {
    let pt = |x: f32, y: f32| [center[0] + x, center[1] + y];
    let line = |a, b| draw.add_line(a, b, color).thickness(1.5).build();
    let rect = |a, b| draw.add_rect(a, b, color).thickness(1.5).build();
    match kind {
        "Minimize" => line(pt(-6., 4.), pt(6., 4.)),
        "Maximize" => rect(pt(-6., -5.), pt(6., 5.)),
        "Restore" => {
            rect(pt(-4., -6.), pt(6., 3.));
            rect(pt(-6., -3.), pt(4., 6.));
        }
        "Close" => {
            line(pt(-5., -5.), pt(5., 5.));
            line(pt(5., -5.), pt(-5., 5.));
        }
        _ => unreachable!("window control {kind}: expected a known control"),
    }
}
fn bar_gesture(
    ui: &Ui,
    width: f32,
    bar_height: f32,
    drag_armed: &mut bool,
) -> Option<GuiWindowAction> {
    if ui.is_mouse_clicked(MouseButton::Left) {
        *drag_armed = bar_drag_eligible(ui, width, bar_height);
    }
    if !ui.is_mouse_down(MouseButton::Left) || !*drag_armed {
        *drag_armed = false;
        return None;
    }
    let action = bar_drag_action(ui);
    if action.is_some() {
        // The native window manager owns the gesture after this handoff.
        *drag_armed = false;
    }
    action
}

fn bar_drag_action(ui: &Ui) -> Option<GuiWindowAction> {
    if ui.is_mouse_double_clicked(MouseButton::Left) {
        Some(GuiWindowAction::ToggleMaximize)
    } else {
        ui.is_mouse_dragging(MouseButton::Left)
            .then_some(GuiWindowAction::Move)
    }
}

fn bar_drag_eligible(ui: &Ui, width: f32, bar_height: f32) -> bool {
    let [x, y] = ui.io().mouse_pos;
    y >= 0.
        && y < bar_height
        && x >= 0.
        && x < width - CONTROL_WIDTH * 3.
        && !ui.is_any_item_hovered()
        && !ui.is_any_item_active()
}

fn record_control(ui: &Ui, index: usize, bounds: &mut [[f32; 4]; 3], focused: &mut Option<usize>) {
    let min = ui.item_rect_min();
    let max = ui.item_rect_max();
    bounds[index] = [min[0], min[1], max[0], max[1]];
    if ui.is_item_focused() {
        *focused = Some(index);
    }
}
