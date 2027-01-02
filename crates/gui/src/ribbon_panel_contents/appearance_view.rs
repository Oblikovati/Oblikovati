// SPDX-License-Identifier: GPL-2.0-only
//! View commands keep their menus and window actions in icon-only layouts.
use super::*;

pub(super) fn windows(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    owners.workspace.user_interface_menu(ui, size0, Some(icons));
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    owners
        .workspace
        .switcher
        .menu(ui, size1, state, actions, Some(icons));
    draw_new_window_button(ui, origin, state, icons, actions);
}

fn draw_new_window_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    icons.cursor(ui, origin, icons.appearance.cell(2).0);
    let single = icons.appearance.single_cell();
    let act = GuiShellAction::NewDocumentWindow;
    icons.command_button(ui, "New", act, state, single, actions);
}

pub(super) fn theme(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    editor: &mut crate::theme_editor::GuiThemeEditor,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let compact = icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Compact;
    state.theme.iter().for_each(|t| t.controls(ui, actions));
    let column = 176. + ui.calc_text_size("Colour scheme")[0];
    let second = theme_second_pos(icons, compact, column);
    icons.cursor(ui, origin, second);
    state
        .color_scheme
        .iter()
        .for_each(|s| s.controls(ui, actions));
    state.theme.is_some() && draw_theme_launcher(ui, origin, editor, icons, compact, column)
}

fn theme_second_pos(icons: &crate::icons::GuiRibbonIcons, compact: bool, column: f32) -> [f32; 2] {
    if compact {
        [column, 0.]
    } else {
        [0., icons.appearance.cell(1).0[1]]
    }
}

fn draw_theme_launcher(
    ui: &Ui,
    origin: [f32; 2],
    editor: &mut crate::theme_editor::GuiThemeEditor,
    icons: &crate::icons::GuiRibbonIcons,
    compact: bool,
    column: f32,
) -> bool {
    let pos = [if compact { 2. * column } else { column }, 0.];
    icons.cursor(ui, origin, pos);
    crate::theme_editor::launcher_icon(ui, editor, icons, icons.appearance.cell(0).1)
}
