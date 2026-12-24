// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon Constrain panel controls.
use super::super::*;

pub(crate) fn constrain_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
        ("Dimension", "Sketch3D.Dimension"),
        ("Coincident", "Sketch3D.Coincident"),
        ("Perpendicular", "Sketch3D.Perpendicular"),
        ("Parallel", "Sketch3D.Parallel"),
        ("Tangent", "Sketch3D.Tangent"),
        ("Smooth (G2)", "Sketch3D.Smooth"),
        ("Colinear", "Sketch3D.Collinear"),
        ("Equal", "Sketch3D.Equal"),
        ("Fix", "Sketch3D.Fix"),
        ("X Parallel", "Sketch3D.ParallelX"),
        ("Y Parallel", "Sketch3D.ParallelY"),
        ("Z Parallel", "Sketch3D.ParallelZ"),
        ("XY Parallel", "Sketch3D.ParallelXY"),
        ("YZ Parallel", "Sketch3D.ParallelYZ"),
        ("XZ Parallel", "Sketch3D.ParallelXZ"),
        ("Show Constraints", "Sketch3D.ShowConstraints"),
        ("Constraint Visibility", "Sketch3D.ConstraintVisibility"),
    ];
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
