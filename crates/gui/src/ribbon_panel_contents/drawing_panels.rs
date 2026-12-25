// SPDX-License-Identifier: GPL-2.0-only
//! Drawing Place Views and Annotate ribbon panel controls.
use super::*;

fn draw_entries(
    (ui, origin, state, owners, actions): PanelEnv<'_, '_>,
    entries: &[(&str, &'static str)],
) {
    let icons = owners.icons;
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx);
        icons.cursor(ui, origin, pos);
        let is_running = state.sheet_tool.command == Some(cmd);
        let lit = ui.style_color(imgui::StyleColor::ButtonActive);
        let _highlight = is_running.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
        icons.command_button(
            ui,
            label,
            GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
        if is_running {
            let role = crate::GuiAccessibleRole::Button;
            crate::accessibility::record_last_item_checked(ui, role, label, true, Some(true));
        }
    }
}

pub(super) fn drawing_views(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("Base", "Drawing.BaseView"),
            ("Projected", "Drawing.ProjectedView"),
            ("Auxiliary", "Drawing.AuxiliaryView"),
            ("Section", "Drawing.SectionView"),
            ("Detail", "Drawing.DetailView"),
            ("Overlay", "Drawing.OverlayView"),
        ],
    );
}

pub(super) fn drawing_modify(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("Align", "Drawing.AlignView"),
            ("Break", "Drawing.BreakView"),
            ("Break Out", "Drawing.BreakOut"),
            ("Crop", "Drawing.CropView"),
            ("Slice", "Drawing.SliceView"),
        ],
    );
}

pub(super) fn drawing_sketch(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("Start Sketch", "Drawing.StartSketch"),
            ("Line", "Drawing.SketchLine"),
            ("Circle", "Drawing.SketchCircle"),
            ("Rectangle", "Drawing.SketchRectangle"),
            ("Finish Sketch", "Drawing.FinishSketch"),
        ],
    );
}

pub(super) fn drawing_sheets(env: PanelEnv<'_, '_>) {
    draw_entries(env, &[("New Sheet", "Drawing.NewSheet")]);
}

pub(super) fn annotate_dimension(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("General Dimension", "Drawing.GeneralDimension"),
            ("Baseline", "Drawing.BaselineDimension"),
            ("Baseline Set", "Drawing.BaselineSet"),
            ("Ordinate", "Drawing.OrdinateDimension"),
            ("Ordinate Set", "Drawing.OrdinateSet"),
            ("Chain", "Drawing.ChainDimension"),
            ("Hole and Thread", "Drawing.HoleThreadNote"),
            ("Chamfer", "Drawing.ChamferNote"),
        ],
    );
}

pub(super) fn annotate_text(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("Text", "Drawing.Text"),
            ("Leader Text", "Drawing.LeaderText"),
        ],
    );
}

pub(super) fn annotate_table(env: PanelEnv<'_, '_>) {
    draw_entries(
        env,
        &[
            ("General Table", "Drawing.GeneralTable"),
            ("Parts List", "Drawing.PartsList"),
            ("Balloon", "Drawing.Balloon"),
            ("Hole Table", "Drawing.HoleTable"),
            ("Revision Table", "Drawing.RevisionTable"),
        ],
    );
}
