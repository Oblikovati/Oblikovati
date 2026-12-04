// SPDX-License-Identifier: GPL-2.0-only
//! Accepted top-level JSON argument keys for M49 first-class surfacing `features.add` kinds
//! (#4251, #4252, #4253, #4254, #4257, #4261).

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
pub(super) const SURFACING_BLEND_KEYS: &[&str] = &["spec", "name"];
pub(super) const SURFACING_FLANGE_KEYS: &[&str] = &["spec", "name"];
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
