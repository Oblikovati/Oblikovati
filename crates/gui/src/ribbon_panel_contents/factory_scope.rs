// SPDX-License-Identifier: GPL-2.0-only
//! Edit Factory Scope dropdown in Manage > Author for iPart factory documents (#3918).
use crate::declarative::view_models::ipart::GuiIpartEditScope as IpartEditScope;
use crate::{
    GuiCommandState, GuiIpartAction, GuiShellAction,
    icons::{GuiRibbonIcons, IconGlyph, IconSize},
    widget_abi::{self, IconButtonPresentation},
};
use imgui::{StyleColor, Ui};

const SCOPE_POPUP: &str = "##factory-scope-menu";
const POPUP_WIDTH: f32 = 200.;
const POPUP_ROW_HEIGHT: f32 = 24.;

/// Draw the Edit Factory Scope / Edit Member Scope selector when the active part is an iPart factory.
/// Example: `factory_scope::draw(ui, origin, state, owners.icons, actions)`.
pub(super) fn draw(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(document) = state.document else {
        return;
    };
    let Some(factory) = state
        .browser
        .as_ref()
        .and_then(|browser| browser.ipart_factory.as_ref())
    else {
        return;
    };
    let (position, size) = icons.appearance.cell(4);
    icons.cursor(ui, origin, position);
    let label = factory.edit_scope.label();
    let disabled = ui.begin_disabled(state.transaction_open);
    let primary_clicked = icons.button(ui, label, IconGlyph::EditFactoryScope, size);
    let trigger_clicked = crate::ribbon_split::trigger(ui, icons, "##factory-scope", size[1]);
    drop(disabled);
    if primary_clicked || trigger_clicked {
        ui.open_popup(SCOPE_POPUP);
    }
    draw_scope_popup(ui, document, factory.edit_scope, state, icons, actions);
}

fn draw_scope_popup(
    ui: &Ui,
    document: u64,
    active_scope: IpartEditScope,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(SCOPE_POPUP) else {
        return;
    };
    let _button_color =
        ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::PopupBg));
    for scope in [IpartEditScope::Factory, IpartEditScope::Member] {
        let action = GuiShellAction::Ipart(GuiIpartAction::SetScope { document, scope });
        let _disabled = ui.begin_disabled(!action.dispatchable(state));
        let _highlight = (scope == active_scope).then(|| {
            ui.push_style_color(StyleColor::Button, ui.style_color(StyleColor::ButtonActive))
        });
        if popup_row(ui, icons, scope.label()) {
            actions.push(action);
            ui.close_current_popup();
        }
    }
    let _disabled = ui.begin_disabled(true);
    let _ = popup_row(ui, icons, "Edit Multiple");
}

fn popup_row(ui: &Ui, icons: &GuiRibbonIcons, label: &str) -> bool {
    widget_abi::icon_button(
        ui,
        label,
        IconButtonPresentation {
            texture: icons.key(IconGlyph::EditFactoryScope, IconSize::Small),
            size: icons.cell([POPUP_WIDTH, POPUP_ROW_HEIGHT]),
            icon: icons.logical[IconSize::Small.index()],
            large: false,
            show_caption: true,
        },
    )
}
