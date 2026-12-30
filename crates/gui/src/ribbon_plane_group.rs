// SPDX-License-Identifier: GPL-2.0-only
//! Work Plane's offset action and reference constructor group (#4105, #3918).
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

const REFERENCE_VARIANTS: [(&str, &str); 5] = [
    ("Midplane between Two Planes", "Work.Plane.Midplane"),
    ("Three Points", "Work.Plane.ThreePoints"),
    (
        "Parallel to Plane through Point",
        "Work.Plane.ParallelThroughPoint",
    ),
    ("Through Axis and Point", "Work.Plane.LineThroughPoint"),
    ("Two Coplanar Edges", "Work.Plane.TwoCoplanarEdges"),
];
const ORIENTATION_VARIANTS: [(&str, &str); 7] = [
    ("Angle to Plane around Edge", "Work.Plane.AngleToPlane"),
    (
        "Tangent to Surface and Parallel to Plane",
        "Work.Plane.TangentParallel",
    ),
    (
        "Tangent to Surface through Point",
        "Work.Plane.TangentThroughPoint",
    ),
    (
        "Tangent to Surface through Edge",
        "Work.Plane.TangentThroughEdge",
    ),
    ("Normal to Axis through Point", "Work.Plane.NormalToAxis"),
    ("Normal to Curve at Point", "Work.Plane.NormalToCurve"),
    ("Midplane of Torus", "Work.Plane.MidplaneTorus"),
];
/// The selected items decide the construction.
const GENERAL: (&str, GuiShellAction) = ("Plane", GuiShellAction::Command("Work.Plane"));
const OFFSET: (&str, GuiShellAction) = ("Offset from Plane", GuiShellAction::OpenOffsetPlane);
pub(super) const COMMAND_COUNT: usize = REFERENCE_VARIANTS.len() + ORIENTATION_VARIANTS.len() + 2;

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    ungrouped: bool,
    expanded: bool,
) {
    let origin = ui.cursor_pos();
    let (_, size) = icons.appearance.cell(0);
    if ungrouped {
        draw_ungrouped_planes(ui, state, icons, actions, (origin, size, expanded));
    } else {
        draw_grouped_plane_split(ui, state, icons, actions, size);
    }
}

fn draw_ungrouped_planes(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    (origin, size, expanded): ([f32; 2], [f32; 2], bool),
) {
    draw_plane_button(ui, state, icons, actions, GENERAL, size);
    let (position, offset_size) = variant_cell(icons, 1, expanded);
    icons.cursor(ui, origin, position);
    draw_plane_button(ui, state, icons, actions, OFFSET, offset_size);
    draw_individual_variants(ui, state, icons, actions, origin, expanded);
}

fn draw_grouped_plane_split(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    size: [f32; 2],
) {
    let host = [size[0] + trigger_column_extra(icons), size[1]];
    let primary = crate::ribbon_split::primary_size(host);
    draw_plane_button(ui, state, icons, actions, GENERAL, primary);
    if crate::ribbon_split::trigger(ui, icons, "##plane-variants", host[1]) {
        ui.open_popup("##plane-variant-menu");
    }
    draw_variants_popup(ui, state, icons, actions);
}

pub(super) fn trigger_column_extra(icons: &GuiRibbonIcons) -> f32 {
    use crate::ribbon_command_layout::RibbonAppearance;
    if icons.appearance == RibbonAppearance::Normal {
        0.
    } else {
        crate::ribbon_split::TRIGGER_SPACE
    }
}

fn draw_plane_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    (label, action): (&str, GuiShellAction),
    size: [f32; 2],
) {
    crate::chrome::command_control(ui, label, action, state, actions, || {
        icons.button(ui, label, IconGlyph::WorkPlane, size)
    });
}

fn draw_variants_popup(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.popup_menu("##plane-variant-menu") else {
        return;
    };
    let bg = ui.style_color(StyleColor::PopupBg);
    let _button_color = ui.push_style_color(StyleColor::Button, bg);
    draw_primary_plane_popup_items(ui, state, icons, actions);
    for group in [
        REFERENCE_VARIANTS.as_slice(),
        ORIENTATION_VARIANTS.as_slice(),
    ] {
        draw_variant_group(ui, state, icons, group, actions);
    }
}

fn draw_primary_plane_popup_items(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (name, action) in [GENERAL, OFFSET] {
        draw_popup_action(ui, state, icons, name, action, actions);
    }
}

fn draw_variant_group(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    group: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    ui.separator();
    for &(name, cmd) in group {
        draw_popup_action(
            ui,
            state,
            icons,
            name,
            GuiShellAction::Command(cmd),
            actions,
        );
    }
}

fn draw_popup_action(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    name: &str,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    let chosen = popup_choice(ui, icons, name);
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
            texture: icons.key(IconGlyph::WorkPlane, IconSize::Small),
            size: icons.cell([285., 22.]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    )
}

fn draw_individual_variants(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    origin: [f32; 2],
    expanded: bool,
) {
    let variants = REFERENCE_VARIANTS.into_iter().chain(ORIENTATION_VARIANTS);
    for (index, (name, cmd)) in variants.enumerate() {
        let (position, size) = variant_cell(icons, index + 2, expanded);
        icons.cursor(ui, origin, position);
        let act = GuiShellAction::Command(cmd);
        crate::chrome::command_control(ui, name, act, state, actions, || {
            icons.button(ui, name, IconGlyph::WorkPlane, size)
        });
    }
}

fn variant_cell(icons: &GuiRibbonIcons, index: usize, expanded: bool) -> ([f32; 2], [f32; 2]) {
    if expanded {
        ([0., index as f32 * 30.], [170., 26.])
    } else {
        icons.appearance.cell(index)
    }
}
