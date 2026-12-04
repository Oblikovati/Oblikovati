// SPDX-License-Identifier: GPL-2.0-only
//! Canonical accepted argument keys and field specs for `features.add` (#4213, #4215, #4218).
use super::{FieldSpec, enum_field, field};

pub(super) const EXTRUDE_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
    "profileIndices",
    "distance",
    "operation",
    "extent",
    "direction",
    "secondDistance",
    "taper",
    "toFace",
    "toFaceGeom",
    "fromFace",
    "fromFaceGeom",
    "profileSeeds",
    "flipSideToCut",
    "offset",
    "reverseOffset",
    "toVertex",
    "toVertexGeom",
    "toBody",
    "toBodyGeom",
    "extent2",
    "distance2",
    "offset2",
    "reverseOffset2",
    "toFace2",
    "toFaceGeom2",
    "toVertex2",
    "toVertexGeom2",
    "toBody2",
    "toBodyGeom2",
    "targetBody",
    "targetBodyGeom",
];

pub(super) const EXTRUDE_FIELDS: &[FieldSpec] = &[
    field("sketchIndex", "integer"),
    field("profileIndex", "integer"),
    field("profileIndices", "array"),
    field("distance", "string"),
    enum_field(
        "operation",
        "string",
        &["new", "newbody", "new-body", "join", "cut", "intersect"],
    ),
    enum_field(
        "extent",
        "string",
        &[
            "distance",
            "blind",
            "through-all",
            "through-all-both",
            "to-next",
            "up-to-next",
            "to-face",
            "to",
            "up-to-surface",
            "to-surface",
            "offset-from-surface",
            "up-to-vertex",
            "to-vertex",
            "up-to-body",
            "to-body",
            "mid-plane",
            "from-to",
            "distance-from-face",
        ],
    ),
    enum_field(
        "direction",
        "string",
        &["positive", "negative", "symmetric"],
    ),
    field("secondDistance", "string"),
    field("taper", "string"),
    field("toFace", "string"),
    field("toFaceGeom", "object"),
    field("fromFace", "string"),
    field("fromFaceGeom", "object"),
    field("profileSeeds", "array"),
    field("flipSideToCut", "boolean"),
    field("offset", "string"),
    field("reverseOffset", "boolean"),
    field("toVertex", "string"),
    field("toVertexGeom", "object"),
    field("toBody", "string"),
    field("toBodyGeom", "object"),
    enum_field(
        "extent2",
        "string",
        &[
            "distance",
            "blind",
            "through-all",
            "to-next",
            "up-to-next",
            "to-face",
            "to",
            "up-to-surface",
            "to-surface",
            "offset-from-surface",
            "up-to-vertex",
            "to-vertex",
            "up-to-body",
            "to-body",
        ],
    ),
    field("distance2", "string"),
    field("offset2", "string"),
    field("reverseOffset2", "boolean"),
    field("toFace2", "string"),
    field("toFaceGeom2", "object"),
    field("toVertex2", "string"),
    field("toVertexGeom2", "object"),
    field("toBody2", "string"),
    field("toBodyGeom2", "object"),
    field("targetBody", "string"),
    field("targetBodyGeom", "object"),
];

pub(super) const DRAFT_KEYS: &[&str] = &[
    "mode",
    "faceRefs",
    "facesGeom",
    "pullDirection",
    "pullDirectionGeom",
    "pullFaceGeom",
    "partingTool",
    "partingFaceGeom",
    "neutralPlane",
    "angle",
    "angleMode",
    "flipDirection",
    "directionFlipped",
    "automaticBlending",
    "tangentPropagation",
];

pub(super) const DRAFT_FIELDS: &[FieldSpec] = &[
    enum_field(
        "mode",
        "string",
        &["fixed-edge", "fixed-plane", "parting-line", "parting-tool"],
    ),
    field("faceRefs", "array"),
    field("facesGeom", "array"),
    field("pullDirection", "string"),
    field("pullDirectionGeom", "object"),
    field("pullFaceGeom", "object"),
    field("partingTool", "string"),
    field("partingFaceGeom", "object"),
    field("neutralPlane", "string"),
    field("angle", "string"),
    enum_field("angleMode", "string", &["absolute", "relative"]),
    field("flipDirection", "boolean"),
    field("directionFlipped", "boolean"),
    field("automaticBlending", "boolean"),
    field("tangentPropagation", "boolean"),
];

pub(super) const FILLET_KEYS: &[&str] = &[
    "edgeRefs",
    "faceRefs",
    "facesGeom",
    "radius",
    "edgeSets",
    "faceRefsA",
    "faceRefsB",
    "cornerType",
    "crossSection",
    "rho",
    "concaveStrategy",
    "edgesGeom",
    "width",
    "tangentPropagation",
];

pub(super) const CHAMFER_KEYS: &[&str] = &[
    "edgeRefs",
    "faceRefs",
    "facesGeom",
    "distance",
    "chamferType",
    "distance2",
    "angle",
    "concaveStrategy",
    "edgesGeom",
    "referenceFace",
    "referenceFaceGeom",
    "partialStart",
    "partialLength",
    "tangentPropagation",
];

pub(super) const CHAMFER_FIELDS: &[FieldSpec] = &[
    field("edgeRefs", "array"),
    field("distance", "string"),
    enum_field(
        "chamferType",
        "string",
        &[
            "equal",
            "equal-distance",
            "equalDistance",
            "distance",
            "two-distance",
            "two-distances",
            "distance-distance",
            "twoDistance",
            "twoDistances",
            "distanceDistance",
            "distance-angle",
            "distance-and-angle",
            "distanceAngle",
            "distanceAndAngle",
        ],
    ),
    field("distance2", "string"),
    field("angle", "string"),
    enum_field("concaveStrategy", "string", &["outward"]),
    field("edgesGeom", "array"),
    field("referenceFace", "string"),
    field("referenceFaceGeom", "object"),
    field("partialStart", "string"),
    field("partialLength", "string"),
    field("tangentPropagation", "boolean"),
];

pub(super) const MOVE_BODY_KEYS: &[&str] = &["bodyIndex", "translation", "operations"];

pub(super) const HOLE_KEYS: &[&str] = &[
    "faceRef",
    "type",
    "diameter",
    "depth",
    "counterDiameter",
    "counterDepth",
    "sinkDiameter",
    "includedAngle",
    "designation",
    "center",
    "centerExpr",
    "placementFaceGeom",
    "drillPoint",
    "tipAngle",
    "tap",
    "threadClass",
    "leftHanded",
    "clearance",
    "placement",
    "placementSketchIndex",
    "placementFlipped",
    "concentricRef",
    "edge1Ref",
    "edge2Ref",
    "offset1",
    "offset2",
    "pointRef",
    "axisRef",
    "termination",
    "toFace",
    "toFaceGeom",
    "fromFace",
    "fromFaceGeom",
];

pub(super) const SHELL_KEYS: &[&str] = &[
    "faceRefs",
    "thickness",
    "facesGeom",
    "direction",
    "faceThicknesses",
];

pub(super) const COIL_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
    "axisRef",
    "pitch",
    "revolutions",
    "height",
    "taper",
    "operation",
    "startTransitionAngle",
    "startFlatAngle",
    "endTransitionAngle",
    "endFlatAngle",
    "handedness",
    "type",
];

pub(super) const EMBOSS_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndices",
    "profileIndex",
    "textEntity",
    "depth",
    "engrave",
    "type",
    "wrapToFace",
    "taper",
];

pub(super) const RIB_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
    "thickness",
    "depth",
    "toNext",
    "operation",
    "thickenSide",
    "draft",
    "thicknessPlane",
    "extendProfile",
];

pub(super) const DECAL_KEYS: &[&str] = &[
    "sketchIndex",
    "imageId",
    "faceRef",
    "chainFaces",
    "wrapToFace",
];

pub(super) const DERIVE_KEYS: &[&str] = &[
    "sourcePath",
    "sourceName",
    "style",
    "includeBodies",
    "includeSketches",
    "includeWorkGeometry",
    "includeParameters",
    "scale",
    "mirror",
    "mirrorPlane",
    "linkFaceColor",
    "linkSketchFormat",
    "showAllObjects",
    "linked",
    "modelState",
    "designView",
];

pub(super) const IMPORT_KEYS: &[&str] = &[
    "sourcePath",
    "sourceName",
    "fileKind",
    "importMode",
    "bodyNames",
    "stlUnits",
    "unitScale",
];

pub(super) const UNWRAP_KEYS: &[&str] = &["faceRef"];

pub(super) const REVOLVE_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
    "axisRef",
    "aboutCenterline",
    "angle",
    "angle2",
    "direction",
    "operation",
    "extent",
    "toFace",
    "toFaceGeom",
    "fromFace",
    "fromFaceGeom",
    "profileSeed",
];

pub(super) const SWEEP_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
    "pathSketchIndex",
    "pathIndex",
    "twist",
    "operation",
    "definitionType",
    "orientation",
    "alignVector",
    "taper",
    "twistStations",
    "railSketchIndex",
    "railIndex",
    "scaling",
    "guideFaceKey",
    "toolBodyIndex",
    "pathPoints",
];

pub(super) const PATTERN_RECT_KEYS: &[&str] = &[
    "sourceFeatures",
    "countX",
    "countY",
    "countXExpr",
    "countYExpr",
    "stepX",
    "stepY",
    "midPlaneX",
    "midPlaneY",
    "patternPlacement",
    "spacingType",
    "computeType",
    "orientation",
    "positioningMethod",
    "suppressedElements",
    "boundary",
];

pub(super) const PATTERN_CIRC_KEYS: &[&str] = &[
    "sourceFeatures",
    "count",
    "countExpr",
    "angle",
    "axisPoint",
    "axisDir",
    "midPlane",
    "patternPlacement",
    "spacingType",
    "computeType",
    "orientation",
    "positioningMethod",
    "suppressedElements",
    "boundary",
];

pub(super) const MIRROR_KEYS: &[&str] = &[
    "sourceFeatures",
    "origin",
    "normal",
    "mode",
    "removeOriginal",
    "operation",
];

pub(super) const NON_PARAMETRIC_BASE_KEYS: &[&str] =
    &["bodyHandle", "definition", "outputType", "name"];

pub(super) const NON_PARAMETRIC_BASE_FIELDS: &[FieldSpec] = &[
    field("bodyHandle", "integer"),
    field("definition", "object"),
    enum_field("outputType", "string", &["surface", "solid", "composite"]),
    field("name", "string"),
];

pub(super) const STITCH_KEYS: &[&str] = &[
    "surfaceRefs",
    "tolerance",
    "maximumToleranceMm",
    "maintainAsSurface",
    "showEdgeConditions",
    "showNearTangent",
];

pub(super) const STITCH_FIELDS: &[FieldSpec] = &[
    field("surfaceRefs", "array"),
    field("tolerance", "string"),
    field("maximumToleranceMm", "number"),
    field("maintainAsSurface", "boolean"),
    field("showEdgeConditions", "boolean"),
    field("showNearTangent", "boolean"),
];

pub(super) const SURFACING_SKIN_KEYS: &[&str] = &["sections", "name"];
pub(super) const SURFACING_RAIL_KEYS: &[&str] = &["profile", "rail1", "rail2", "name"];
pub(super) const SURFACING_SQUARE_KEYS: &[&str] = &["c0", "c1", "d0", "d1", "name"];
pub(super) const SURFACING_REVOLVE_KEYS: &[&str] =
    &["profile", "axisOrigin", "axisDir", "angleRad", "name"];
pub(super) const SURFACING_PRIMITIVE_KEYS: &[&str] = &[
    "primitive",
    "origin",
    "center",
    "uAxis",
    "vAxis",
    "axis",
    "width",
    "height",
    "radius",
    "bottomRadius",
    "topRadius",
    "majorRadius",
    "minorRadius",
    "name",
];
pub(super) const SURFACING_SET_PLANAR_KEYS: &[&str] = &["boundary", "planarityTol", "name"];
pub(super) const SURFACING_OFFSET_KEYS: &[&str] = &["baseSurface", "distance", "name"];
pub(super) const SURFACING_BLEND_KEYS: &[&str] = &["spec", "name"];
pub(super) const SURFACING_FLANGE_KEYS: &[&str] = &["spec", "name"];
