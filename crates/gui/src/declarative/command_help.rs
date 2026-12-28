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
        "Sketch3D.Bend" => Some(BEND.to_owned()),
        "Sketch3D.SilhouetteCurve" => Some(SILHOUETTE_CURVE.to_owned()),
        "Sketch3D.CenterPoint" => Some(CENTER_POINT.to_owned()),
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
const BEND: &str = "Bend\n\
    Places tangent corner fillets on 3D lines.\n\
    Equal constrains radii of successively placed bends of the same radius.";
const SILHOUETTE_CURVE: &str = "Silhouette Curve\n\
    Creates an associative 3D curve along the outer boundary determined by a direction vector.\n\
    Select a work plane, planar face, edge, or axis as the direction; faces in the pull direction are ignored.";
const CENTER_POINT: &str = "Point, Center Point\n\
    The Point command creates a sketch point or center point according to the Center Point switch.\n\
    The switch also applies to points imported from Excel, and center points serve as hole locations.\n\
    Selecting an existing point and reversing the switch changes that point's type.";
