// SPDX-License-Identifier: GPL-2.0-only
//! The Axis and Point split buttons with their constructor menus in 3D Model > Work Features
//! (#3918, #4432).
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

/// A split button: the general command, and the menu with one entry for each construction.
pub(super) struct WorkSplit {
    label: &'static str,
    command: &'static str,
    glyph: IconGlyph,
    trigger: &'static str,
    menu: &'static str,
    modes: &'static [(&'static str, &'static str)],
}

pub(super) const AXIS: WorkSplit = WorkSplit {
    label: "Axis",
    command: "Work.Axis",
    glyph: IconGlyph::WorkAxis,
    trigger: "##axis-variants",
    menu: "##axis-variant-menu",
    modes: AXIS_MODES,
};

pub(super) const POINT: WorkSplit = WorkSplit {
    label: "Point",
    command: "Work.Point",
    glyph: IconGlyph::WorkPoint,
    trigger: "##point-variants",
    menu: "##point-variant-menu",
    modes: POINT_MODES,
};

const POINT_MODES: &[(&str, &str)] = &[
    ("Grounded Point", "Work.Point.Grounded"),
    (
        "On Vertex, Sketch point, or Midpoint",
        "Work.Point.OnVertex",
    ),
    ("Intersection of Three Planes", "Work.Point.ThreePlanes"),
    ("Intersection of Two Lines", "Work.Point.TwoLines"),
    (
        "Intersection of Plane/Surface and Line",
        "Work.Point.PlaneAndLine",
    ),
    ("Center Point of Loop of Edges", "Work.Point.CenterOfLoop"),
    ("Center Point of Torus", "Work.Point.CenterOfTorus"),
    ("Center Point of Sphere", "Work.Point.CenterOfSphere"),
];

const AXIS_MODES: &[(&str, &str)] = &[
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
    split: &WorkSplit,
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    size: [f32; 2],
) {
    let primary = crate::ribbon_split::primary_size(size);
    let action = GuiShellAction::Command(split.command);
    crate::chrome::command_control(ui, split.label, action, state, actions, || {
        icons.button(ui, split.label, split.glyph, primary)
    });
    if crate::ribbon_split::trigger(ui, icons, split.trigger, size[1]) {
        ui.open_popup(split.menu);
    }
    draw_variants_popup(split, ui, state, icons, actions);
}

fn draw_variants_popup(
    split: &WorkSplit,
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.popup_menu(split.menu) else {
        return;
    };
    let _button_color =
        ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::PopupBg));
    let mut row = |mode| draw_mode_row(ui, state, (icons, split.glyph), actions, mode);
    row((split.label, split.command));
    ui.separator();
    split.modes.iter().copied().for_each(row);
}

fn draw_mode_row(
    ui: &Ui,
    state: &GuiCommandState,
    (icons, glyph): (&GuiRibbonIcons, IconGlyph),
    actions: &mut Vec<GuiShellAction>,
    (label, cmd): (&str, &'static str),
) {
    let action = GuiShellAction::Command(cmd);
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    let chosen = popup_choice(ui, icons, glyph, label);
    drop(disabled);
    crate::declarative::disabled_reason::explain(ui, &action, state);
    if chosen {
        actions.push(action);
        ui.close_current_popup();
    }
}

fn popup_choice(ui: &Ui, icons: &GuiRibbonIcons, glyph: IconGlyph, name: &str) -> bool {
    widget_abi::icon_button(
        ui,
        name,
        IconButtonPresentation {
            texture: icons.key(glyph, IconSize::Small),
            size: icons.cell([320., 22.]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    )
}
