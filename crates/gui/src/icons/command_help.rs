// SPDX-License-Identifier: GPL-2.0-only
//! The help texts that the buttons of the 3D sketch show below the pointer (#4431).

/// The title and the lines for a command; `None` when its name says enough.
///
/// # Example
/// `command_help("Sketch3D.ParallelX")`
pub(super) fn command_help(command: &str) -> Option<String> {
    let axis = |name: &str| {
        format!(
            "Parallel with {name}\nConstrains the selected linear geometry parallel to the {name}.\n\
             Select sketch geometry or a spline handle."
        )
    };
    let fixed = match command {
        "Sketch3D.ParallelX" => return Some(axis("X Axis")),
        "Sketch3D.ParallelY" => return Some(axis("Y Axis")),
        "Sketch3D.ParallelZ" => return Some(axis("Z Axis")),
        "Sketch3D.ParallelXY" => return Some(axis("XY Plane")),
        "Sketch3D.ParallelYZ" => return Some(axis("YZ Plane")),
        "Sketch3D.ParallelXZ" => return Some(axis("XZ Plane")),
        "Sketch3D.Coincident" => COINCIDENT,
        "Sketch3D.Parallel" => PARALLEL,
        "Sketch3D.Perpendicular" => PERPENDICULAR,
        "Sketch3D.ShowConstraints" => SHOW_CONSTRAINTS,
        _ => return None,
    };
    Some(fixed.to_owned())
}

const COINCIDENT: &str = "Coincident\n\
    Constrains a point to other geometry of the 3D sketch.\n\
    Select a point or an endpoint, and then a point or a curve.";
const PARALLEL: &str = "Parallel\n\
    Makes two lines of the 3D sketch parallel.\n\
    Select two lines of the sketch.";
const PERPENDICULAR: &str = "Perpendicular\n\
    Makes two lines of the 3D sketch perpendicular.\n\
    Select two lines of the sketch.";
const SHOW_CONSTRAINTS: &str = "Show Constraints\n\
    Displays the constraints of the sketch geometry that you select.\n\
    Use Constraint Visibility to filter the types that are displayed.";

#[cfg(test)]
#[path = "command_help_tests.rs"]
mod tests;
