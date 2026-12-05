// SPDX-License-Identifier: GPL-2.0-only
//! Rich `features.get` detail (specific surfacing kind, expression-backed scalars,
//! `ReferenceKey`/`FeatureId` slots + inputs, effective `args`, and evaluated `outputs`)
//! and `args` merge-patch support for `features.edit` (G4, #4251).

use super::surfacing_scalars::surfacing_scalars;
use oblikovati_api::{
    json::JsonValue,
    wire::{
        FeatureDetail, FeatureError, FeatureInfo, FeatureInputRef, FeatureOutputs, FeatureScalar,
        FeatureSlot,
    },
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        AuthoredFeature, FeatureId,
        part::{PartFeatureDefinition, PartFeatureEvaluation},
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation,
        },
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, ReferenceEnvelope},
};

/// Specific camelCase wire kind for a `SurfacingOperation` (G4).
pub(crate) fn surfacing_operation_kind(op: &SurfacingOperation) -> &'static str {
    match op {
        SurfacingOperation::Skin { .. } => "skin",
        SurfacingOperation::Rail { .. } => "rail",
        SurfacingOperation::Square { .. } => "square",
        SurfacingOperation::Revolve { .. } => "revolve",
        SurfacingOperation::PrimitivePlane { .. } => "primitivePlane",
        SurfacingOperation::PrimitiveCylinder { .. } => "primitiveCylinder",
        SurfacingOperation::PrimitiveSphere { .. } => "primitiveSphere",
        SurfacingOperation::PrimitiveCone { .. } => "primitiveCone",
        SurfacingOperation::PrimitiveTorus { .. } => "primitiveTorus",
        SurfacingOperation::PrimitiveCube { .. } => "primitiveCube",
        SurfacingOperation::SetPlanar { .. } => "setPlanar",
        SurfacingOperation::SurfaceOffset { .. } => "surfaceOffset",
        SurfacingOperation::FreeformBlend { .. } => "freeformBlend",
        SurfacingOperation::Flange { .. } => "flange",
        SurfacingOperation::SurfaceFillet { .. } => "surfaceFillet",
        SurfacingOperation::TrimSurface { .. } => "trimSurface",
        SurfacingOperation::UntrimSurface { .. } => "untrimSurface",
        SurfacingOperation::ExtendSurface { .. } => "extendSurface",
        SurfacingOperation::AlignSurface { .. } => "alignSurface",
        SurfacingOperation::RebuildSurface { .. } => "rebuildSurface",
        SurfacingOperation::FairSurface { .. } => "fairSurface",
        SurfacingOperation::SubdSurface { .. } => "subdSurface",
        SurfacingOperation::Curve3D { .. } => "curve3d",
        SurfacingOperation::DeformSurface { .. } => "deformSurface",
        SurfacingOperation::MeshSurface { .. } => "meshSurface",
        SurfacingOperation::CvSculpt { .. } => "cvSculpt",
    }
}

pub(crate) struct FeatureDetailContext<'a> {
    pub(crate) snapshot: &'a DocumentSnapshot,
    pub(crate) history: &'a DocumentEditHistory,
    pub(crate) guid: DocumentGuid,
    pub(crate) evaluation: Option<&'a PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
}

pub(crate) fn build_rich_detail(
    feature: &AuthoredFeature<PartFeatureDefinition>,
    index: i64,
    errors: &[FeatureError],
    ctx: &FeatureDetailContext<'_>,
    base_scalars: Option<Vec<FeatureScalar>>,
) -> FeatureDetail {
    let id = feature.id().0;
    let health = if feature.suppressed() {
        "suppressed".to_string()
    } else {
        errors
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.message.clone())
            .unwrap_or_default()
    };
    let outputs = ctx
        .evaluation
        .and_then(|eval| collect_outputs(eval, feature.id(), ctx.history, ctx.guid))
        .map(Box::new);

    if let PartFeatureDefinition::Surfacing(def) = feature.definition() {
        let kind = surfacing_operation_kind(def.operation()).to_string();
        let scalars = surfacing_scalars(def, ctx.snapshot);
        let (slots, inputs) = surfacing_slots_and_inputs(def, ctx.snapshot);
        let args = JsonValue(serde_json::to_value(def.operation()).ok());
        return FeatureDetail {
            feature_info: FeatureInfo {
                id,
                name: feature.name().into(),
                kind,
                suppressed: feature.suppressed(),
                health,
            },
            index,
            scalars: (!scalars.is_empty()).then_some(scalars),
            slots: (!slots.is_empty()).then_some(slots),
            args,
            inputs: (!inputs.is_empty()).then_some(inputs),
            outputs,
        };
    }

    FeatureDetail {
        feature_info: FeatureInfo {
            id,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
            suppressed: feature.suppressed(),
            health,
        },
        index,
        scalars: base_scalars,
        slots: None,
        args: JsonValue::default(),
        inputs: None,
        outputs,
    }
}

fn surfacing_slots_and_inputs(
    def: &SurfacingFeatureDefinition,
    snapshot: &DocumentSnapshot,
) -> (Vec<FeatureSlot>, Vec<FeatureInputRef>) {
    let refs = def.input_refs();
    let mut slots = Vec::new();
    let mut inputs = Vec::new();

    if !refs.sketch_curve_refs.is_empty() {
        slots.push(FeatureSlot {
            index: slots.len() as i64,
            label: "Curves".into(),
            kind: "sketchCurve".into(),
            multi: true,
            count: refs.sketch_curve_refs.len() as i64,
        });
        for r in &refs.sketch_curve_refs {
            inputs.push(geo_ref_to_input("curves", r, snapshot));
        }
    }
    if !refs.body_refs.is_empty() {
        slots.push(FeatureSlot {
            index: slots.len() as i64,
            label: "Bodies".into(),
            kind: "body".into(),
            multi: true,
            count: refs.body_refs.len() as i64,
        });
        for r in &refs.body_refs {
            inputs.push(geo_ref_to_input("bodies", r, snapshot));
        }
    }
    if !refs.face_refs.is_empty() {
        slots.push(FeatureSlot {
            index: slots.len() as i64,
            label: "Faces".into(),
            kind: "face".into(),
            multi: true,
            count: refs.face_refs.len() as i64,
        });
        for r in &refs.face_refs {
            inputs.push(geo_ref_to_input("faces", r, snapshot));
        }
    }
    for &pid in &refs.parameter_ids {
        inputs.push(FeatureInputRef {
            slot: "parameters".into(),
            kind: "parameter".into(),
            feature_id: 0,
            sketch_index: None,
            reference_key: String::new(),
            parameter_id: pid,
        });
    }
    (slots, inputs)
}

fn geo_ref_to_input(
    slot: &str,
    geo: &SurfacingGeometryRef,
    snapshot: &DocumentSnapshot,
) -> FeatureInputRef {
    match geo {
        SurfacingGeometryRef::SketchCurve {
            sketch_id,
            reference_key,
            ..
        } => {
            let sketch_index = sketch_id.and_then(|sid| {
                snapshot
                    .sketches
                    .sketches()
                    .iter()
                    .position(|s| s.id() == sid)
                    .map(|i| Box::new(i as i64))
            });
            FeatureInputRef {
                slot: slot.into(),
                kind: "sketchCurve".into(),
                feature_id: 0,
                sketch_index,
                reference_key: reference_key.clone().unwrap_or_default(),
                parameter_id: 0,
            }
        }
        SurfacingGeometryRef::ModelEdge {
            feature_id,
            reference_key,
            ..
        } => FeatureInputRef {
            slot: slot.into(),
            kind: "edge".into(),
            feature_id: feature_id.map(|f| f.0).unwrap_or(0),
            sketch_index: None,
            reference_key: reference_key.clone().unwrap_or_default(),
            parameter_id: 0,
        },
        SurfacingGeometryRef::SurfaceBody {
            feature_id,
            reference_key,
            ..
        } => FeatureInputRef {
            slot: slot.into(),
            kind: "face".into(),
            feature_id: feature_id.map(|f| f.0).unwrap_or(0),
            sketch_index: None,
            reference_key: reference_key.clone().unwrap_or_default(),
            parameter_id: 0,
        },
        SurfacingGeometryRef::WorkPlane { feature_id, .. } => FeatureInputRef {
            slot: slot.into(),
            kind: "workPlane".into(),
            feature_id: feature_id.map(|f| f.0).unwrap_or(0),
            sketch_index: None,
            reference_key: String::new(),
            parameter_id: 0,
        },
    }
}

pub(crate) fn collect_outputs(
    evaluation: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    feature_id: FeatureId,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Option<FeatureOutputs> {
    for (body_idx, (fid, body)) in evaluation.ordered_body_outputs().enumerate() {
        if fid != feature_id {
            continue;
        }
        let body_key = body
            .body_reference_key(history, guid)
            .map(hex_encode)
            .unwrap_or_default();
        let face_keys: Vec<String> = body
            .face_reference_keys(history, guid)
            .unwrap_or_default()
            .iter()
            .map(|k| hex_encode(k))
            .collect();
        let edge_keys: Vec<String> = body
            .subentity_reference_keys(history, guid)
            .unwrap_or_default()
            .into_iter()
            .filter(|k| ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 2))
            .map(|k| hex_encode(&k))
            .collect();
        return Some(FeatureOutputs {
            body_index: Some(Box::new(body_idx as i64)),
            body_key,
            face_keys: (!face_keys.is_empty()).then_some(face_keys),
            edge_keys: (!edge_keys.is_empty()).then_some(edge_keys),
            superseded_body_keys: None,
        });
    }
    None
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
