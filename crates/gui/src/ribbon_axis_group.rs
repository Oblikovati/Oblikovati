// SPDX-License-Identifier: GPL-2.0-only
//! Work Axis split button and constructor dropdown menu in 3D Model > Work Features (#3918).
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

const DROPDOWN_MODES: [(&str, &str); 7] = [
    ("On Line or Edge", "Work.Axis.OnLine"),
    ("Parallel to Line through Point", "Work.Axis.ParallelLine"),
    ("Through Two Points", "Work.Axis.TwoPoints"),
    ("Intersection of Two Planes", "Work.Axis.TwoPlanes"),
    ("Normal to Plane through Point", "Work.Axis.NormalToPlane"),
    (
        "Through Center of Circular or Elliptical Edge",
        "Work.Axis.CircularEdge",
    ),
    ("Through Revolved Face or Feature", "Work.Axis.RevolvedFace"),
];

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    size: [f32; 2],
) {
    let primary = crate::ribbon_split::primary_size(size);
    let action = GuiShellAction::Command("Work.Axis");
    crate::chrome::command_control(ui, "Axis", action, state, actions, || {
        icons.button(ui, "Axis", IconGlyph::WorkAxis, primary)
    });
    if crate::ribbon_split::trigger(ui, icons, "##axis-variants", size[1]) {
        ui.open_popup("##axis-variant-menu");
    }
    draw_variants_popup(ui, state, icons, actions);
}

fn draw_variants_popup(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.popup_menu("##axis-variant-menu") else {
        return;
    };
    let _button_color =
        ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::PopupBg));
    draw_mode_row(ui, state, icons, actions, "Axis", "Work.Axis");
    ui.separator();
    for (label, cmd) in DROPDOWN_MODES {
        draw_mode_row(ui, state, icons, actions, label, cmd);
    }
}

fn draw_mode_row(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    label: &str,
    cmd: &'static str,
) {
    let action = GuiShellAction::Command(cmd);
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    let chosen = popup_choice(ui, icons, label);
    drop(disabled);
    crate::declarative::disabled_reason::explain(ui, &action, state);
    if chosen {
        actions.push(action);
        ui.close_current_popup();
    }
}

fn popup_choice(ui: &Ui, icons: &GuiRibbonIcons, name: &str) -> bool {
    widget_abi::icon_button(
        ui,
        name,
        IconButtonPresentation {
            texture: icons.key(IconGlyph::WorkAxis, IconSize::Small),
            size: icons.cell([320., 22.]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    )
}
