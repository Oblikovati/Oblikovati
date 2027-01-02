// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the subdivision tools (#4405). It has the fields of all tools, and the table tells
//! which of them each tool shows.
use super::table::TOOL_LABELS;
use crate::features::{
    field::{choice, one_pick, picks, quantity, toggle},
    spec::{open_section, prelude::*},
};

/// The names of the fields.
pub(super) mod fields {
    pub const OPERATION: &str = "operation";
    pub const PICK_TYPE: &str = "pickType";
    pub const EDGES: &str = "edges";
    pub const OTHER_EDGES: &str = "otherEdges";
    pub const FACES: &str = "faces";
    pub const OTHER_FACES: &str = "otherFaces";
    pub const VERTICES: &str = "vertices";
    pub const BODIES: &str = "bodies";
    pub const OFFSET_MODE: &str = "offsetMode";
    pub const BEVEL_WIDTH: &str = "bevelWidth";
    pub const BEVEL_SHARE: &str = "bevelShare";
    pub const DIVISIONS: &str = "divisions";
    pub const CROWN: &str = "crown";
    pub const EDGE_LOOP: &str = "edgeLoop";
    pub const SHARPNESS: &str = "sharpness";
    pub const KEEP_ORIGINAL: &str = "keepOriginal";
    pub const EXTRUDE_DISTANCE: &str = "extrudeDistance";
    pub const FILL_MODE: &str = "fillMode";
    pub const INSERT_MODE: &str = "insertMode";
    pub const PICK_LOOP: &str = "pickLoop";
    pub const EDGE_FLOW: &str = "edgeFlow";
    pub const INSERT_OFFSET: &str = "insertOffset";
    pub const PARAMETER: &str = "parameter";
    pub const PARAMETER_DISTANCE: &str = "parameterDistance";
    pub const SIDES_MODE: &str = "sidesMode";
    pub const PLANE_TYPE: &str = "planeType";
    pub const PROJECTION: &str = "projectionType";
    pub const PLANAR_LOOP: &str = "planarLoop";
    pub const LOCK_ENDS: &str = "lockEnds";
    /// `head` fills this field with the direction of the camera, thus the panel does not show it.
    pub const VIEW: &str = "viewDirection";
    /// A feature that has one piece of a result keeps the number of it here, which has no control.
    pub const PIECE: &str = "piece";
    pub const SMOOTH_MODE: &str = "smoothMode";
    pub const STRENGTH: &str = "strength";
    pub const THICKNESS: &str = "thickness";
    pub const CREASE_EDGES: &str = "creaseEdges";
    pub const WELD_TYPE: &str = "weldType";
    pub const WELD_TOLERANCE: &str = "weldTolerance";
    pub const CURVE: &str = "curve";
    pub const SURFACE: &str = "surface";
    pub const ALIGN: &str = "align";
    pub const APPROXIMATION: &str = "approximation";
    pub const CURVE_PROJECTION: &str = "curveProjection";
    pub const SURFACE_PROJECTION: &str = "surfaceProjection";
    pub const DISTRIBUTION: &str = "distribution";
    pub const MODIFY_RANGE: &str = "modifyRange";
    pub const RANGE_START: &str = "rangeStart";
    pub const RANGE_END: &str = "rangeEnd";
    pub const ROTATION: &str = "rotation";
    pub const FLIP_1: &str = "flip1";
    pub const FLIP_2: &str = "flip2";
    pub const PATH: &str = "path";
    pub const PROFILE: &str = "bridgeProfile";
    pub const CUT_POINTS: &str = "cutPoints";
    pub const EXTRUDE_TYPE: &str = "extrudeType";
    pub const DIRECTION_TYPE: &str = "directionType";
    pub const DIRECTION_AXIS: &str = "directionAxis";
    pub const DIRECTION_VECTOR: &str = "directionVector";
    /// The direction that an edited feature has, which has no control.
    pub const DIRECTION_KEPT: &str = "directionKept";
    pub const WELD_TOGETHER: &str = "weldTogether";
    pub const AS_NEW_BODIES: &str = "edgesAsNewBodies";
    pub const SEAM_TOLERANCE: &str = "seamTolerance";
    pub const SYMMETRY_PLANE: &str = "symmetryPlane";
    pub const RESET: &str = "reset";

    /// The fields that a tool can have, without its selections.
    pub const SETTINGS: &[&str] = &[
        PICK_TYPE,
        OFFSET_MODE,
        BEVEL_WIDTH,
        BEVEL_SHARE,
        DIVISIONS,
        CROWN,
        EDGE_LOOP,
        SHARPNESS,
        KEEP_ORIGINAL,
        EXTRUDE_DISTANCE,
        FILL_MODE,
        INSERT_MODE,
        PICK_LOOP,
        EDGE_FLOW,
        INSERT_OFFSET,
        PARAMETER,
        PARAMETER_DISTANCE,
        SIDES_MODE,
        PLANE_TYPE,
        PROJECTION,
        PLANAR_LOOP,
        LOCK_ENDS,
        VIEW,
        PIECE,
        SMOOTH_MODE,
        STRENGTH,
        THICKNESS,
        CREASE_EDGES,
        WELD_TYPE,
        WELD_TOLERANCE,
        EDGES,
        OTHER_EDGES,
        FACES,
        OTHER_FACES,
        VERTICES,
        BODIES,
        CURVE,
        SURFACE,
        ALIGN,
        APPROXIMATION,
        CURVE_PROJECTION,
        SURFACE_PROJECTION,
        DISTRIBUTION,
        MODIFY_RANGE,
        RANGE_START,
        RANGE_END,
        ROTATION,
        FLIP_1,
        FLIP_2,
        PATH,
        PROFILE,
        CUT_POINTS,
        EXTRUDE_TYPE,
        DIRECTION_TYPE,
        DIRECTION_AXIS,
        DIRECTION_VECTOR,
        DIRECTION_KEPT,
        WELD_TOGETHER,
        AS_NEW_BODIES,
        SEAM_TOLERANCE,
        SYMMETRY_PLANE,
    ];
}
use fields as f;

/// Panel text and API name.
type Names = &'static [(&'static str, &'static str)];

pub(super) const PLANES: Names = &[
    ("View Based", "view"),
    ("Best Fit", "fit"),
    ("X", "x"),
    ("Y", "y"),
    ("Z", "z"),
];
pub(super) const SMOOTH_MODES: Names = &[("Smooth", "smooth"), ("Relax", "relax")];
pub(super) const ALIGNED_PARTS: Names = &[
    ("Control Cage", "controlCage"),
    ("Limit Surface", "limitSurface"),
];
pub(super) const CURVE_PROJECTIONS: Names = &[
    ("Closest", "closest"),
    ("Normal", "normal"),
    ("View", "view"),
];
pub(super) const SURFACE_PROJECTIONS: Names =
    &[("Closest", "closest"), ("X", "x"), ("Y", "y"), ("Z", "z")];
pub(super) const DISTRIBUTIONS: Names = &[("Parameter", "parameter"), ("Arc Length", "arcLength")];
pub(super) const PROFILES: Names = &[("Linear", "linear"), ("Blend", "blend")];
pub(super) const EXTRUDE_DIRECTIONS: Names = &[("Normal", "normal"), ("Vector", "vector")];
pub(super) const WELDS: Names = &[
    ("To Target", "target"),
    ("To Midpoint", "midpoint"),
    ("To Tolerance", "tolerance"),
];

/// A button that gives each setting its first value. The selections and the tool stay.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: f::RESET,
    label: "Reset",
    press: |values| {
        values.retain(|field, value| {
            field == f::OPERATION || matches!(value, PanelValue::Selection(_))
        })
    },
};

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "edit_subdiv",
    "Edit Subdiv",
    &[
        choice(f::OPERATION, "Operation", TOOL_LABELS, "Bevel"),
        choice(f::PICK_TYPE, "Pick Type", &["Faces", "Edges"], "Edges"),
        picks(f::EDGES, "Edges", SelectorKind::Edge, 1, None),
        picks(f::OTHER_EDGES, "Second Edges", SelectorKind::Edge, 1, None),
        picks(f::FACES, "Faces", SelectorKind::Face, 1, None),
        picks(f::OTHER_FACES, "Second Faces", SelectorKind::Face, 1, None),
        picks(f::VERTICES, "Vertices", SelectorKind::Vertex, 1, None),
        picks(f::BODIES, "Bodies", SelectorKind::Body, 1, None),
        choice(
            f::OFFSET_MODE,
            "Offset Mode",
            &["Relative", "Distance"],
            "Distance",
        ),
        quantity(f::BEVEL_WIDTH, "Distance", Dimension::Length, "0.5 mm"),
        quantity(
            f::BEVEL_SHARE,
            "Relative Offset",
            Dimension::Unitless,
            "0.25",
        ),
        quantity(f::DIVISIONS, "Divisions", Dimension::Unitless, "1"),
        quantity(f::CROWN, "Crown", Dimension::Unitless, "1"),
        toggle(f::EDGE_LOOP, "Edge Loop", false),
        quantity(f::SHARPNESS, "Initial Sharpness", Dimension::Unitless, "1"),
        toggle(f::KEEP_ORIGINAL, "Keep Original", false),
        quantity(f::EXTRUDE_DISTANCE, "Distance", Dimension::Length, "10 mm"),
        choice(
            f::FILL_MODE,
            "Fill Hole Mode",
            &["Multiple Faces", "Single Face"],
            "Multiple Faces",
        ),
        choice(
            f::INSERT_MODE,
            "Insert Mode",
            &["Perpendicular", "Parallel Edges"],
            "Parallel Edges",
        ),
        toggle(f::PICK_LOOP, "Pick Edge Loop", true),
        toggle(f::EDGE_FLOW, "Edge Flow", false),
        choice(
            f::INSERT_OFFSET,
            "Offset Mode",
            &["Relative", "Distance"],
            "Relative",
        ),
        quantity(f::PARAMETER, "Parameter", Dimension::Unitless, "0"),
        quantity(
            f::PARAMETER_DISTANCE,
            "Parameter",
            Dimension::Length,
            "0 mm",
        ),
        choice(f::SIDES_MODE, "Sides Mode", &["Single", "Both"], "Single"),
        choice(
            f::PLANE_TYPE,
            "Plane Type",
            &["View Based", "Best Fit", "X", "Y", "Z"],
            "View Based",
        ),
        choice(
            f::PROJECTION,
            "Projection Type",
            &["Adaptive", "Closest"],
            "Closest",
        ),
        toggle(f::PLANAR_LOOP, "Pick Edge Loop", false),
        toggle(f::LOCK_ENDS, "Lock Ends", true),
        FieldBlueprint::Text {
            id: f::VIEW,
            label: "View Direction",
            required: false,
        },
        FieldBlueprint::Text {
            id: f::PIECE,
            label: "Piece",
            required: false,
        },
        choice(f::SMOOTH_MODE, "Mode", &["Smooth", "Relax"], "Smooth"),
        quantity(f::STRENGTH, "Strength", Dimension::Unitless, "0.1"),
        quantity(f::THICKNESS, "Distance", Dimension::Length, "20 mm"),
        toggle(f::CREASE_EDGES, "Crease Edges", false),
        choice(
            f::WELD_TYPE,
            "Weld Type",
            &["To Target", "To Midpoint", "To Tolerance"],
            "To Target",
        ),
        quantity(
            f::WELD_TOLERANCE,
            "Weld Tolerance",
            Dimension::Length,
            "1 mm",
        ),
        one_pick(f::CURVE, "Curve", SelectorKind::Curve),
        one_pick(f::SURFACE, "Surface", SelectorKind::Face),
        choice(
            f::ALIGN,
            "Align",
            &["Control Cage", "Limit Surface"],
            "Control Cage",
        ),
        choice(
            f::APPROXIMATION,
            "Approximation",
            &["Degree 2", "Degree 3"],
            "Degree 3",
        ),
        choice(
            f::CURVE_PROJECTION,
            "Projection Type",
            &["Closest", "Normal", "View"],
            "Closest",
        ),
        choice(
            f::SURFACE_PROJECTION,
            "Projection Direction",
            &["Closest", "X", "Y", "Z"],
            "Closest",
        ),
        choice(
            f::DISTRIBUTION,
            "Distribution Type",
            &["Parameter", "Arc Length"],
            "Parameter",
        ),
        toggle(f::MODIFY_RANGE, "Modify Range", true),
        quantity(f::RANGE_START, "Start", Dimension::Unitless, "0"),
        quantity(f::RANGE_END, "End", Dimension::Unitless, "1"),
        quantity(f::ROTATION, "Rotation", Dimension::Angle, "0 deg"),
        toggle(f::FLIP_1, "Flip Direction 1", false),
        toggle(f::FLIP_2, "Flip Direction 2", false),
        picks(f::PATH, "Path", SelectorKind::Curve, 0, Some(1)),
        choice(f::PROFILE, "Profile", &["Linear", "Blend"], "Linear"),
        // A place on an edge, or a vertex.
        picks(f::CUT_POINTS, "Cut Points", SelectorKind::Edge, 2, None),
        choice(
            f::EXTRUDE_TYPE,
            "Pick Type",
            &["Subdiv Faces", "Subdiv Edges", "All"],
            "Subdiv Faces",
        ),
        choice(
            f::DIRECTION_TYPE,
            "Direction Type",
            &["Normal", "Global", "Vector"],
            "Normal",
        ),
        choice(f::DIRECTION_AXIS, "Axis", &["X", "Y", "Z"], "Z"),
        picks(
            f::DIRECTION_VECTOR,
            "Vector",
            SelectorKind::Axis,
            0,
            Some(1),
        ),
        FieldBlueprint::Text {
            id: f::DIRECTION_KEPT,
            label: "Direction",
            required: false,
        },
        toggle(f::WELD_TOGETHER, "Weld Together", true),
        toggle(f::AS_NEW_BODIES, "Edges As New Bodies", false),
        quantity(
            f::SEAM_TOLERANCE,
            "Welding Tolerance",
            Dimension::Length,
            "1 mm",
        ),
        // Without a pick it is the symmetry plane of the part.
        picks(
            f::SYMMETRY_PLANE,
            "Symmetry Plane",
            SelectorKind::WorkPlane,
            0,
            Some(1),
        ),
        RESET,
    ],
)];
