// SPDX-License-Identifier: GPL-2.0-only
//! The rows of Command Search for the tools of the 3D Sketch ribbon tab (#4431).

use super::catalog::SearchableCommand;
use crate::GuiShellAction;

/// A row with the path "3D Sketch > panel > label" of the ribbon.
macro_rules! tool {
    ($panel:literal, $label:literal, $id:literal) => {
        SearchableCommand {
            label: $label,
            category: concat!("3D Sketch > ", $panel, " > ", $label),
            keywords: "",
            action: || GuiShellAction::Command($id),
        }
    };
}

pub(super) const TOOLS: &[SearchableCommand] = &[
    tool!("Draw", "Line", "Sketch3D.Line"),
    tool!("Draw", "Spline", "Sketch3D.Spline"),
    tool!("Draw", "Arc", "Sketch3D.Arc"),
    tool!("Draw", "Point", "Sketch3D.Point"),
    tool!("Draw", "Helical Curve", "Sketch3D.HelicalCurve"),
    tool!("Draw", "Equation Curve", "Sketch3D.EquationCurve"),
    tool!("Draw", "Intersection Curve", "Sketch3D.IntersectionCurve"),
    tool!("Draw", "Project to Surface", "Sketch3D.ProjectToSurface"),
    tool!("Draw", "Include Geometry", "Sketch3D.IncludeGeometry"),
    tool!("Draw", "Curve on Face", "Sketch3D.CurveOnFace"),
    tool!("Draw", "Silhouette Curve", "Sketch3D.SilhouetteCurve"),
    tool!("Modify", "Bend", "Sketch3D.Bend"),
    tool!("Modify", "Extend", "Sketch3D.Extend"),
    tool!("Modify", "Trim", "Sketch3D.Trim"),
    tool!("Modify", "Split", "Sketch3D.Split"),
    tool!("Modify", "3D Transform", "Sketch3D.Transform"),
    tool!("Format", "Construction", "Sketch3D.Construction"),
    tool!("Pattern", "Mirror", "Sketch3D.Mirror"),
    tool!("Insert", "Points", "Sketch3D.ImportPoints"),
];

#[cfg(test)]
#[path = "command_search_sketch3d_tests.rs"]
mod tests;
