// SPDX-License-Identifier: GPL-2.0-only
//! Canonical feature-kind schema registry for `features.list` and `features.add` (#4213, #4218).
use super::{KindSchema, keys::*};
use oblikovati_api::wire::featureargs;

pub(super) const SCHEMAS: &[KindSchema] = &[
    KindSchema {
        kind: featureargs::KIND_EXTRUDE,
        summary: "Extrude a closed sketch profile into a new solid or boolean join/cut/intersect.",
        accepted: EXTRUDE_KEYS,
        fields: EXTRUDE_FIELDS,
    },
    KindSchema {
        kind: featureargs::KIND_DRAFT,
        summary: "Apply a face draft taper to selected faces using a pull direction and fixed-edge, fixed-plane, or parting-line mode.",
        accepted: DRAFT_KEYS,
        fields: DRAFT_FIELDS,
    },
    KindSchema {
        kind: featureargs::KIND_FILLET,
        summary: "Round selected solid edges with a constant or variable fillet radius.",
        accepted: FILLET_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_CHAMFER,
        summary: "Bevel selected solid edges by equal distance, two distances, or distance and angle. For two-distance and distance-angle modes, distance is measured along referenceFace or referenceFaceGeom (and distance2 or the angled leg along the other adjacent face); when omitted, distance defaults deterministically to each edge's first incident face.",
        accepted: CHAMFER_KEYS,
        fields: CHAMFER_FIELDS,
    },
    KindSchema {
        kind: featureargs::KIND_MOVE_BODY,
        summary: "Translate or rotate a solid body within a part.",
        accepted: MOVE_BODY_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_HOLE,
        summary: "Create a simple, counterbore, spotface, or countersink hole on a face.",
        accepted: HOLE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_SHELL,
        summary: "Hollow a solid body with a uniform or per-face wall thickness.",
        accepted: SHELL_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_COIL,
        summary: "Sweep a closed sketch profile along a helical coil path.",
        accepted: COIL_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_EMBOSS,
        summary: "Raise or engrave a sketch profile or sketch text onto a body.",
        accepted: EMBOSS_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_RIB,
        summary: "Create a structural rib or web from an open sketch profile.",
        accepted: RIB_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: "decal",
        summary: "Apply a placed sketch image onto one or more model faces.",
        accepted: DECAL_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: "derive",
        summary: "Derive bodies, sketches, work geometry, or parameters from a source part.",
        accepted: DERIVE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: "import",
        summary: "Import STEP or STL geometry as a converted or associative reference feature.",
        accepted: IMPORT_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_UNWRAP,
        summary: "Unwrap selected model faces into a planar surface body.",
        accepted: UNWRAP_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_REVOLVE,
        summary: "Revolve a closed sketch profile around an axis.",
        accepted: REVOLVE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_SWEEP,
        summary: "Sweep a closed sketch profile along a sketch path.",
        accepted: SWEEP_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_PATTERN_RECTANGULAR,
        summary: "Pattern features along one or two rectangular directions.",
        accepted: PATTERN_RECT_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_PATTERN_CIRCULAR,
        summary: "Pattern features around an axis.",
        accepted: PATTERN_CIRC_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_MIRROR,
        summary: "Mirror features or solid bodies across a plane.",
        accepted: MIRROR_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::non_parametric_base::KIND_NON_PARAMETRIC_BASE,
        summary: "Promote a transient B-Rep body or inline BrepBodyDefinition (including explicit NURBS surfaces and curves) into a persistent Part base feature.",
        accepted: NON_PARAMETRIC_BASE_KEYS,
        fields: NON_PARAMETRIC_BASE_FIELDS,
    },
    KindSchema {
        kind: featureargs::KIND_STITCH,
        summary: "Stitch two or more surface bodies (including NURBS and analytic surfaces) into a single shell or watertight solid within tolerance.",
        accepted: STITCH_KEYS,
        fields: STITCH_FIELDS,
    },
    KindSchema {
        kind: crate::surfacing::KIND_SKIN,
        summary: "Create a first-class Class-A Skin (lofted NURBS) surface feature from ordered section curves.",
        accepted: SURFACING_SKIN_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_RAIL,
        summary: "Create a first-class Class-A Rail (monorail or birail) surface feature from a profile and rail curve(s).",
        accepted: SURFACING_RAIL_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_SQUARE,
        summary: "Create a first-class Class-A Square (Coons patch) surface feature from four boundary curves.",
        accepted: SURFACING_SQUARE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_SURFACE_REVOLVE,
        summary: "Create a first-class exact rational NURBS surface of revolution feature.",
        accepted: SURFACING_REVOLVE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_SURFACE_PRIMITIVE,
        summary: "Create a first-class exact NURBS surface primitive feature (plane, cylinder, sphere, cone, or torus).",
        accepted: SURFACING_PRIMITIVE_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_SET_PLANAR,
        summary: "Create a first-class trimmed planar surface feature from a closed planar 3D NURBS boundary curve.",
        accepted: SURFACING_SET_PLANAR_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_SURFACE_OFFSET,
        summary: "Create a first-class constant normal offset NURBS surface feature.",
        accepted: SURFACING_OFFSET_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_FREEFORM_BLEND,
        summary: "Create a first-class Class-A freeform blend surface feature between two surface edges.",
        accepted: SURFACING_BLEND_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: crate::surfacing::KIND_FLANGE,
        summary: "Create a first-class automotive draft/pull flange surface feature along a surface boundary edge.",
        accepted: SURFACING_FLANGE_KEYS,
        fields: &[],
    },
];
