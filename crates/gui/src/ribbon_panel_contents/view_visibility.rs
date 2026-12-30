// SPDX-License-Identifier: GPL-2.0-only
//! View > Visibility panel and Inspect > Analysis panel controls.
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const VISIBILITY_ENTRIES: &[(&str, &str)] = &[
    ("Center of Gravity", "View.CenterOfGravity"),
    ("Analysis", "View.Analysis"),
    ("Mate Glyphs", "View.MateGlyphs"),
    ("Slice Graphics", "View.SliceGraphics"),
    ("Sketch Visibility", "View.SketchVisibility"),
    ("Visible", "View.Visible"),
    ("Invisible", "View.Invisible"),
    ("Hide Unselected", "View.HideUnselected"),
    ("Toggle Visibility", "View.ToggleVisibility"),
    ("Bounding Box", "View.BoundingBox"),
    ("Template", "View.Template"),
    ("Pick Template", "Select.PickTemplate"),
    ("Pick Object", "Select.PickObject"),
    ("Transparency", "View.Transparency"),
    ("Draw Style", "View.DrawStyle"),
    ("View Flip", "View.Flip"),
    ("View Both", "View.Both"),
];

const INSPECT_ANALYSIS_ENTRIES: &[(&str, &str)] = &[
    ("Zebra", "Inspect.Zebra"),
    ("Isophotes", "Inspect.Isophotes"),
    ("Gaussian Curvature", "Inspect.GaussianCurvature"),
    ("Mean Curvature", "Inspect.MeanCurvature"),
    ("Draft Angle", "Inspect.DraftAngle"),
    ("Curvature Comb", "Inspect.CurvatureComb"),
];

pub(super) fn draw_visibility_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_visibility_menus(ui, origin, state, owners, actions);
    draw_command_entries(
        (ui, origin, state, owners.icons),
        VISIBILITY_ENTRIES,
        1,
        actions,
    );
}

fn draw_visibility_menus(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    let _dis = ui.begin_disabled(state.document.is_none());
    let vis = state.object_visibility.as_ref();
    let changed = owners
        .workspace
        .object_visibility
        .ribbon(ui, icons, (vis, size0), actions);
    owners.workspace.pending_layout |= changed;
    drop(_dis);
    draw_section_view_menu(ui, origin, state, owners, actions);
}

fn draw_section_view_menu(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let (pos, size) = icons.appearance.cell(VISIBILITY_ENTRIES.len() + 1);
    icons.cursor(ui, origin, pos);
    let sec = crate::declarative::operation_dialogs::section_view::SectionViewUi::ribbon_menu(
        ui, icons, state, size, actions,
    );
    owners.workspace.pending_layout |= sec;
}

pub(super) fn draw_inspect_analysis_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_command_entries(
        (ui, origin, state, owners.icons),
        INSPECT_ANALYSIS_ENTRIES,
        0,
        actions,
    );
}

fn draw_command_entries(
    (ui, origin, state, icons): (&Ui, [f32; 2], &GuiCommandState, &GuiRibbonIcons),
    entries: &[(&str, &'static str)],
    start_cell: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx + start_cell);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        if cmd == "View.Analysis" {
            let checked = state.analysis_visible;
            icons.command_toggle_button(ui, (label, act), (state, size, checked), actions);
        } else {
            icons.command_button(ui, label, act, state, size, actions);
        }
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
