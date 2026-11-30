// SPDX-License-Identifier: GPL-2.0-only
//! Freeform > Modify > Crease Edges split button and dropdown menu (#3918).
use crate::{
    GuiCommandState, GuiFreeformAction, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

const POPUP_ID: &str = "##freeform-crease-edges-menu";

/// Draw the Freeform Modify panel controls (Crease Edges split button + dropdown menu).
pub(crate) fn draw(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos);
    let primary = GuiShellAction::Freeform(GuiFreeformAction::OpenCrease);
    crate::chrome::command_control(ui, "Crease Edges", primary, state, actions, || {
        icons.button(
            ui,
            "Crease Edges",
            IconGlyph::FreeformCreaseEdges,
            crate::ribbon_split::primary_size(size),
        )
    });
    if crate::ribbon_split::trigger(ui, icons, "##crease-edges-variants", size[1]) {
        ui.open_popup(POPUP_ID);
    }
    draw_variants_popup(ui, state, icons, actions);
    let (bridge_pos, bridge_size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, bridge_pos);
    icons.command_button(
        ui,
        "Bridge",
        GuiShellAction::Freeform(GuiFreeformAction::OpenBridge),
        state,
        bridge_size,
        actions,
    );
    let (match_pos, match_size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, match_pos);
    icons.command_button(
        ui,
        "Match Edge",
        GuiShellAction::Freeform(GuiFreeformAction::MatchEdge(
            crate::GuiFreeformMatchEdgeAction::Open,
        )),
        state,
        match_size,
        actions,
    );
}

fn draw_variants_popup(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(POPUP_ID) else {
        return;
    };
    let _button_color =
        ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::PopupBg));
    menu_item(
        ui,
        state,
        icons,
        "Crease Edges",
        GuiShellAction::Freeform(GuiFreeformAction::OpenCrease),
        actions,
    );
    menu_item(
        ui,
        state,
        icons,
        "Uncrease Edges",
        GuiShellAction::Freeform(GuiFreeformAction::OpenUncrease),
        actions,
    );
}

fn menu_item(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    label: &str,
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let _disabled = ui.begin_disabled(!action.dispatchable(state));
    let clicked = widget_abi::icon_button(
        ui,
        label,
        IconButtonPresentation {
            texture: icons.key(IconGlyph::FreeformCreaseEdges, IconSize::Small),
            size: icons.cell([200., 22.]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    );
    if clicked {
        actions.push(action);
        ui.close_current_popup();
    }
}
