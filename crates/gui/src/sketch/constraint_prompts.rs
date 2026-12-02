// SPDX-License-Identifier: GPL-2.0-only
//! Shared constraint-policy combos and relaxation/removal/rejection modals for 2D sketch edit tools.

use super::scale_tool::{
    GuiScalePromptFrequency, GuiSketchScaleDimPolicy, GuiSketchScaleGeomPolicy,
};
use crate::GuiShellAction;
use crate::dockable_window::DockableWindow;
use imgui::{StyleColor, Ui};

pub(super) fn draw_constraint_policies(
    ui: &Ui,
    dim_policy: GuiSketchScaleDimPolicy,
    geom_policy: GuiSketchScaleGeomPolicy,
    actions: &mut Vec<GuiShellAction>,
    on_dim: impl Fn(GuiSketchScaleDimPolicy) -> GuiShellAction,
    on_geom: impl Fn(GuiSketchScaleGeomPolicy) -> GuiShellAction,
) {
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    if let Some(_combo) = ui.begin_combo("Relax Dimensions", dim_policy.label()) {
        for policy in GuiSketchScaleDimPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == dim_policy)
                .build()
                && policy != dim_policy
            {
                actions.push(on_dim(policy));
            }
        }
    }
    if let Some(_combo) = ui.begin_combo("Break Constraints", geom_policy.label()) {
        for policy in GuiSketchScaleGeomPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == geom_policy)
                .build()
                && policy != geom_policy
            {
                actions.push(on_geom(policy));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_confirm_prompt_dialog(
    ui: &Ui,
    popup_title: &str,
    asking: bool,
    message: &str,
    current_freq: GuiScalePromptFrequency,
    disable_never: bool,
    no_highlight: Option<[f32; 4]>,
    actions: &mut Vec<GuiShellAction>,
    on_freq: impl Fn(GuiScalePromptFrequency) -> GuiShellAction,
    on_respond: impl Fn(bool) -> GuiShellAction,
) {
    if asking {
        ui.open_popup(popup_title);
    }
    let Some(_popup) = ui.begin_modal_popup(popup_title) else {
        return;
    };
    if !asking {
        ui.close_current_popup();
        return;
    }
    ui.text(message);
    if let Some(_combo) = ui.begin_combo("Prompts", current_freq.label()) {
        for freq in GuiScalePromptFrequency::ALL {
            let disabled = freq == GuiScalePromptFrequency::OncePerOperation
                || (disable_never && freq == GuiScalePromptFrequency::Never);
            let _dis = disabled.then(|| ui.begin_disabled(true));
            if ui
                .selectable_config(freq.label())
                .selected(freq == current_freq)
                .build()
                && !disabled
                && freq != current_freq
            {
                actions.push(on_freq(freq));
            }
        }
    }
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(on_respond(true));
    }
    ui.same_line();
    let _no_hl = no_highlight.map(|c| ui.push_style_color(StyleColor::Button, c));
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(on_respond(false));
    }
}

pub(super) fn draw_rejection_dialog(
    ui: &Ui,
    popup_title: &str,
    rejected: bool,
    message: &str,
    mut on_cancel: impl FnMut(),
) {
    if rejected {
        ui.open_popup(popup_title);
    }
    let Some(_popup) = ui.begin_modal_popup(popup_title) else {
        return;
    };
    if !rejected {
        ui.close_current_popup();
        return;
    }
    ui.text(message);
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        on_cancel();
    }
}

pub(super) fn draw_dismiss_modal(
    ui: &Ui,
    popup_title: &str,
    message: Option<&str>,
    button_label: &str,
    accept_enter: bool,
    on_dismiss: impl FnOnce(),
) {
    if message.is_some() {
        ui.open_popup(popup_title);
    }
    let Some(_popup) = ui.begin_modal_popup(popup_title) else {
        return;
    };
    let Some(text) = message else {
        ui.close_current_popup();
        return;
    };
    ui.text(text);
    ui.spacing();
    let dismissed = crate::widget_abi::button(ui, button_label, [76.0, 24.0])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        || (accept_enter && ui.is_key_pressed_no_repeat(imgui::Key::Enter));
    if dismissed {
        ui.close_current_popup();
        on_dismiss();
    }
}

pub(super) fn draw_sketch_modify_context_menu(
    ui: &Ui,
    menu_id: &str,
    active: bool,
    selected_label: &str,
    cancel_action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    if !active {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(menu_id);
    }
    let Some(_popup) = ui.begin_popup(menu_id) else {
        return;
    };
    if ui.menu_item("Cancel") {
        actions.push(cancel_action);
    }
    ui.separator();
    for label in ["Extend", "Trim", "Split"] {
        if label == selected_label {
            let _ = ui.menu_item_config(label).selected(true).build();
        } else {
            let _ = ui.menu_item_config(label).enabled(false).build();
        }
    }
}

/// Draw a dockable sketch transform dialog (Rotate / Scale) with external dock lifecycle.
pub(crate) fn run_sketch_transform_window(
    ui: &Ui,
    title: &str,
    dock: &crate::external_dock_window::ExternalDockWindow,
    done_action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
    draw_body: impl FnOnce(&mut Vec<GuiShellAction>),
    draw_modals: impl FnOnce(&mut Vec<GuiShellAction>),
) {
    let _ = dock;
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        title,
        [1100., 250.],
        [340., 310.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, title, &mut open)
        .build(|| draw_body(actions));
    draw_modals(actions);
    if !open {
        actions.push(done_action);
    }
}

/// Draw standard `Apply` (command-enabled) + `Done` button row for sketch transform tools.
pub(crate) fn draw_apply_done_row(
    ui: &Ui,
    state: &crate::GuiCommandState,
    apply: GuiShellAction,
    done: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let disabled = ui.begin_disabled(!apply.enabled(state));
    if ui.button("Apply") {
        actions.push(apply);
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Done") {
        actions.push(done);
    }
}
