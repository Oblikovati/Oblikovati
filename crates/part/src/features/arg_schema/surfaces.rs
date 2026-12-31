// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the surface and freeform features, as the contract and this host read them (#4215, #4308).
use super::{ArgTable, NO_ARGS};

pub(crate) const STITCH: ArgTable = ArgTable {
    text: &["tolerance"],
    boolean: &["maintainAsSurface"],
    list: &["targetBodyKeys", "surfaces"],
    ..NO_ARGS
};

pub(crate) const BOUNDARY_PATCH: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex"],
    number: &["tangentWeight"],
    text: &["condition", "crown"],
    list: &["edgeLoopRefs", "guideRailRefs", "boundaryContinuities"],
    ..NO_ARGS
};

pub(crate) const RULED_SURFACE: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex"],
    text: &[
        "type",
        "distance",
        "draftAngle",
        "flangeMode",
        "filletRadius",
    ],
    boolean: &["flip", "automaticEdgeChain"],
    list: &["edgeRefs", "direction", "pullDirection"],
    object: &["curve"],
    ..NO_ARGS
};

pub(crate) const NETWORK_SURFACE: ArgTable = ArgTable {
    list: &["uCurves", "vCurves", "uCurveRefs", "vCurveRefs"],
    ..NO_ARGS
};

pub(crate) const FILL_SURFACE: ArgTable = ArgTable {
    integer: &["sides"],
    text: &["continuity"],
    list: &["surfaceKeys"],
    ..NO_ARGS
};

pub(crate) const FIT_SURFACE: ArgTable = ArgTable {
    integer: &["degree", "nu", "nv"],
    text: &["cloud"],
    ..NO_ARGS
};

pub(crate) const BRIDGE_SURFACE: ArgTable = ArgTable {
    text: &["continuityA", "continuityB"],
    list: &["surfaceKeys"],
    ..NO_ARGS
};

pub(crate) const SURFACE_OFFSET: ArgTable = ArgTable {
    text: &["distance"],
    list: &["surfaceKeys"],
    ..NO_ARGS
};

pub(crate) const SURFACE_FILLET: ArgTable = ArgTable {
    text: &[
        "radius",
        "chordalWidth",
        "sectionMode",
        "continuity",
        "formFactor",
        "trimType",
        "constructionType",
        "contactWidth",
        "chordMode",
        "curvatureSide",
        "crownMode",
        "crownValue",
        "minimumRadius",
        "spanRule",
    ],
    integer: &["maxSpans"],
    number: &["rangeStart", "rangeEnd"],
    boolean: &["flipNormalA", "flipNormalB"],
    list: &["setA", "setB", "radiusStations"],
    object: &["flowControl"],
    limited: &[
        ("constructionType", &["radius"]),
        ("contactWidth", &[]),
        ("chordMode", &["chordalDistance"]),
        ("curvatureSide", &["both"]),
        ("crownMode", &["proportional"]),
        ("crownValue", &["0"]),
        ("radiusStations", &[]),
        ("flowControl", &["free"]),
        ("rangeStart", &["0"]),
        ("rangeEnd", &["1"]),
        ("minimumRadius", &[]),
        ("spanRule", &[]),
        ("maxSpans", &["0"]),
    ],
    ..NO_ARGS
};

pub(crate) const TRIM: ArgTable = ArgTable {
    integer: &["toolBodyIndex", "toolSketchIndex", "toolLineIndex"],
    text: &["targetBodyKey", "targetFaceKey", "toolRef"],
    boolean: &["keepPositive", "extend"],
    list: &["origin", "normal", "projectionDirection"],
    choice: &[("trimMode", &["keepInside", "keepOutside", "divide"])],
    ..NO_ARGS
};

pub(crate) const EXTEND: ArgTable = ArgTable {
    text: &[
        "edgeRef",
        "distance",
        "percent",
        "extentType",
        "targetRef",
        "extensionType",
        "extendMode",
    ],
    boolean: &["merge"],
    list: &["edgeRefs"],
    ..NO_ARGS
};

pub(crate) const ALIGN_SURFACE: ArgTable = ArgTable {
    integer: &[
        "masterFeatureId",
        "slaveFeatureId",
        "blendRows",
        "explicitDegree",
        "explicitSpans",
    ],
    number: &["partialStart", "partialEnd"],
    boolean: &["lockPositionRow", "lockTangentRow"],
    list: &["alignmentVector"],
    text: &[
        "modify",
        "intersection",
        "alignmentType",
        "positionInfluence",
        "partialMode",
        "interiorAllowed",
        "startSkew",
        "endSkew",
        "tangentScaleStart",
        "tangentScaleEnd",
        "masterFaceKey",
        "masterEdgeKey",
        "slaveFaceKey",
        "slaveEdgeKey",
        "continuity",
        "tangentScale",
        "curvatureScale",
    ],
    choice: &[("modifyMode", &["edge", "project"])],
    limited: &[
        ("modify", &["slave"]),
        ("intersection", &["fixed"]),
        ("alignmentType", &["default"]),
        ("alignmentVector", &[]),
        ("lockPositionRow", &["false"]),
        ("lockTangentRow", &["false"]),
        ("positionInfluence", &["0"]),
        ("blendRows", &["0"]),
        ("partialMode", &["off"]),
        ("partialStart", &["0"]),
        ("partialEnd", &["1"]),
        ("interiorAllowed", &["both"]),
        ("startSkew", &["0"]),
        ("endSkew", &["0"]),
        ("tangentScaleStart", &[]),
        ("tangentScaleEnd", &[]),
        ("explicitDegree", &["0"]),
        ("explicitSpans", &["0"]),
    ],
    ..NO_ARGS
};

pub(crate) const REBUILD_SURFACE: ArgTable = ArgTable {
    integer: &["targetFeatureId", "degreeU", "degreeV", "spansU", "spansV"],
    text: &["targetFaceKey", "maxDeviation"],
    boolean: &["nonRational"],
    ..NO_ARGS
};

pub(crate) const FAIR_SURFACE: ArgTable = ArgTable {
    integer: &["targetFeatureId", "iterations"],
    number: &["strength"],
    text: &[
        "targetFaceKey",
        "continuity",
        "smoothingFactor",
        "edgeInfluence",
    ],
    boolean: &["lockBoundary", "smoothU", "smoothV"],
    ..NO_ARGS
};

pub(crate) const CV_CURVE: ArgTable = ArgTable {
    integer: &["degree"],
    boolean: &["progressiveDegree"],
    list: &["points", "weights", "knots"],
    object: &["startSnap", "endSnap"],
    choice: &[("parametrization", &["chord", "uniform", "centripetal"])],
    ..NO_ARGS
};

pub(crate) const EDIT_POINT_CURVE: ArgTable = ArgTable {
    integer: &["degree"],
    boolean: &["progressiveDegree"],
    list: &["points", "weights", "knots"],
    object: &["startSnap", "endSnap"],
    choice: &[("parametrization", &["chord", "uniform", "centripetal"])],
    ..NO_ARGS
};

pub(crate) const BLEND_CURVE: ArgTable = ArgTable {
    number: &["tA", "tB"],
    text: &[
        "continuityA",
        "continuityB",
        "atA",
        "atB",
        "scaleA",
        "scaleB",
    ],
    boolean: &["flipA", "flipB"],
    object: &["curveA", "curveB"],
    ..NO_ARGS
};

pub(crate) const CV_SCULPT: ArgTable = ArgTable {
    integer: &["targetFeatureId"],
    text: &["targetFaceKey", "symmetryWorkPlaneRef"],
    list: &["deltas"],
    object: &["falloff"],
    choice: &[("frame", &["uvn", "world"])],
    ..NO_ARGS
};

pub(crate) const DEFORM: ArgTable = ArgTable {
    integer: &["targetFeatureId"],
    text: &["targetBodyKey", "magnitude", "rangeMin", "rangeMax"],
    list: &["axis", "axisOrigin", "latticeCounts"],
    choice: &[("mode", &["bend", "lattice", "twist", "taper", "stretch"])],
    ..NO_ARGS
};

pub(crate) const FREEFORM_BOX: ArgTable = ArgTable {
    integer: &["level"],
    text: &["sizeX", "sizeY", "sizeZ", "plane"],
    boolean: &["symLength", "symWidth", "symHeight"],
    ..NO_ARGS
};

pub(crate) const FREEFORM_PLANE: ArgTable = ArgTable {
    integer: &["level"],
    text: &["sizeX", "sizeY", "plane"],
    boolean: &["symLength", "symWidth"],
    ..NO_ARGS
};

pub(crate) const FREEFORM_QUAD_BALL: ArgTable = ArgTable {
    integer: &["level"],
    text: &["radius", "plane"],
    boolean: &["symX", "symY", "symZ"],
    ..NO_ARGS
};

pub(crate) const CONVERT_TO_BASE_FEATURE: ArgTable = ArgTable {
    integer: &["bodyIndex"],
    text: &["bodyKey"],
    ..NO_ARGS
};

pub(crate) const MESH: ArgTable = ArgTable {
    text: &["path"],
    boolean: &["solid"],
    ..NO_ARGS
};
