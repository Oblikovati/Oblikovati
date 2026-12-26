// SPDX-License-Identifier: GPL-2.0-only
//! Searchable command catalog for the application-bar Command Search popup.
use crate::GuiShellAction;

pub(crate) struct SearchableCommand {
    pub label: &'static str,
    pub category: &'static str,
    pub keywords: &'static str,
    pub action: fn() -> GuiShellAction,
}

pub(crate) const COMMANDS: &[SearchableCommand] = &[
    SearchableCommand {
        label: "Constraint Visibility",
        category: "3D Sketch > Constrain > Constraint Visibility",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.ConstraintVisibility"),
    },
    SearchableCommand {
        label: "Dimension",
        category: "3D Sketch > Constrain > Dimension",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Dimension"),
    },
    SearchableCommand {
        label: "Driven Dimension",
        category: "3D Sketch > Format > Driven Dimension",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.DrivenDimension"),
    },
    SearchableCommand {
        label: "Tangent",
        category: "3D Sketch > Constrain > Tangent",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Tangent"),
    },
    SearchableCommand {
        label: "Smooth (G2)",
        category: "3D Sketch > Constrain > Smooth (G2)",
        keywords: "smooth g2 curvature",
        action: || GuiShellAction::Command("Sketch3D.Smooth"),
    },
    SearchableCommand {
        label: "Smooth (G2)",
        category: "Sketch > Constrain > Smooth (G2)",
        keywords: "smooth g2 curvature",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Smooth),
    },
    SearchableCommand {
        label: "Parallel",
        category: "3D Sketch > Constrain > Parallel",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Parallel"),
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "3D Sketch > Constrain > Perpendicular",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Perpendicular"),
    },
    SearchableCommand {
        label: "Colinear",
        category: "3D Sketch > Constrain > Colinear",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Collinear"),
    },
    SearchableCommand {
        label: "Equal",
        category: "3D Sketch > Constrain > Equal",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Equal"),
    },
    SearchableCommand {
        label: "Equal",
        category: "Sketch > Constrain > Equal",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Equal),
    },
    SearchableCommand {
        label: "Fix",
        category: "3D Sketch > Constrain > Fix",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Fix"),
    },
    SearchableCommand {
        label: "Coincident",
        category: "3D Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::Command("Sketch3D.Coincident"),
    },
    SearchableCommand {
        label: "X Parallel",
        category: "3D Sketch > Constrain > X Parallel",
        keywords: "parallel x axis",
        action: || GuiShellAction::Command("Sketch3D.ParallelX"),
    },
    SearchableCommand {
        label: "Y Parallel",
        category: "3D Sketch > Constrain > Y Parallel",
        keywords: "parallel y axis",
        action: || GuiShellAction::Command("Sketch3D.ParallelY"),
    },
    SearchableCommand {
        label: "Z Parallel",
        category: "3D Sketch > Constrain > Z Parallel",
        keywords: "parallel z axis",
        action: || GuiShellAction::Command("Sketch3D.ParallelZ"),
    },
    SearchableCommand {
        label: "XY Parallel",
        category: "3D Sketch > Constrain > XY Parallel",
        keywords: "parallel xy plane",
        action: || GuiShellAction::Command("Sketch3D.ParallelXY"),
    },
    SearchableCommand {
        label: "YZ Parallel",
        category: "3D Sketch > Constrain > YZ Parallel",
        keywords: "parallel yz plane",
        action: || GuiShellAction::Command("Sketch3D.ParallelYZ"),
    },
    SearchableCommand {
        label: "XZ Parallel",
        category: "3D Sketch > Constrain > XZ Parallel",
        keywords: "parallel xz plane",
        action: || GuiShellAction::Command("Sketch3D.ParallelXZ"),
    },
    SearchableCommand {
        label: "Extrude",
        category: "3D Model > Create > Extrude",
        keywords: "extrude boss cut",
        action: || GuiShellAction::OpenExtrude,
    },
    SearchableCommand {
        label: "Revolve",
        category: "3D Model > Create > Revolve",
        keywords: "revolve lathe",
        action: || GuiShellAction::Command("Create.Revolve"),
    },
    SearchableCommand {
        label: "Fillet",
        category: "3D Model > Modify > Fillet",
        keywords: "fillet round",
        action: || GuiShellAction::OpenFillet,
    },
    SearchableCommand {
        label: "Chamfer",
        category: "3D Model > Modify > Chamfer",
        keywords: "chamfer bevel",
        action: || GuiShellAction::OpenChamfer,
    },
    SearchableCommand {
        label: "Shell",
        category: "3D Model > Modify > Shell",
        keywords: "shell hollow",
        action: || GuiShellAction::OpenShellFeature,
    },
    SearchableCommand {
        label: "Mirror",
        category: "3D Model > Pattern > Mirror",
        keywords: "mirror equal symmetric",
        action: || GuiShellAction::Command("Pattern.Mirror"),
    },
    SearchableCommand {
        label: TANGENT_PLANE,
        category: "3D Sketch > Work Features > Tangent to Surface and Parallel to Plane",
        keywords: "work plane tangent",
        action: tangent_plane,
    },
    SearchableCommand {
        label: TANGENT_PLANE,
        category: "3D Model > Work Features > Tangent to Surface and Parallel to Plane",
        keywords: "work plane tangent",
        action: tangent_plane,
    },
];

const TANGENT_PLANE: &str = "Tangent to Surface and Parallel to Plane";

/// The ribbons of the part and of the 3D sketch have the same command.
fn tangent_plane() -> GuiShellAction {
    GuiShellAction::Command("Work.Plane.TangentParallel")
}
