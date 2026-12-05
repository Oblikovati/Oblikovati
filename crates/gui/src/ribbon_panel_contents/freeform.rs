// SPDX-License-Identifier: GPL-2.0-only
//! Freeform ribbon panel controls: Edit (`Edit Form`, `Symmetry` menu) and Tools (`Select Through`) (#3918).
use crate::{
    GuiCommandState, GuiFreeformAction, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

const SYMMETRY_POPUP_ID: &str = "##freeform-symmetry-menu";

pub(super) fn freeform_edit_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in [
        (
            "Edit Form",
            GuiShellAction::Freeform(GuiFreeformAction::OpenEditForm),
        ),
        (
            "Insert Edge",
            GuiShellAction::Freeform(GuiFreeformAction::InsertEdge(
                crate::GuiFreeformInsertEdgeAction::Open,
            )),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
    let (position, size) = icons.appearance.cell(2);
    icons.cursor(ui, origin, position);
    draw_symmetry_menu_button(ui, state, icons, size, actions);
    let (position, size) = icons.appearance.cell(3);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Subdivide",
        GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
            crate::GuiFreeformSubdivideAction::Open,
        )),
        state,
        size,
        actions,
    );
    let (align_pos, align_size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, align_pos);
    icons.command_button(
        ui,
        "Align Form",
        GuiShellAction::Freeform(GuiFreeformAction::OpenAlignForm),
        state,
        align_size,
        actions,
    );
}

fn draw_symmetry_menu_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let open_action = GuiShellAction::Freeform(GuiFreeformAction::OpenSymmetry);
    let enabled = open_action.dispatchable(state);
    let _disabled = ui.begin_disabled(!enabled);
    if icons.button(ui, "Symmetry", IconGlyph::FreeformSymmetry, size) {
        ui.open_popup(SYMMETRY_POPUP_ID);
    }
    drop(_disabled);
    draw_symmetry_popup(ui, state, icons, actions);
}

fn draw_symmetry_popup(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(SYMMETRY_POPUP_ID) else {
        return;
    };
    let _button_color =
        ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::PopupBg));
    let sym_action = GuiShellAction::Freeform(GuiFreeformAction::OpenSymmetry);
    if symmetry_menu_item(
        ui,
        icons,
        "Symmetry##ff-sym-menu-symmetry",
        IconGlyph::FreeformSymmetry,
        sym_action.dispatchable(state),
    ) {
        actions.push(sym_action);
        ui.close_current_popup();
    }
    let mirror_action = GuiShellAction::Freeform(GuiFreeformAction::Mirror(
        crate::GuiFreeformMirrorAction::Open,
    ));
    if symmetry_menu_item(
        ui,
        icons,
        "Mirror##ff-sym-menu-mirror",
        IconGlyph::FreeformMirror,
        mirror_action.dispatchable(state),
    ) {
        actions.push(mirror_action);
        ui.close_current_popup();
    }
    let _clear = symmetry_menu_item(
        ui,
        icons,
        "Clear Symmetry##ff-sym-menu-clear",
        IconGlyph::FreeformSymmetry,
        false,
    );
}

fn symmetry_menu_item(
    ui: &Ui,
    icons: &GuiRibbonIcons,
    label: &str,
    glyph: IconGlyph,
    enabled: bool,
) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    widget_abi::icon_button(
        ui,
        label,
        IconButtonPresentation {
            texture: icons.key(glyph, IconSize::Small),
            size: icons.cell([168., 22.]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    )
}

pub(super) fn freeform_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::freeform_crease_dialog::ribbon_menu::draw(ui, origin, state, icons, actions);
    for (cell, label, action) in [
        (
            2,
            "Thicken",
            GuiShellAction::FreeformThicken(crate::GuiFreeformThickenAction::Open),
        ),
        (
            3,
            "Merge Edges",
            GuiShellAction::Freeform(GuiFreeformAction::OpenMergeEdges),
        ),
        (
            5,
            "Weld Vertices",
            GuiShellAction::Freeform(GuiFreeformAction::OpenWeldVertices),
        ),
    ] {
        let (position, size) = icons.appearance.cell(cell);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}

pub(super) fn freeform_tools_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = ui.style_color(StyleColor::ButtonActive);
    for (index, (label, action, highlighted)) in [
        (
            "Toggle Smooth",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleSmooth),
            false,
        ),
        (
            "Add Distance",
            GuiShellAction::Freeform(GuiFreeformAction::AddDistance(
                crate::GuiFreeformAddDistanceAction::Open,
            )),
            false,
        ),
        (
            "Toggle Translucent",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleTranslucent),
            state.freeform_translucent,
        ),
        (
            "Select Through",
            GuiShellAction::Freeform(GuiFreeformAction::ToggleSelectThrough),
            state.freeform_select_through,
        ),
        (
            "Flatten",
            GuiShellAction::FreeformFlatten(crate::GuiFreeformFlattenAction::Open),
            false,
        ),
        (
            "Make Uniform",
            GuiShellAction::Freeform(GuiFreeformAction::OpenMakeUniform),
            false,
        ),
        (
            "Convert to NURBS",
            GuiShellAction::Freeform(GuiFreeformAction::ConvertToNurbs),
            false,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let _highlight = highlighted.then(|| ui.push_style_color(StyleColor::Button, lit));
        icons.command_button(ui, label, action, state, size, actions);
    }
}
