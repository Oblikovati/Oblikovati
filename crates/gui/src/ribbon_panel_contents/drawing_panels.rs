// SPDX-License-Identifier: GPL-2.0-only
//! Drawing Place Views and Annotate ribbon panel controls.
use super::*;

fn draw_entries(
    (ui, origin, state, owners, actions): PanelEnv<'_, '_>,
    entries: &[(&str, &'static str)],
) {
    let icons = owners.icons;
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        draw_sheet_entry(ui, origin, icons, (idx, label, cmd), state, actions);
    }
}

fn draw_sheet_entry(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    (idx, label, cmd): (usize, &str, &'static str),
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = icons.appearance.cell(idx);
    icons.cursor(ui, origin, pos);
    let running = state.sheet_tool.command == Some(cmd);
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _hi = running.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    let action = GuiShellAction::Command(cmd);
    icons.command_button(ui, label, action, state, size, actions);
    if running {
        let role = crate::GuiAccessibleRole::Button;
        crate::accessibility::record_last_item_checked(ui, role, label, true, Some(true));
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

const BY_STANDARD: &str = "By Standard";
const STYLE_LIST_WIDTH: f32 = 160.;

/// The style of the selected dimension, and the list to give it a different one.
fn dimension_style_list((ui, origin, state, owners, actions): PanelEnv<'_, '_>, cell: usize) {
    let styles = &state.sheet_tool.styles;
    let (position, _) = owners.icons.appearance.cell(cell);
    owners.icons.cursor(ui, origin, position);
    let mut rows = vec![BY_STANDARD];
    rows.extend(styles.names.iter().map(String::as_str));
    let assigned = styles.assigned.as_deref().unwrap_or(BY_STANDARD);
    let mut chosen = rows.iter().position(|row| *row == assigned).unwrap_or(0);
    ui.set_next_item_width(STYLE_LIST_WIDTH);
    let list = ui.drop_list("##dimension-style", assigned).name(assigned);
    if list.enabled(styles.can_assign).choose(&mut chosen, &rows) {
        let style = (chosen > 0).then(|| rows[chosen].to_owned());
        let action = crate::GuiStyleEditorAction::Assign(style);
        actions.push(GuiShellAction::StyleEditor(action));
    }
}

pub(super) fn annotate_dimension((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    let entries = [
        ("General Dimension", "Drawing.GeneralDimension"),
        ("Baseline", "Drawing.BaselineDimension"),
        ("Baseline Set", "Drawing.BaselineSet"),
        ("Ordinate", "Drawing.OrdinateDimension"),
        ("Ordinate Set", "Drawing.OrdinateSet"),
        ("Chain", "Drawing.ChainDimension"),
        ("Hole and Thread", "Drawing.HoleThreadNote"),
        ("Chamfer", "Drawing.ChamferNote"),
    ];
    draw_entries((ui, origin, state, owners, actions), &entries);
    dimension_style_list((ui, origin, state, owners, actions), entries.len());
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
