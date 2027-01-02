// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the surface and freeform features, as the contract and this host read them (#4215, #4308).
use super::{ArgTable, contract::fields_of};
use oblikovati_api::wire::featureargs;

pub(crate) const STITCH: ArgTable = ArgTable {
    // Requests of the previous host use this name for the bodies.
    list: &["surfaces"],
    limited: &[
        ("useDocumentTolerance", &["false"]),
        ("detachPeriodic", &["false"]),
        ("detachSingleCurveEdges", &["false"]),
        ("keepOriginals", &["false"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::Stitch>)
};

pub(crate) const BOUNDARY_PATCH: ArgTable = ArgTable {
    limited: &[("requirePlanar", &["false"])],
    ..ArgTable::of(fields_of::<featureargs::BoundaryPatch>)
};

pub(crate) const RULED_SURFACE: ArgTable = ArgTable {
    limited: &[("draft", &["false", "default", "off"])],
    ..ArgTable::of(fields_of::<featureargs::RuledSurface>)
};

pub(crate) const NETWORK_SURFACE: ArgTable = ArgTable::of(fields_of::<featureargs::NetworkSurface>);

pub(crate) const FILL_SURFACE: ArgTable = ArgTable::of(fields_of::<featureargs::FillSurface>);

pub(crate) const FIT_SURFACE: ArgTable = ArgTable {
    limited: &[
        ("mode", &["cloud"]),
        ("templates", &[]),
        ("seedPoint", &[]),
        ("seedNormal", &[]),
        ("seedUDirection", &[]),
        ("scan", &[]),
        ("facets", &[]),
        ("boundaryCurves", &[]),
        ("direction", &["surfaceNormal"]),
        ("directionVector", &[]),
        ("proximityLimit", &["0", "0 mm"]),
        ("matchBoundary", &["false"]),
        ("smooth", &["false"]),
        ("smoothFactor", &[]),
        ("degreeU", &["0"]),
        ("degreeV", &["0"]),
        ("spansU", &["0"]),
        ("spansV", &["0"]),
        ("minimumDegree", &["0"]),
        ("keepOriginals", &["true"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::FitSurface>)
};

pub(crate) const BRIDGE_SURFACE: ArgTable = ArgTable {
    limited: &[
        ("explicitControl", &["false"]),
        ("explicitDegree", &["0"]),
        ("explicitSpans", &["0"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::BridgeSurface>)
};

pub(crate) const SURFACE_OFFSET: ArgTable = ArgTable {
    limited: &[
        ("flips", &["false"]),
        ("offsetMode", &["automatic"]),
        ("deviationTolerance", &[]),
        ("minSpanLength", &[]),
        ("structure", &["false", "0"]),
        ("cornerDistances", &[]),
        ("shrinkToTrim", &["true"]),
        ("edgeAccuracy", &["false"]),
        ("bothSides", &["false"]),
        ("createWall", &["false"]),
        ("keepContinuity", &["none"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::SurfaceOffset>)
};

pub(crate) const SURFACE_FILLET: ArgTable = ArgTable {
    limited: &[
        ("flowControl", &["free"]),
        ("rangeStart", &["0"]),
        ("rangeEnd", &["1"]),
        ("minimumRadius", &[]),
        ("biasFactor", &[]),
        ("specify", &["centerRadius"]),
        ("tangentOffset", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::SurfaceFillet>)
};

pub(crate) const TRIM: ArgTable = ArgTable {
    choice: &[("trimMode", &["keepInside", "keepOutside", "divide"])],
    limited: &[
        ("regionPins", &[]),
        ("stages", &[]),
        ("limitProjection", &["0", "0 mm"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::Trim>)
};

pub(crate) const EXTEND: ArgTable = ArgTable::of(fields_of::<featureargs::Extend>);

pub(crate) const ALIGN_SURFACE: ArgTable = ArgTable {
    choice: &[
        ("modifyMode", &["edge", "project"]),
        ("intersection", &["fixed", "free"]),
    ],
    limited: &[
        ("modify", &["slave", "master", "both"]),
        ("alignmentType", &["default", "colinear", "directional"]),
        ("partialMode", &["off", "general"]),
        ("interiorAllowed", &["both"]),
        ("startSkew", &["0"]),
        ("endSkew", &["0"]),
        ("vectorOption", &["typed"]),
        ("slaveCurve", &[]),
        ("slaveCurveEnd", &["start"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::AlignSurface>)
};

pub(crate) const REBUILD_SURFACE: ArgTable = ArgTable::of(fields_of::<featureargs::RebuildSurface>);

pub(crate) const FAIR_SURFACE: ArgTable = ArgTable::of(fields_of::<featureargs::FairSurface>);

pub(crate) const CV_CURVE: ArgTable = ArgTable {
    choice: &[("parametrization", &["chord", "uniform", "centripetal"])],
    limited: &[
        ("pivotPosition", &["origin"]),
        ("startSnap.constraint", &[]),
        ("endSnap.constraint", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::CvCurve>)
};

pub(crate) const EDIT_POINT_CURVE: ArgTable = ArgTable {
    choice: &[("parametrization", &["chord", "uniform", "centripetal"])],
    limited: &[
        ("pointOptions", &[]),
        ("pivotPosition", &["origin"]),
        ("startSnap.constraint", &[]),
        ("endSnap.constraint", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::EditPointCurve>)
};

pub(crate) const BLEND_CURVE: ArgTable = ArgTable {
    limited: &[
        ("points", &[]),
        ("pointA", &[]),
        ("pointB", &[]),
        ("constraintA", &[]),
        ("constraintB", &[]),
        ("showPoints", &["true"]),
        ("degree", &["0"]),
        ("reduceContinuity", &["false"]),
        ("knotSpacing", &["chord"]),
        ("shapeType", &["relaxed"]),
        ("planar", &["false"]),
        ("planeRef", &[]),
        ("masterFeatureIds", &[]),
        ("rebuild", &["false"]),
        ("alignmentA", &["curveFlow"]),
        ("alignmentB", &["curveFlow"]),
        ("closestPoint", &["false"]),
        ("blendControl", &["shape"]),
        ("formFactor", &[]),
        ("lockShape", &["true"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::BlendCurve>)
};

pub(crate) const CV_SCULPT: ArgTable = ArgTable {
    choice: &[("frame", &["uvn", "world"])],
    ..ArgTable::of(fields_of::<featureargs::CvSculpt>)
};

pub(crate) const DEFORM: ArgTable = ArgTable {
    choice: &[("mode", &["bend", "lattice", "twist", "taper", "stretch"])],
    limited: &[("rig", &[])],
    ..ArgTable::of(fields_of::<featureargs::Deform>)
};

pub(crate) const FREEFORM_BOX: ArgTable = ArgTable::of(fields_of::<featureargs::FreeformBox>);

pub(crate) const FREEFORM_PLANE: ArgTable = ArgTable::of(fields_of::<featureargs::FreeformPlane>);

pub(crate) const FREEFORM_QUAD_BALL: ArgTable =
    ArgTable::of(fields_of::<featureargs::FreeformQuadBall>);

pub(crate) const CONVERT_TO_BASE_FEATURE: ArgTable =
    ArgTable::of(fields_of::<featureargs::ConvertToBaseFeature>);

pub(crate) const MESH: ArgTable = ArgTable::of(fields_of::<featureargs::Mesh>);
