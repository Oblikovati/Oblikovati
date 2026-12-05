// SPDX-License-Identifier: GPL-2.0-only
//! Accepted top-level JSON argument keys and field schemas for M49 first-class surfacing
//! `features.add` kinds (#4251, #4252, #4253, #4254, #4257, #4260, #4261).
use super::{FieldSpec, described_enum_field, described_field};

pub(super) const SURFACING_SKIN_KEYS: &[&str] = &[
    "sections",
    "sketchCurveRefs",
    "curveRefs",
    "crown",
    "crownMode",
    "topology",
    "rebuild",
    "minSpanLength",
    "name",
];
pub(super) const SURFACING_RAIL_KEYS: &[&str] = &[
    "profile",
    "rail1",
    "rail2",
    "sketchCurveRefs",
    "curveRefs",
    "name",
];
pub(super) const SURFACING_SQUARE_KEYS: &[&str] = &[
    "c0",
    "c1",
    "d0",
    "d1",
    "sketchCurveRefs",
    "curveRefs",
    "name",
];
pub(super) const SURFACING_REVOLVE_KEYS: &[&str] = &[
    "profile",
    "sketchCurveRefs",
    "curveRefs",
    "axisOrigin",
    "axisDir",
    "angleRad",
    "name",
];
pub(super) const SURFACING_PRIMITIVE_KEYS: &[&str] = &[
    "primitive",
    "origin",
    "center",
    "uAxis",
    "vAxis",
    "axis",
    "width",
    "depth",
    "height",
    "sizeX",
    "sizeY",
    "sizeZ",
    "radius",
    "bottomRadius",
    "topRadius",
    "majorRadius",
    "minorRadius",
    "degree",
    "spans",
    "sweep",
    "caps",
    "name",
];
pub(super) const SURFACING_SET_PLANAR_KEYS: &[&str] = &[
    "boundary",
    "sketchCurveRefs",
    "curveRefs",
    "planarityTol",
    "name",
];
pub(super) const SURFACING_OFFSET_KEYS: &[&str] =
    &["baseSurface", "bodyRefs", "faceRefs", "distance", "name"];
pub(super) const SURFACING_BLEND_KEYS: &[&str] = &[
    "spec",
    "surfaceA",
    "surfaceB",
    "bodyRefs",
    "faceRefs",
    "edgeA",
    "edgeB",
    "continuity",
    "continuityA",
    "continuityB",
    "scaleA",
    "scaleB",
    "crown",
    "flipEdgeB",
    "name",
];
pub(super) const SURFACING_FLANGE_KEYS: &[&str] = &[
    "spec",
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "edge",
    "direction",
    "pullDirection",
    "draftAngleDeg",
    "angleDeg",
    "draftAngle",
    "length",
    "height",
    "crown",
    "radius",
    "flip",
    "name",
];
pub(super) const SURFACING_FILLET_KEYS: &[&str] = &[
    "spec",
    "bodyRefs",
    "faceRefs",
    "mode",
    "radius",
    "formFactor",
    "continuity",
    "trimType",
    "flipNormalA",
    "flipNormalB",
    "uSamples",
    "name",
];
pub(super) const SURFACING_TRIM_KEYS: &[&str] = &[
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "sketchCurveRefs",
    "curveRefs",
    "tool",
    "keep",
    "name",
];
pub(super) const SURFACING_UNTRIM_KEYS: &[&str] = &["body", "faceIndex", "name"];
pub(super) const SURFACING_EXTEND_KEYS: &[&str] = &[
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "edge",
    "distance",
    "percent",
    "mode",
    "merge",
    "name",
];
pub(super) const SURFACING_ALIGN_KEYS: &[&str] = &[
    "masterSurface",
    "masterEdge",
    "slaveSurface",
    "slaveEdge",
    "bodyRefs",
    "faceRefs",
    "continuity",
    "name",
];
pub(super) const SURFACING_REBUILD_KEYS: &[&str] = &[
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "uDegree",
    "vDegree",
    "uSpans",
    "vSpans",
    "name",
];
pub(super) const SURFACING_FAIR_KEYS: &[&str] = &[
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "smoothingFactor",
    "iterations",
    "lockBoundary",
    "smoothU",
    "smoothV",
    "edgeInfluence",
    "name",
];
pub(super) const SURFACING_SUBD_KEYS: &[&str] = &[
    "vertices",
    "faces",
    "subdivLevels",
    "edgeCreases",
    "vertexCreases",
    "name",
];
pub(super) const SURFACING_CURVE3D_KEYS: &[&str] = &[
    "mode",
    "curve",
    "controlPoints",
    "cvs",
    "points",
    "editPoints",
    "degree",
    "weights",
    "knots",
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "planeOrigin",
    "planeNormal",
    "workPlaneRef",
    "samples",
    "name",
];
pub(super) const SURFACING_CV_SCULPT_KEYS: &[&str] = &[
    "baseSurface",
    "bodyRefs",
    "faceRefs",
    "offsets",
    "parameterExpressions",
    "name",
];
pub(super) const SURFACING_CONVERT_FREEFORM_KEYS: &[&str] = &[
    "freeformFeature",
    "sourceFeature",
    "feature",
    "bodyRefs",
    "vertices",
    "faces",
    "subdivLevels",
    "edgeCreases",
    "vertexCreases",
    "parameterExpressions",
    "name",
];

const EDGE_SIDES: &[&str] = &["uMin", "uMax", "vMin", "vMax"];
const CONTINUITY_ORDERS: &[&str] = &["g0Position", "g1Tangent", "g2Curvature", "g3Torsion"];

pub(super) const SURFACING_SET_PLANAR_FIELDS: &[FieldSpec] = &[
    described_field(
        "boundary",
        "",
        "Closed planar boundary: a NurbsCurve3D object, a curve feature-name string (e.g. \"Curve1\"), or a closed array of 3D points [[x, y, z], ...].",
    ),
    described_field(
        "curveRefs",
        "array",
        "Curve feature-name string(s) or structured curve references (e.g. [\"Curve1\"]).",
    ),
    described_field(
        "sketchCurveRefs",
        "array",
        "Sketch curve references used as the closed planar boundary.",
    ),
    described_field(
        "planarityTol",
        "number",
        "Maximum allowed out-of-plane deviation in cm (default 1e-4).",
    ),
    described_field("name", "string", "Optional feature name."),
];

pub(super) const SURFACING_BLEND_FIELDS: &[FieldSpec] = &[
    described_field(
        "bodyRefs",
        "array",
        "Two surface body feature names or structured surface references (e.g. [\"SurfA\", \"SurfB\"]).",
    ),
    described_field(
        "faceRefs",
        "array",
        "Surface face references (alternative to bodyRefs).",
    ),
    described_field(
        "surfaceA",
        "object",
        "Inline first NurbsSurfacePatch (alternative to bodyRefs[0]).",
    ),
    described_field(
        "surfaceB",
        "object",
        "Inline second NurbsSurfacePatch (alternative to bodyRefs[1]).",
    ),
    described_enum_field(
        "edgeA",
        "string",
        EDGE_SIDES,
        "Parametric boundary edge on surface A (default \"uMax\").",
    ),
    described_enum_field(
        "edgeB",
        "string",
        EDGE_SIDES,
        "Parametric boundary edge on surface B (default \"uMin\").",
    ),
    described_enum_field(
        "continuity",
        "string",
        CONTINUITY_ORDERS,
        "Default cross-boundary continuity order for both sides (default \"g2Curvature\").",
    ),
    described_enum_field(
        "continuityA",
        "string",
        CONTINUITY_ORDERS,
        "Cross-boundary continuity order along edge A.",
    ),
    described_enum_field(
        "continuityB",
        "string",
        CONTINUITY_ORDERS,
        "Cross-boundary continuity order along edge B.",
    ),
    described_field(
        "scaleA",
        "number",
        "Tangent/curvature magnitude scale at edge A (> 0, default 1.0).",
    ),
    described_field(
        "scaleB",
        "number",
        "Tangent/curvature magnitude scale at edge B (> 0, default 1.0).",
    ),
    described_field(
        "crown",
        "number",
        "Optional mid-span crown/bulge offset along average normal in cm (default 0.0).",
    ),
    described_field(
        "flipEdgeB",
        "boolean",
        "Reverse edge B parameterization so u=0..1 matches edge A (default false).",
    ),
    described_field(
        "spec",
        "object",
        "Full inline FreeformBlendSpec object (alternative to top-level fields).",
    ),
    described_field("name", "string", "Optional feature name."),
];

pub(super) const SURFACING_FLANGE_FIELDS: &[FieldSpec] = &[
    described_field(
        "bodyRefs",
        "array",
        "Target surface body feature name(s) or structured surface references (e.g. [\"Skin1\"]).",
    ),
    described_field(
        "faceRefs",
        "array",
        "Target surface face reference(s) (alternative to bodyRefs).",
    ),
    described_field(
        "baseSurface",
        "object",
        "Inline NurbsSurfacePatch (alternative to bodyRefs/faceRefs).",
    ),
    described_enum_field(
        "edge",
        "string",
        EDGE_SIDES,
        "Parametric boundary edge to grow the flange from (default \"uMax\").",
    ),
    described_field(
        "direction",
        "",
        "Reference pull direction: \"surfaceNormal\" (default), {\"pullDirection\": [dx, dy, dz]}, or [dx, dy, dz] vector.",
    ),
    described_field(
        "pullDirection",
        "array",
        "Explicit die-pull vector [dx, dy, dz] (shorthand for direction).",
    ),
    described_field(
        "length",
        "number",
        "Flange ruling length in cm (> 0, default 1.0).",
    ),
    described_field("height", "number", "Alias for length in cm."),
    described_field(
        "draftAngleDeg",
        "number",
        "Draft angle in degrees tilted away from reference direction (-85..=85, default 0.0).",
    ),
    described_field("angleDeg", "number", "Alias for draftAngleDeg (degrees)."),
    described_field("draftAngle", "number", "Alias for draftAngleDeg (degrees)."),
    described_field(
        "crown",
        "number",
        "Optional mid-length camber/crown offset in cm (default 0.0).",
    ),
    described_field(
        "radius",
        "number",
        "Optional bend transition radius in cm (>= 0).",
    ),
    described_field(
        "flip",
        "boolean",
        "Flip the reference pull/normal direction (default false).",
    ),
    described_field(
        "spec",
        "object",
        "Full inline FlangeSpec object (alternative to top-level fields).",
    ),
    described_field("name", "string", "Optional feature name."),
];

pub(super) const SURFACING_TRIM_FIELDS: &[FieldSpec] = &[
    described_field(
        "baseSurface",
        "object",
        "Inline NurbsSurfacePatch to trim (alternative to bodyRefs/faceRefs).",
    ),
    described_field(
        "bodyRefs",
        "array",
        "Target surface body feature name(s) or structured surface references.",
    ),
    described_field(
        "faceRefs",
        "array",
        "Target surface face reference(s) (alternative to bodyRefs).",
    ),
    described_field(
        "curveRefs",
        "array",
        "3D curve feature name(s) used as projection trim tool when tool is omitted.",
    ),
    described_field(
        "sketchCurveRefs",
        "array",
        "Sketch curve references used as trim tool when tool is omitted.",
    ),
    described_field(
        "tool",
        "object",
        "Trim tool: plane ({kind:\"plane\", params:{origin, normal}}), uvLoop ({kind:\"uvLoop\", params:{uvLoop:[[u,v],...]}}), or curve3d.",
    ),
    described_enum_field(
        "keep",
        "string",
        &["keepInside", "keepOutside"],
        "Region to retain: \"keepInside\" retains dot(p - origin, normal) <= 0 for plane trims or loop interior for UV loops; \"keepOutside\" retains dot(p - origin, normal) >= 0 for plane trims or exterior / notched complement for UV loops.",
    ),
    described_field("name", "string", "Optional feature name."),
];
