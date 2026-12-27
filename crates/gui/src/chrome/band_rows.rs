// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon band rows: application controls, File menu row, tab bar, and panel row.
use super::{
    APPLICATION_BAR_TRAILING_RESERVED, RibbonDrawOwners, application_bar_height, document_title,
    side, tab_overflow,
};
use crate::application::ribbon_display::RibbonPlacement;
use crate::ribbon::RibbonFrame;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{Ui, WindowFlags};

pub(super) fn ribbon_contents(
    ui: &Ui,
    request: &GuiFrameRequest,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    (frame, open_menu): (&RibbonFrame, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    application_controls_row(ui, request, owners, actions);
    let tab_top = application_bar_height(owners.icons) + 1.;
    let row_h = tab_overflow::tab_row_height(ui);
    crate::widget_abi::cursor_position(ui, [0., tab_top]);
    ribbon_menu_row(ui, request, owners, actions);
    if owners.ribbon.display.placement == RibbonPlacement::Top {
        draw_top_ribbon_rows(
            ui,
            commands,
            owners,
            frame,
            (tab_top, row_h, open_menu),
            actions,
        );
    }
    crate::theme_editor::panel(
        ui,
        request.commands.theme.as_ref(),
        owners.theme_editor,
        actions,
    );
}

fn draw_top_ribbon_rows(
    ui: &Ui,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    frame: &RibbonFrame,
    (tab_top, row_h, open_menu): (f32, f32, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    ui.same_line();
    tab_overflow::draw(ui, owners.ribbon, frame);
    draw_ribbon_display_controls(ui, commands, owners, (tab_top, row_h, open_menu));
    ribbon_panel_row(ui, commands, owners, actions, tab_top + row_h);
}

fn draw_ribbon_display_controls(
    ui: &Ui,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    (tab_top, row_h, open_menu): (f32, f32, bool),
) {
    let x = ui.window_size()[0] - tab_overflow::RIBBON_CONTROL_WIDTH;
    let pos = [x, tab_top + (row_h - 22.) * 0.5];
    let r = &mut *owners.ribbon;
    r.display.control(ui, pos, owners.icons, &r.tips, open_menu);
    // #3856: adopt selector changes before the row takes its visibility snapshot.
    let panels = crate::ribbon_panels::available_panels(r.active, commands, &r.customization);
    r.display
        .panel_selector(ui, r.active, commands, &panels, tab_top + row_h * 0.5);
}

fn application_controls_row(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::widget_abi::cursor_position(ui, [10., 4.]);
    let w = (ui.window_size()[0] - APPLICATION_BAR_TRAILING_RESERVED - 10.).max(1.);
    let _pad = crate::widget_abi::window_padding(ui, [0., 0.]);
    let h = application_bar_height(owners.icons);
    let flags = WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE;
    if crate::widget_abi::child_region(ui, "##application-bar-controls", [w, h - 4.], 0., flags)
        .visible
    {
        draw_app_bar_contents(ui, request, owners, h, actions);
    }
}

fn draw_app_bar_contents(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    height: f32,
    actions: &mut Vec<GuiShellAction>,
) {
    owners
        .icons
        .brand_mark(ui, !owners.quick_access.below_ribbon);
    if !owners.quick_access.below_ribbon {
        let (icons, cat, tips) = (owners.icons, owners.catalog, &owners.ribbon.tips);
        owners
            .quick_access
            .row(ui, icons, cat, &request.commands, actions, tips);
    }
    document_title::draw(ui, &request.commands, owners.home_active, height);
    let (icons, cat, router, ev) = (
        owners.icons,
        owners.catalog,
        owners.router,
        &mut *owners.declarative_events,
    );
    owners
        .command_search
        .draw_in_app_bar(ui, icons, cat, router, ev);
}

fn ribbon_menu_row(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let size = [file_menu_width(ui), tab_overflow::tab_row_height(ui)];
    let _pad = crate::widget_abi::frame_padding(ui, tab_overflow::tab_item_padding(ui));
    let flags = WindowFlags::MENU_BAR;
    if crate::widget_abi::child_region(ui, "##ribbon-menu-row", size, 0., flags).visible {
        ui.menu_bar(|| {
            let tips = owners.ribbon.tips.tabs();
            owners
                .files
                .menu(ui, &request.commands, actions, tips, owners.icons);
        });
    }
}

fn file_menu_width(ui: &Ui) -> f32 {
    let style = ui.clone_style();
    (ui.calc_text_size("File")[0]
        + style.frame_padding[0] * 2.
        + style.item_spacing[0]
        + style.window_padding[0] * 2.)
        .max(40.)
}

fn ribbon_panel_row(
    ui: &Ui,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
    top: f32,
) {
    crate::widget_abi::cursor_position(ui, [8., top]);
    let mut icons = owners.icons.clone();
    icons.appearance = owners.ribbon.display.appearance;
    let tip = owners
        .ribbon
        .tips
        .create_group_tip(owners.ribbon.display.mode);
    side::with_ribbon_panel_owners(owners, &icons, tip, |tab, po, panels, disp| {
        crate::ribbon_panels::draw_panels(ui, tab, commands, po, panels, disp, actions);
    });
}
