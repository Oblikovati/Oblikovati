// SPDX-License-Identifier: GPL-2.0-only
//! Accepted top-level JSON argument keys for M49 first-class surfacing `features.add` kinds
//! (#4251, #4252, #4253, #4254, #4257, #4261).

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
pub(super) const SURFACING_FILLET_KEYS: &[&str] = &["spec", "name"];
pub(super) const SURFACING_TRIM_KEYS: &[&str] = &["baseSurface", "tool", "keep", "name"];
pub(super) const SURFACING_UNTRIM_KEYS: &[&str] = &["body", "faceIndex", "name"];
pub(super) const SURFACING_EXTEND_KEYS: &[&str] =
    &["baseSurface", "edge", "distance", "percent", "mode", "name"];
pub(super) const SURFACING_ALIGN_KEYS: &[&str] = &[
    "masterSurface",
    "masterEdge",
    "slaveSurface",
    "slaveEdge",
    "continuity",
    "name",
];
pub(super) const SURFACING_REBUILD_KEYS: &[&str] = &[
    "baseSurface",
    "uDegree",
    "vDegree",
    "uSpans",
    "vSpans",
    "name",
];
pub(super) const SURFACING_FAIR_KEYS: &[&str] = &[
    "baseSurface",
    "smoothingFactor",
    "iterations",
    "lockBoundary",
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
