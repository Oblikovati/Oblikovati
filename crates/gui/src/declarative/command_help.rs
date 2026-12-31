// SPDX-License-Identifier: GPL-2.0-only
//! The help texts that the buttons of the ribbon show below the pointer (#4431).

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
        _ => fixed_help(command).map(str::to_owned),
    }
}

/// The texts that name no axis and no plane.
fn fixed_help(command: &str) -> Option<&'static str> {
    match command {
        "Sketch3D.Coincident" => Some(COINCIDENT),
        "Sketch3D.Parallel" => Some(PARALLEL),
        "Sketch3D.Perpendicular" => Some(PERPENDICULAR),
        "Sketch3D.ShowConstraints" => Some(SHOW_CONSTRAINTS),
        "Sketch3D.Trim" => Some(TRIM),
        "Sketch3D.Extend" => Some(EXTEND),
        "Sketch3D.Split" => Some(SPLIT),
        "Assembly.Joint" => Some(JOINT),
        "Sketch3D.Bend" => Some(BEND),
        "Sketch3D.SilhouetteCurve" => Some(SILHOUETTE_CURVE),
        "Sketch3D.CurveOnFace" => Some(CURVE_ON_FACE),
        "Sketch3D.IncludeGeometry" => Some(INCLUDE_GEOMETRY),
        "Sketch3D.CenterPoint" => Some(CENTER_POINT),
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
const SPLIT: &str = "Split\n\
    Splits curve entities into two or more sections.\n\
    In a 3D sketch, curves split to an intersection with a face, work plane, or surface.";
const JOINT: &str = "Joint\n\
    Joints determine component placement and motion.\n\
    A joint fully defines component range of motion, placement, and behavior.\n\
    All joint types except Rigid can be animated.";
const BEND: &str = "Bend\n\
    Places tangent corner fillets on 3D lines.\n\
    Equal constrains radii of successively placed bends of the same radius.";
const SILHOUETTE_CURVE: &str = "Silhouette Curve\n\
    Creates an associative 3D curve along the outer boundary determined by a direction vector.\n\
    Select a work plane, planar face, edge, or axis as the direction; faces in the pull direction are ignored.";
const CURVE_ON_FACE: &str = "Curve on Face\n\
    Creates an associative 3D curve directly on a face.\n\
    Use constraints to associate the curve with edges or vertices.\n\
    The curve is constrained to the face of the part.";
const INCLUDE_GEOMETRY: &str = "Include Geometry\n\
    Copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch.\n\
    The copies are associative, and a 3D sweep can use them as paths.\n\
    In a 2D sketch, Project Geometry does the equivalent work.";
const CENTER_POINT: &str = "Point, Center Point\n\
    The Point command creates a sketch point or center point according to the Center Point switch.\n\
    The switch also applies to points imported from Excel, and center points serve as hole locations.\n\
    Selecting an existing point and reversing the switch changes that point's type.";
