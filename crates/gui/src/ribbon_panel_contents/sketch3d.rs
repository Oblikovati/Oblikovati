// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon panel controls.
use super::*;
#[path = "sketch3d_constrain.rs"]
mod constrain;
pub(super) use constrain::constrain_controls;

fn draw_grid(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = icons.appearance.cell(idx);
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

pub(super) fn draw_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        ui,
        origin,
        state,
        icons,
        &[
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
        ],
        actions,
    );
}

pub(super) fn modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        ui,
        origin,
        state,
        icons,
        &[
            ("Bend", "Sketch3D.Bend"),
            ("Extend", "Sketch3D.Extend"),
            ("Trim", "Sketch3D.Trim"),
            ("Split", "Sketch3D.Split"),
            ("3D Transform", "Sketch3D.Transform"),
        ],
        actions,
    );
}

pub(super) fn format_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        ui,
        origin,
        state,
        icons,
        &[
            ("Construction", "Sketch3D.Construction"),
            ("Driven Dimension", "Sketch3D.DrivenDimension"),
        ],
        actions,
    );
}

pub(super) fn pattern_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_grid(
        ui,
        origin,
        state,
        icons,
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
        ui,
        origin,
        state,
        icons,
        &[("Points", "Sketch3D.ImportPoints")],
        actions,
    );
}

pub(super) fn tip_text(ui: &Ui, text: &str) {
    ui.text(text);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, text, true);
}
