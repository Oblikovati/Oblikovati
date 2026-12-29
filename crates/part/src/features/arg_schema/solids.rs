// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the solid features, as the contract and this host read them (#4215, #4308).
use super::{super::pattern_args::HOST_OPTIONS, ArgTable, NO_ARGS};

pub(crate) const EXTRUDE: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex", "bodyFeature"],
    text: &[
        "distance",
        "secondDistance",
        "taper",
        "secondTaper",
        "toFace",
        "fromFace",
        "distance2",
        "offset",
        "offset2",
        "toBody",
        "toBody2",
        "toFace2",
        "bodyKey",
        "thinThickness",
        "wallThickness",
        "thinThickness2",
    ],
    boolean: &["flipSideToCut", "reverseOffset", "reverseOffset2"],
    list: &["profileSeeds", "profileIndices", "targetBodies"],
    object: &[
        "toFaceGeom",
        "fromFaceGeom",
        "toFaceGeom2",
        "toVertexGeom",
        "toVertexGeom2",
        "toBodyGeom",
        "toBodyGeom2",
        "targetBodyGeom",
    ],
    choice: &[
        ("operation", &["new", "join", "cut", "intersect"]),
        (
            "extent",
            &[
                "distance",
                "blind",
                "through-all",
                "through-all-both",
                "mid-plane",
                "from-to",
                "distance-from-face",
                "to-next",
                "to-face",
                "to-surface",
                "offset-from-surface",
                "to-vertex",
                "to-body",
            ],
        ),
        ("direction", &["positive", "negative", "symmetric"]),
        (
            "extent2",
            &[
                "distance",
                "blind",
                "through-all",
                "to-next",
                "to-face",
                "to-surface",
                "offset-from-surface",
                "to-vertex",
                "to-body",
            ],
        ),
        (
            "thinDirection",
            &["oneSide", "reverse", "midPlane", "twoSides"],
        ),
    ],
    ..NO_ARGS
};

pub(crate) const REVOLVE: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex"],
    text: &[
        "axisRef",
        "angle",
        "angle2",
        "direction",
        "extent",
        "toFace",
        "fromFace",
        "thinThickness",
        "wallThickness",
        "thinThickness2",
    ],
    boolean: &["aboutCenterline", "surface"],
    list: &["profileSeed"],
    object: &["toFaceGeom", "fromFaceGeom"],
    choice: &[
        ("operation", &["new", "join", "cut", "intersect"]),
        (
            "thinDirection",
            &["oneSide", "reverse", "midPlane", "twoSides"],
        ),
    ],
    ..NO_ARGS
};

pub(crate) const SWEEP: ArgTable = ArgTable {
    integer: &[
        "sketchIndex",
        "profileIndex",
        "pathSketchIndex",
        "pathIndex",
        "railSketchIndex",
        "railIndex",
        "toolBodyIndex",
    ],
    text: &[
        "twist",
        "definitionType",
        "orientation",
        "taper",
        "scaling",
        "guideFaceKey",
        "boundaryContinuity",
        "thinThickness",
        "wallThickness",
        "thinThickness2",
    ],
    boolean: &["parallel", "surface"],
    list: &["alignVector", "twistStations", "pathPoints"],
    object: &["rail2"],
    choice: &[
        ("operation", &["new", "join", "cut", "intersect"]),
        (
            "thinDirection",
            &["oneSide", "reverse", "midPlane", "twoSides"],
        ),
    ],
    ..NO_ARGS
};

pub(crate) const COIL: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex"],
    text: &[
        "axisRef",
        "pitch",
        "revolutions",
        "height",
        "taper",
        "startTransitionAngle",
        "startFlatAngle",
        "endTransitionAngle",
        "endFlatAngle",
    ],
    boolean: &["flipDirection", "axisReversed"],
    choice: &[
        ("operation", &["new", "join", "cut", "intersect"]),
        ("handedness", &["right", "left"]),
        ("type", &["helical", "spiral"]),
        ("direction", &["positive", "negative"]),
    ],
    ..NO_ARGS
};

pub(crate) const EMBOSS: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex", "textEntity"],
    text: &["depth", "wrapToFace", "taper"],
    boolean: &["engrave", "flipDirection"],
    list: &["profileIndices"],
    choice: &[("type", &["fromFace", "engraveFromFace", "fromPlane"])],
    ..NO_ARGS
};

pub(crate) const RIB: ArgTable = ArgTable {
    integer: &["sketchIndex", "profileIndex"],
    text: &["thickness", "depth", "draft"],
    boolean: &["toNext", "extendProfile", "flipDirection"],
    choice: &[
        ("operation", &["join"]),
        ("thickenSide", &["symmetric", "side1", "side2"]),
        ("thicknessPlane", &["sketch", "root"]),
        (
            "direction",
            &["normalToSketchPlane", "parallelToSketchPlane"],
        ),
    ],
    ..NO_ARGS
};

pub(crate) const UNWRAP: ArgTable = ArgTable {
    text: &["faceRef"],
    list: &["faceRefs"],
    boolean: &["autoFaceChain", "mergeResultBody"],
    choice: &[("alignment", &["xy", "xz", "yz", "flip"])],
    ..NO_ARGS
};

pub(crate) const LOFT: ArgTable = ArgTable {
    integer: &["degreeU", "degreeV", "rebuildSpans"],
    text: &[
        "crownMode",
        "crownValue",
        "crownShape",
        "crownPosition",
        "flowStart",
        "flowEnd",
        "topology",
        "minSpanLength",
    ],
    boolean: &["closed", "crownFlip", "explicitControl", "rebuild"],
    list: &["sections", "rails", "areaGraph", "mapCurves"],
    object: &["first", "last", "centerline"],
    choice: &[("operation", &["new", "surface"])],
    ..NO_ARGS
};

pub(crate) const PATTERN_RECTANGULAR: ArgTable = ArgTable {
    integer: &["countX", "countY"],
    text: &[
        "countXExpr",
        "countYExpr",
        "spacingType",
        "computeType",
        "orientation",
        "positioningMethod",
    ],
    boolean: &["midPlaneX", "midPlaneY"],
    list: &["sourceFeatures", "stepX", "stepY", "suppressedElements"],
    object: &["boundary", HOST_OPTIONS],
    ..NO_ARGS
};

pub(crate) const PATTERN_CIRCULAR: ArgTable = ArgTable {
    integer: &["count"],
    text: &[
        "countExpr",
        "angle",
        "spacingType",
        "computeType",
        "orientation",
        "positioningMethod",
    ],
    boolean: &["midPlane"],
    list: &[
        "sourceFeatures",
        "axisPoint",
        "axisDir",
        "suppressedElements",
    ],
    object: &["boundary", HOST_OPTIONS],
    ..NO_ARGS
};

pub(crate) const MIRROR: ArgTable = ArgTable {
    integer: &["bodyFeature"],
    text: &["workPlaneRef", "bodyKey"],
    boolean: &["removeOriginal", "includeSurfaces"],
    list: &[
        "sourceFeatures",
        "sourceFeatureIds",
        "includedSurfaceKeys",
        "origin",
        "normal",
        "bodyKeys",
    ],
    choice: &[
        ("mode", &["features", "body"]),
        ("operation", &["newBody", "join"]),
    ],
    object: &[HOST_OPTIONS],
    ..NO_ARGS
};

pub(crate) const FILLET: ArgTable = ArgTable {
    number: &["rho"],
    text: &["radius", "width"],
    boolean: &[
        "tangentPropagation",
        "smoothRadiusTransition",
        "rollAlongSharpEdges",
        "rollingBallWherePossible",
        "preserveAllFeatures",
    ],
    list: &[
        "edgeRefs",
        "edgeSets",
        "faceRefsA",
        "faceRefsB",
        "edgesGeom",
        "faceRefs",
        "facesGeom",
    ],
    object: &["cornerSetback"],
    choice: &[
        ("cornerType", &["miter"]),
        ("crossSection", &["arc", "conic", "g2"]),
        ("concaveStrategy", &["outward"]),
    ],
    ..NO_ARGS
};

pub(crate) const CHAMFER: ArgTable = ArgTable {
    text: &[
        "distance",
        "distance2",
        "angle",
        "referenceFace",
        "partialStart",
        "partialLength",
    ],
    boolean: &["tangentPropagation", "edgeChainSecond", "setbackSecond"],
    list: &["edgeRefs", "edgesGeom", "faceRefs", "facesGeom"],
    object: &["referenceFaceGeom"],
    choice: &[
        (
            "chamferType",
            &["distance", "distanceAndAngle", "twoDistances"],
        ),
        ("partialDriven", &["toStart", "chamfer", "toEnd"]),
        ("concaveStrategy", &["outward"]),
    ],
    ..NO_ARGS
};

pub(crate) const DRAFT: ArgTable = ArgTable {
    text: &["angle", "neutralPlane", "partingPlane"],
    list: &["faceRefs", "pullDirection", "facesGeom"],
    choice: &[("angleMode", &["absolute", "relative"])],
    ..NO_ARGS
};

pub(crate) const HOLE: ArgTable = ArgTable {
    integer: &["placementSketchIndex"],
    text: &[
        "faceRef",
        "diameter",
        "depth",
        "counterDiameter",
        "counterDepth",
        "sinkDiameter",
        "includedAngle",
        "designation",
        "tipAngle",
        "tap",
        "threadClass",
        "placement",
        "concentricRef",
        "edge1Ref",
        "edge2Ref",
        "offset1",
        "offset2",
        "pointRef",
        "axisRef",
        "toFace",
        "fromFace",
    ],
    boolean: &["leftHanded", "fullDepth", "extendStart", "placementFlipped"],
    list: &["center", "centerExpr"],
    object: &[
        "placementFaceGeom",
        "clearance",
        "toFaceGeom",
        "fromFaceGeom",
    ],
    choice: &[
        (
            "type",
            &[
                "drilled",
                "counterbore",
                "countersink",
                "spotface",
                "tapped",
            ],
        ),
        ("drillPoint", &["flat", "angled"]),
        ("termination", &["distance", "through-all", "to-face"]),
    ],
    ..NO_ARGS
};

pub(crate) const SHELL: ArgTable = ArgTable {
    text: &["thickness"],
    list: &["faceRefs", "facesGeom", "faceThicknesses"],
    choice: &[
        ("direction", &["inside", "outside", "both"]),
        (crate::features::shell::SHELL_TYPE, &["sharp", "rounded"]),
    ],
    ..NO_ARGS
};

pub(crate) const THICKEN: ArgTable = ArgTable {
    text: &["thickness", "approximation"],
    number: &["approximationPercent"],
    boolean: &[
        "createVerticalSurfaces",
        "automaticFaceChain",
        "automaticBlending",
        "allowApproximation",
    ],
    list: &["faceRefs"],
    choice: &[
        ("direction", &["positive", "negative", "symmetric"]),
        (
            "operation",
            &["join", "cut", "intersect", "newSolid", "surface"],
        ),
        (
            "approximationType",
            &["mean", "neverTooThin", "neverTooThick"],
        ),
        ("approximationTolerance", &["optimized", "specified"]),
    ],
    ..NO_ARGS
};

pub(crate) const COMBINE: ArgTable = ArgTable {
    integer: &["targetIndex", "toolIndex"],
    text: &["baseBody", "targetBody"],
    boolean: &["keepToolBodies"],
    list: &["toolIndices", "toolBodies"],
    choice: &[("operation", &["join", "cut", "intersect"])],
    ..NO_ARGS
};

pub(crate) const SPLIT: ArgTable = ArgTable {
    integer: &["workPlaneIndex", "toolIndex", "sketchIndex", "profileIndex"],
    text: &["workPlaneRef"],
    list: &["faceRefs"],
    choice: &[("tool", &["workPlane", "path"])],
    ..NO_ARGS
};

pub(crate) const SPLIT_SOLID: ArgTable = ArgTable {
    integer: &[
        "workPlaneIndex",
        "toolIndex",
        "sketchIndex",
        "profileIndex",
        "bodyIndex",
    ],
    text: &["bodyKey", "workPlaneRef"],
    choice: &[
        ("keep", &["both", "positive", "negative"]),
        ("type", &["splitSolid", "trimSolid", "splitFace"]),
        ("tool", &["workPlane", "path"]),
    ],
    ..NO_ARGS
};

pub(crate) const DIRECT_EDIT: ArgTable = ArgTable {
    integer: &["bodyIndex"],
    number: &["scale", "scaleX", "scaleY", "scaleZ"],
    text: &["distance", "angle", "bodyKey"],
    list: &["faceRefs", "translation", "direction", "axisPoint", "axisDir", "base"],
    choice: &[
        ("operation", &["move", "size", "rotate", "delete", "scale"]),
        ("scaleMode", &["uniform", "non-uniform"]),
        ("coordinate", &["local", "world"]),
    ],
    ..NO_ARGS
};

pub(crate) const DELETE_FACE: ArgTable = ArgTable {
    boolean: &["heal"],
    list: &["faceRefs"],
    ..NO_ARGS
};

pub(crate) const REPLACE_FACE: ArgTable = ArgTable {
    text: &["targetRef"],
    list: &["faceRefs", "newFaceRefs"],
    ..NO_ARGS
};

pub(crate) const SCULPT: ArgTable = ArgTable {
    integer: &["affectedBodyIndex"],
    text: &["tolerance"],
    list: &["surfaces"],
    choice: &[("operation", &["fill", "remove", "newSolid"])],
    ..NO_ARGS
};

pub(crate) const MOVE_BODY: ArgTable = ArgTable {
    integer: &["bodyIndex"],
    list: &["translation", "operations"],
    ..NO_ARGS
};

pub(crate) const NON_PARAMETRIC_BASE_FEATURE: ArgTable = ArgTable {
    integer: &["bodyHandle"],
    text: &["outputType", "clientId", "clientFeatureId"],
    list: &["drivingParameters"],
    object: &["definition"],
    ..NO_ARGS
};
