// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon panel controls.
use super::*;
#[path = "sketch3d_constrain.rs"]
mod constrain;
pub(super) use constrain::constrain_controls;

const DRAW_ENTRIES: &[(&str, &str)] = &[
    ("Line", "Sketch3D.Line"),
    ("Spline", "Sketch3D.Spline"),
    ("Arc", "Sketch3D.Arc"),
    ("Point", "Sketch3D.Point"),
    ("Helical Curve", "Sketch3D.HelicalCurve"),
    ("Equation Curve", "Sketch3D.EquationCurve"),
    ("Intersection Curve", "Sketch3D.IntersectionCurve"),
    ("Project to Surface", "Sketch3D.ProjectToSurface"),
    ("Include Geometry", "Sketch3D.IncludeGeometry"),
    ("Curve on Face", "Sketch3D.CurveOnFace"),
    ("Silhouette Curve", "Sketch3D.SilhouetteCurve"),
];

const MODIFY_ENTRIES: &[(&str, &str)] = &[
    ("Bend", "Sketch3D.Bend"),
    ("Extend", "Sketch3D.Extend"),
    ("Trim", "Sketch3D.Trim"),
    ("Split", "Sketch3D.Split"),
    ("3D Transform", "Sketch3D.Transform"),
];

fn draw_grid(
    (ui, origin, state, icons): (
        &Ui,
        [f32; 2],
        &GuiCommandState,
        &crate::icons::GuiRibbonIcons,
    ),
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(ui, label, act, state, size, actions);
    }
}

pub(super) fn draw_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid((ui, origin, state, icons), DRAW_ENTRIES, actions);
}

pub(super) fn modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid((ui, origin, state, icons), MODIFY_ENTRIES, actions);
}

pub(super) fn format_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, entry) in format_entries(icons).into_iter().enumerate() {
        draw_format_entry((ui, origin, idx), entry, (state, icons), actions);
    }
}

type FormatEntry = (&'static str, GuiShellAction, Option<bool>);

fn format_entries(icons: &crate::icons::GuiRibbonIcons) -> [FormatEntry; 3] {
    use GuiShellAction as A;
    [
        ("Construction", A::Command("Sketch3D.Construction"), None),
        (
            "Center Point",
            A::ToggleCenterPointFormat,
            Some(icons.spatial_center_point),
        ),
        (
            "Driven Dimension",
            A::Command("Sketch3D.DrivenDimension"),
            None,
        ),
    ]
}

fn draw_format_entry(
    (ui, origin, idx): (&Ui, [f32; 2], usize),
    (label, act, checked): (&str, GuiShellAction, Option<bool>),
    (state, icons): (&GuiCommandState, &crate::icons::GuiRibbonIcons),
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = format_cell(icons, idx);
    icons.cursor(ui, origin, pos);
    match checked {
        Some(checked) => {
            icons.command_toggle_button(ui, (label, act), (state, size, checked), actions)
        }
        None => icons.command_button(ui, label, act, state, size, actions),
    }
}

fn format_cell(icons: &crate::icons::GuiRibbonIcons, index: usize) -> ([f32; 2], [f32; 2]) {
    if icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal {
        ([0., index as f32 * 22.], [108., 20.])
    } else {
        icons.appearance.cell(index)
    }
}

pub(super) fn pattern_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        (ui, origin, state, icons),
        &[("Mirror", "Sketch3D.Mirror")],
        actions,
    );
}

pub(super) fn insert_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        (ui, origin, state, icons),
        &[
            ("Points", "Sketch3D.ImportPoints"),
            ("ACAD", "Sketch3D.InsertAcad"),
        ],
        actions,
    );
}
