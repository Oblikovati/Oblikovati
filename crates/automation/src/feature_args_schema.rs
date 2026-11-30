// SPDX-License-Identifier: GPL-2.0-only
//! Canonical argument schemas and unknown-key validation for `features.add` (#4213, #4215).
use oblikovati_api::{
    Error,
    json::JsonValue,
    wire::{FeatureKindInfo, featureargs},
};
use serde_json::{Map, Value, json};

mod geom;

struct FieldSpec {
    name: &'static str,
    ty: &'static str,
    allowed: &'static [&'static str],
}

struct KindSchema {
    kind: &'static str,
    summary: &'static str,
    accepted: &'static [&'static str],
    fields: &'static [FieldSpec],
}

const fn field(name: &'static str, ty: &'static str) -> FieldSpec {
    FieldSpec {
        name,
        ty,
        allowed: &[],
    }
}

const fn enum_field(
    name: &'static str,
    ty: &'static str,
    allowed: &'static [&'static str],
) -> FieldSpec {
    FieldSpec { name, ty, allowed }
}

const EXTRUDE_KEYS: &[&str] = &[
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

const EXTRUDE_FIELDS: &[FieldSpec] = &[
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

const FILLET_KEYS: &[&str] = &[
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

const CHAMFER_KEYS: &[&str] = &[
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

const MOVE_BODY_KEYS: &[&str] = &["bodyIndex", "translation", "operations"];

const HOLE_KEYS: &[&str] = &[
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

const SHELL_KEYS: &[&str] = &[
    "faceRefs",
    "thickness",
    "facesGeom",
    "direction",
    "faceThicknesses",
];

const COIL_KEYS: &[&str] = &[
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

const EMBOSS_KEYS: &[&str] = &[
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

const RIB_KEYS: &[&str] = &[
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

const DECAL_KEYS: &[&str] = &[
    "sketchIndex",
    "imageId",
    "faceRef",
    "chainFaces",
    "wrapToFace",
];

const DERIVE_KEYS: &[&str] = &[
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

const IMPORT_KEYS: &[&str] = &[
    "sourcePath",
    "sourceName",
    "fileKind",
    "importMode",
    "bodyNames",
    "stlUnits",
    "unitScale",
];

const UNWRAP_KEYS: &[&str] = &["faceRef"];

const REVOLVE_KEYS: &[&str] = &[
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

const SWEEP_KEYS: &[&str] = &[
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

const PATTERN_RECT_KEYS: &[&str] = &[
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

const PATTERN_CIRC_KEYS: &[&str] = &[
    "sourceFeatures",
    "count",
    "countExpr",
    "angle",
    "axisPoint",
    "axisDir",
    "midPlane",
    "patternPlacement",
];

const MIRROR_KEYS: &[&str] = &[
    "sourceFeatures",
    "origin",
    "normal",
    "mode",
    "removeOriginal",
    "operation",
];

const SCHEMAS: &[KindSchema] = &[
    KindSchema {
        kind: featureargs::KIND_EXTRUDE,
        summary: "Extrude a closed sketch profile into a new solid or boolean join/cut/intersect.",
        accepted: EXTRUDE_KEYS,
        fields: EXTRUDE_FIELDS,
    },
    KindSchema {
        kind: featureargs::KIND_FILLET,
        summary: "Round selected solid edges with a constant or variable fillet radius.",
        accepted: FILLET_KEYS,
        fields: &[],
    },
    KindSchema {
        kind: featureargs::KIND_CHAMFER,
        summary: "Bevel selected solid edges by equal distance, two distances, or distance and angle.",
        accepted: CHAMFER_KEYS,
        fields: &[],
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
];

/// Return the canonical list of supported feature kinds with JSON argument schemas.
pub fn feature_kind_infos() -> Vec<FeatureKindInfo> {
    SCHEMAS
        .iter()
        .map(|entry| FeatureKindInfo {
            kind: entry.kind.into(),
            summary: entry.summary.into(),
            schema: JsonValue(Some(schema_object(entry))),
        })
        .collect()
}

/// Return the accepted top-level JSON argument keys for a supported feature kind.
pub fn accepted_keys(kind: &str) -> Option<&'static [&'static str]> {
    SCHEMAS
        .iter()
        .find(|entry| entry.kind == kind)
        .map(|entry| entry.accepted)
}

/// Reject unknown top-level argument keys before any model mutation occurs (#4215).
pub(crate) fn validate_feature_args(kind: &str, args: &Option<Value>) -> Result<(), Error> {
    let Some(accepted) = accepted_keys(kind) else {
        return Ok(());
    };
    let Some(value) = args else {
        return Ok(());
    };
    let Some(map) = value.as_object() else {
        if value.is_null() {
            return Ok(());
        }
        return Err(Error(format!("{kind} arguments: expected a JSON object")));
    };
    for key in map.keys() {
        if !accepted.contains(&key.as_str()) {
            return Err(Error(format!(
                "{kind} argument {key:?}: unknown key; accepted keys are {accepted:?}"
            )));
        }
    }
    Ok(())
}

fn schema_object(entry: &KindSchema) -> Value {
    let mut properties = Map::new();
    for &key in entry.accepted {
        let spec = entry.fields.iter().find(|field| field.name == key);
        let prop = match spec {
            Some(field) if !field.allowed.is_empty() => json!({
                "type": field.ty,
                "enum": field.allowed,
            }),
            Some(field) if matches!(key, "toFaceGeom" | "fromFaceGeom") && field.ty == "object" => {
                geom::face_selector_schema()
            }
            Some(field) => json!({ "type": field.ty }),
            None => json!({}),
        };
        properties.insert(key.into(), prop);
    }
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": properties,
    })
}
