// SPDX-License-Identifier: GPL-2.0-only
//! View > Visibility panel and Inspect > Analysis panel controls.
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(super) fn draw_visibility_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let has_doc = state.document.is_some();
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    let disabled = ui.begin_disabled(!has_doc);
    owners.workspace.pending_layout |= owners.workspace.object_visibility.ribbon(
        ui,
        icons,
        (state.object_visibility.as_ref(), size0),
        actions,
    );
    drop(disabled);

    let entries = [
        ("Center of Gravity", "View.CenterOfGravity"),
        ("Analysis", "View.Analysis"),
        ("Mate Glyphs", "View.MateGlyphs"),
        ("Slice Graphics", "View.SliceGraphics"),
        ("Sketch Visibility", "View.SketchVisibility"),
    ];
    let (section_pos, section_size) = icons.appearance.cell(entries.len() + 1);
    icons.cursor(ui, origin, section_pos);
    owners.workspace.pending_layout |=
        crate::declarative::operation_dialogs::section_view::SectionViewUi::ribbon_menu(
            ui,
            icons,
            state,
            section_size,
            actions,
        );
    for (idx, (label, cmd)) in entries.into_iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx + 1);
        icons.cursor(ui, origin, pos);
        icons.command_button(
            ui,
            label,
            GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
    }
}

pub(super) fn draw_inspect_analysis_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let entries = [
        ("Zebra", "Inspect.Zebra"),
        ("Isophotes", "Inspect.Isophotes"),
        ("Gaussian Curvature", "Inspect.GaussianCurvature"),
        ("Mean Curvature", "Inspect.MeanCurvature"),
        ("Draft Angle", "Inspect.DraftAngle"),
        ("Curvature Comb", "Inspect.CurvatureComb"),
    ];
    for (idx, (label, cmd)) in entries.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(idx);
        icons.cursor(ui, origin, position);
        icons.command_button(
            ui,
            label,
            GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
    }
}

pub(super) fn appearance_controls(
    ui: &Ui,
    state: &GuiCommandState,
    editor: &mut crate::theme_editor::GuiThemeEditor,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if let Some(theme) = &state.theme {
        theme.controls(ui, actions);
    }
    if let Some(palette) = &state.color_scheme {
        palette.controls(ui, actions);
    }
    state.theme.is_some() && crate::theme_editor::launcher(ui, editor, icons)
}
