// SPDX-License-Identifier: GPL-2.0-only
//! Working Tools controls retain their actions in icon-only layouts.
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::icons::IconGlyph;

/// Draw the main-panel menu and report whether the pointer is on its trigger or popup.
pub(crate) fn highlight_new(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    ribbon_bottom: f32,
) -> bool {
    const MENU: &str = "##highlight-new-menu";
    let clicked = draw_highlight_new_trigger(ui, origin, icons);
    let trigger_hovered = ui.is_item_hovered();
    if clicked {
        ui.open_popup(MENU);
        let top = ui.item_rect_max()[1].max(ribbon_bottom);
        crate::widget_abi::next_window_position(ui, [ui.item_rect_min()[0], top]);
    }
    let Some(_popup) = ui.popup_menu(MENU) else {
        return trigger_hovered;
    };
    ui.plain_text("No release highlights available");
    trigger_hovered || ui.is_window_hovered()
}

fn draw_highlight_new_trigger(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    let (position, size) = icons.appearance.cell(3);
    if icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal {
        icons.cursor(ui, origin, [156., position[1]]);
        crate::widget_abi::button(ui, "Highlight New ▼", icons.cell(size))
    } else {
        icons.cursor(ui, origin, position);
        icons.button(ui, "Highlight New", IconGlyph::Preferences, size)
    }
}

pub(super) fn options(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let normal = owners.icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal;
    let (_, size) = owners.icons.appearance.cell(0);
    let options_size = if normal { [150., size[1]] } else { size };
    let application = draw_app_options_button(ui, origin, state, owners, options_size);
    let document = draw_doc_settings_button(ui, origin, state, owners, options_size, actions);
    draw_customize_button(ui, origin, state, owners, normal);
    application || document
}

fn draw_app_options_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    size: [f32; 2],
) -> bool {
    owners
        .icons
        .cursor(ui, origin, owners.icons.appearance.cell(0).0);
    let _dis = ui.begin_disabled(state.ui_scale.is_none());
    let clicked = owners
        .icons
        .button(ui, "Application Options", IconGlyph::Preferences, size);
    if owners.tools_application_tip {
        crate::ribbon_key_tips::badge(ui, "OA");
    }
    if clicked {
        owners.preferences.request();
    }
    clicked
}

fn draw_doc_settings_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    owners
        .icons
        .cursor(ui, origin, owners.icons.appearance.cell(1).0);
    let disabled = state.document_units.is_none() || state.transaction_open || owners.home_active;
    let _dis = ui.begin_disabled(disabled);
    let clicked = owners
        .icons
        .button(ui, "Document Settings", IconGlyph::Preferences, size);
    if owners.tools_document_tip {
        crate::ribbon_key_tips::badge(ui, "OD");
    }
    if clicked {
        actions.push(crate::ShellPanelKind::DocumentSettings.open_action());
    }
    clicked
}

fn draw_customize_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    normal: bool,
) {
    let (mut pos, size) = owners.icons.appearance.cell(2);
    if normal {
        pos[0] = 156.;
    }
    owners.icons.cursor(ui, origin, pos);
    let disabled =
        state.document_type != Some(oblikovati_api::types::DOCUMENT_PART) || owners.home_active;
    let _dis = ui.begin_disabled(disabled);
    let customize = owners
        .icons
        .button(ui, "Customize", IconGlyph::Customize, size);
    owners
        .customization
        .ribbon_button(ui, owners.active_tab, customize);
}
pub(super) fn find(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let disabled = ui.begin_disabled(
        owners.home_active
            || state
                .browser
                .as_ref()
                .is_none_or(|browser| browser.kind == crate::GuiBrowserKind::Drawing),
    );
    let size = owners.icons.appearance.single_cell();
    if owners.icons.button(ui, "Find", IconGlyph::Find, size) {
        owners.workspace.request_find();
    }
    drop(disabled);
}
