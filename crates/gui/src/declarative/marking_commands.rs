// SPDX-License-Identifier: GPL-2.0-only
//! The commands that the user can put in the marking menu of each environment (#4422).
use oblikovati_api::types::{
    BASE_ENVIRONMENT, Environment, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT,
};

const PART: &[(&str, &str)] = &[
    ("Create.Extrude", "Extrude"),
    ("Create.Revolve", "Revolve"),
    ("Create.Sweep", "Sweep"),
    ("Create.Loft", "Loft"),
    ("Create.Rib", "Rib"),
    ("Modify.Hole", "Hole"),
    ("Modify.Fillet", "Fillet"),
    ("Modify.Chamfer", "Chamfer"),
    ("Modify.Shell", "Shell"),
    ("Modify.Draft", "Draft"),
    ("Modify.Combine", "Combine"),
    ("Pattern.Rectangular", "Rectangular Pattern"),
    ("Pattern.Circular", "Circular Pattern"),
    ("Pattern.Mirror", "Mirror"),
    ("WorkPlane.Offset", "Offset Plane"),
    ("Sketch.Create2D", "New Sketch"),
    ("Inspect.Measure", "Measure"),
    ("Manage.Parameters", "Parameters"),
    ("View.Home", "Home View"),
    ("edit.undo", "Undo"),
    ("edit.redo", "Redo"),
];

const SKETCH: &[(&str, &str)] = &[
    ("Sketch.Line", "Create Line"),
    ("Sketch.Rectangle", "Rectangle"),
    ("Sketch.Circle", "Circle"),
    ("Sketch.Arc", "Three Point Arc"),
    ("Sketch.Slot", "Slot"),
    ("Sketch.Polygon", "Polygon"),
    ("Sketch.Spline", "Spline"),
    ("Sketch.Point", "Point"),
    ("Sketch.Dimension", "General Dimension"),
    ("Sketch.Trim", "Trim"),
    ("Sketch.Offset", "Offset"),
    ("Sketch.ProjectGeometry", "Project Geometry"),
    ("Sketch.Coincident", "Coincident"),
    ("Sketch.Horizontal", "Horizontal"),
    ("Sketch.Vertical", "Vertical"),
    ("Sketch.ShowConstraints", "Show Constraints"),
    ("Sketch.Finish", "Finish Sketch"),
    ("View.Home", "Home View"),
    ("edit.undo", "Undo"),
    ("edit.redo", "Redo"),
];

const SKETCH_3D: &[(&str, &str)] = &[
    ("Sketch3D.Line", "Create 3D Line"),
    ("Sketch3D.Bend", "Bend"),
    ("Sketch3D.Arc", "Three Point Arc"),
    ("edit.undo", "Undo"),
    ("Sketch3D.Helix", "Helical Curve"),
    ("Sketch3D.Dimension", "General Dimension"),
    ("Sketch3D.Include", "Include Geometry"),
    ("Sketch3D.Finish", "Finish 3D Sketch"),
];

/// The (command, name) pairs of `environment`; example: the Customize window lists them.
///
/// # Example
/// ```
/// use oblikovati_api::types::SKETCH_ENVIRONMENT;
/// let commands = oblikovati_gui::marking_commands(SKETCH_ENVIRONMENT);
/// assert!(commands.contains(&("Sketch.Finish", "Finish Sketch")));
/// ```
pub const fn marking_commands(environment: Environment) -> &'static [(&'static str, &'static str)] {
    match environment {
        BASE_ENVIRONMENT => PART,
        SKETCH_ENVIRONMENT => SKETCH,
        SKETCH3_D_ENVIRONMENT => SKETCH_3D,
        _ => &[],
    }
}
