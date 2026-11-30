// SPDX-License-Identifier: GPL-2.0-only
//! Canonical accepted argument keys and field specs for `features.add` (#4213, #4215, #4218).
use super::{FieldSpec, enum_field, field};

pub(super) const EXTRUDE_KEYS: &[&str] = &[
    "sketchIndex",
    "profileIndex",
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
];

pub(super) const EXTRUDE_FIELDS: &[FieldSpec] = &[
    field("sketchIndex", "integer"),
    field("profileIndex", "integer"),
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
            "through-all",
            "to-next",
            "to-face",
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
];

pub(super) const FILLET_KEYS: &[&str] = &[
    "edgeRefs",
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
];

pub(super) const CHAMFER_KEYS: &[&str] = &[
    "edgeRefs",
    "distance",
    "chamferType",
    "distance2",
    "angle",
    "concaveStrategy",
    "edgesGeom",
    "referenceFace",
    "partialStart",
    "partialLength",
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
];

pub(super) const MIRROR_KEYS: &[&str] = &[
    "sourceFeatures",
    "origin",
    "normal",
    "mode",
    "removeOriginal",
    "operation",
];
