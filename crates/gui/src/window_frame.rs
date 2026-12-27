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
    request: &GuiFrameRequest,
    bar_height: f32,
    actions: &mut Vec<GuiShellAction>,
    interaction: &mut FrameInteraction,
    focus: Option<usize>,
) -> (Option<GuiWindowAction>, crate::GuiWindowControls) {
    if request.commands.window_chrome == crate::GuiWindowChrome::Browser {
        return (None, browser_window_controls());
    }
    let width = request.extent[0] as f32 / request.layout_scale()[0];
    let (action, mut controls) = draw_controls_window(
        ui,
        request,
        (width, bar_height),
        actions,
        interaction,
        focus,
    );
    interaction.popup_press.finish_frame(ui);
    scale_control_bounds(&mut controls.bounds, request.layout_scale());
    let gesture = || bar_gesture(ui, width, bar_height, &mut interaction.drag_armed);
    let out = crate::GuiWindowControls {
        bounds: controls.bounds,
        focused: controls.focused,
    };
    (action.or_else(gesture), out)
}

fn draw_controls_window(
    ui: &Ui,
    request: &GuiFrameRequest,
    (width, bar_height): (f32, f32),
    actions: &mut Vec<GuiShellAction>,
    interaction: &mut FrameInteraction,
    focus: Option<usize>,
) -> (Option<GuiWindowAction>, ControlResults) {
    let mut action = None;
    let mut controls = ControlResults::default();
    let origin = [width - CONTROL_WIDTH * 3., 0.];
    crate::widget_abi::window_geometry(
        ui,
        origin,
        [CONTROL_WIDTH * 3., bar_height],
        Condition::Always,
    );
    let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([0., 0.]));
    let _spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([0., 0.]));
    controls_window(ui, focus.is_some()).build(|| {
        action = draw_control_buttons(
            ui,
            request.commands.window_maximized,
            bar_height,
            actions,
            &mut controls,
            interaction,
            focus,
        );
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
    maximized: bool,
    bar_height: f32,
    actions: &mut Vec<GuiShellAction>,
    controls: &mut ControlResults,
    interaction: &mut FrameInteraction,
    focus: Option<usize>,
) -> Option<GuiWindowAction> {
    let mut action = None;
    let max_title = if maximized { "Restore" } else { "Maximize" };
    let items = [
        (0, "###window-minimize", "Minimize"),
        (1, "###window-maximize", max_title),
        (2, "###window-close", "Close"),
    ];
    for (idx, id, title) in items {
        if idx > 0 {
            ui.same_line();
        }
        if focus == Some(idx) {
            ui.set_keyboard_focus_here();
        }
        if control(ui, (id, title), bar_height, idx, controls, interaction) {
            match idx {
                0 => action = Some(GuiWindowAction::Minimize),
                1 => action = Some(GuiWindowAction::ToggleMaximize),
                _ => actions.push(GuiShellAction::Exit),
            }
        }
    }
    action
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
    bar_height: f32,
    index: usize,
    controls: &mut ControlResults,
    interaction: &mut FrameInteraction,
) -> bool {
    let _flat = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let close = index == 2;
    let hover = [225. / 255., 29. / 255., 72. / 255., 1.];
    let active = [190. / 255., 18. / 255., 60. / 255., 1.];
    let _danger = close.then(|| ui.push_style_color(imgui::StyleColor::ButtonHovered, hover));
    let _pressed = close.then(|| ui.push_style_color(imgui::StyleColor::ButtonActive, active));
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
    if !ui.is_mouse_down(MouseButton::Left) {
        *drag_armed = false;
    }
    if !*drag_armed {
        return None;
    }
    let action = if ui.is_mouse_double_clicked(MouseButton::Left) {
        Some(GuiWindowAction::ToggleMaximize)
    } else {
        ui.is_mouse_dragging(MouseButton::Left)
            .then_some(GuiWindowAction::Move)
    };
    if action.is_some() {
        // The native window manager owns the gesture after this handoff.
        *drag_armed = false;
    }
    action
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
