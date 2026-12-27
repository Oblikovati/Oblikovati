// SPDX-License-Identifier: GPL-2.0-only
//! The help texts that the buttons of the 3D sketch show below the pointer (#4431).

/// The title and the lines for a command; `None` when its name says enough.
///
/// # Example
/// `command_help("Sketch3D.ParallelX")`
pub(crate) fn command_help(command: &str) -> Option<String> {
    match command {
        "Sketch3D.ParallelX" => Some(parallel_help("X Axis")),
        "Sketch3D.ParallelY" => Some(parallel_help("Y Axis")),
        "Sketch3D.ParallelZ" => Some(parallel_help("Z Axis")),
        "Sketch3D.ParallelXY" => Some(parallel_help("XY Plane")),
        "Sketch3D.ParallelYZ" => Some(parallel_help("YZ Plane")),
        "Sketch3D.ParallelXZ" => Some(parallel_help("XZ Plane")),
        "Sketch3D.Coincident" => Some(COINCIDENT.to_owned()),
        "Sketch3D.Parallel" => Some(PARALLEL.to_owned()),
        "Sketch3D.Perpendicular" => Some(PERPENDICULAR.to_owned()),
        "Sketch3D.ShowConstraints" => Some(SHOW_CONSTRAINTS.to_owned()),
        "Sketch3D.Trim" => Some(TRIM.to_owned()),
        "Sketch3D.Extend" => Some(EXTEND.to_owned()),
        _ => None,
    }
}

fn parallel_help(name: &str) -> String {
    format!(
        "Parallel with {name}\nConstrains the selected linear geometry parallel to the {name}.\n\
         Select sketch geometry or a spline handle."
    )
}

const COINCIDENT: &str = "Coincident\n\
    Constrains a point to other geometry of the 3D sketch.\n\
    Select a point or an endpoint, and then a point or a curve.";
const PARALLEL: &str = "Parallel\n\
    Constrains selected linear geometry to lie parallel.\n\
    Select sketch geometry, axes, planes, spline handles, or model geometry.";
const PERPENDICULAR: &str = "Perpendicular\n\
    Makes two lines of the 3D sketch perpendicular.\n\
    Select two lines of the sketch.";
const SHOW_CONSTRAINTS: &str = "Show Constraints\n\
    Displays the constraints of the sketch geometry that you select.\n\
    Use Constraint Visibility to filter the types that are displayed.";
const TRIM: &str = "Trim (X)\n\
    Trims a 3D sketch curve to the nearest intersecting curve.";
const EXTEND: &str = "Extend\n\
    Extends a curve to the nearest intersecting curve or selected boundary geometry.\n\
    Pausing over a curve previews the extension and clicking applies it, creating a coincident constraint.";
