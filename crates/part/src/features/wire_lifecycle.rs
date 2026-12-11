// SPDX-License-Identifier: GPL-2.0-only
//! Canonical feature lifecycle, model tree, end-of-part, sketch settings, and datum visibility handlers.

use crate::{
    FeatureEvaluationStatus,
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, FeatureReadKey},
    features::{
        wire::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    origin_visibility::OriginItem,
};
use oblikovati_api::{
    types::{
        WORK_REF_CENTER, WORK_REF_X_AXIS, WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS,
        WORK_REF_YZ_PLANE, WORK_REF_Z_AXIS,
    },
    wire::*,
};
use oblikovati_foundation::{Document, DomainError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Wire method name for per-feature runtime timing telemetry.
pub const METHOD_FEATURES_PERF: &str = "features.perf";

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfArgs {
    #[serde(default)]
    id: Option<u64>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfEntry {
    id: u64,
    name: String,
    kind: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeaturePerfListResult {
    features: Vec<FeaturePerfEntry>,
}

pub(crate) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_FEATURES_DELETE => handle_delete(doc, eval, json),
        METHOD_FEATURES_RENAME => handle_rename(doc, json),
        METHOD_FEATURES_REORDER => handle_reorder(doc, eval, json),
        METHOD_FEATURES_SET_SUPPRESSED => handle_set_suppressed(doc, eval, json),
        METHOD_FEATURES_DEPENDENCIES => handle_dependencies(doc, json),
        METHOD_FEATURES_PERF => handle_perf(doc, eval, json),
        METHOD_MODEL_TREE => handle_model_tree(doc, eval),
        METHOD_DOCUMENT_GET_END_OF_PART => encode_json(&eop_result(doc.features().end_of_part())),
        METHOD_DOCUMENT_SET_END_OF_PART => handle_set_eop(doc, eval, json),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => encode_json(&SketchSettingsResult {
            settings: doc.sketch_settings().clone(),
        }),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => handle_set_sketch_settings(doc, json),
        METHOD_WORK_FEATURES_SET_VISIBLE => handle_set_work_visible(doc, json),
        _ => return None,
    })
}

fn handle_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: FeatureRefArgs = decode_json(METHOD_FEATURES_DELETE, json)?;
    let id = FeatureId(req.id);
    doc.delete_feature(id)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&OKResult { ok: true })
}

fn handle_rename(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: RenameFeatureArgs = decode_json(METHOD_FEATURES_RENAME, json)?;
    let name = req.name.trim();
    if name.is_empty() {
        return Err(wire_err("features.rename", "non-empty feature name"));
    }
    let id = FeatureId(req.id);
    doc.rename_feature(id, name)?;
    feature_detail_reply(doc, id)
}

fn handle_reorder(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: ReorderFeatureArgs = decode_json(METHOD_FEATURES_REORDER, json)?;
    let index = usize::try_from(req.new_index).map_err(|_| {
        wire_err(
            "features.reorder",
            format!("non-negative index, got {}", req.new_index),
        )
    })?;
    let id = FeatureId(req.id);
    doc.reorder_feature(id, index)?;
    let _ = eval.evaluate(doc)?;
    feature_detail_reply(doc, id)
}

fn handle_set_suppressed(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: SetFeatureSuppressedArgs = decode_json(METHOD_FEATURES_SET_SUPPRESSED, json)?;
    let id = FeatureId(req.id);
    doc.set_suppressed(id, req.suppressed)?;
    let _ = eval.evaluate(doc)?;
    feature_detail_reply(doc, id)
}

fn handle_dependencies(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let req: FeatureDependenciesArgs = decode_json(METHOD_FEATURES_DEPENDENCIES, json)?;
    let target = FeatureId(req.id);
    let feat = doc
        .features()
        .get(target)
        .map_err(|e| wire_err("features.dependencies", e))?;
    let (mut feats, mut sketches, mut params, mut planes) = (
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
        BTreeSet::new(),
    );
    for key in feat.reads().keys() {
        match *key {
            FeatureReadKey::Feature(fid) if fid != target => {
                let is_plane = doc
                    .features()
                    .get(fid)
                    .is_ok_and(|f| f.definition().kind() == "work-plane");
                if is_plane {
                    planes.insert(fid.0);
                } else {
                    feats.insert(fid.0);
                }
            }
            FeatureReadKey::Sketch(sid) => {
                sketches.insert(sid);
            }
            FeatureReadKey::Parameter(pid) => {
                params.insert(pid);
            }
            FeatureReadKey::Feature(_) => {}
        }
    }
    let key = FeatureReadKey::Feature(target);
    let dep_feats: BTreeSet<u64> = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.id() != target && f.reads().keys().contains(&key))
        .map(|f| f.id().0)
        .collect();
    let dep_sketches: BTreeSet<u64> = doc
        .sketches()
        .sketches()
        .iter()
        .filter(|s| s.read_footprint().keys().contains(&key))
        .map(|s| s.id().0)
        .collect();
    let opt = |s: BTreeSet<u64>| (!s.is_empty()).then(|| s.into_iter().collect());
    encode_json(&FeatureDependenciesResult {
        id: req.id,
        feature_i_ds: opt(feats),
        sketch_i_ds: opt(sketches),
        parameter_i_ds: opt(params),
        work_plane_i_ds: opt(planes),
        dependent_feature_i_ds: opt(dep_feats),
        dependent_sketch_i_ds: opt(dep_sketches),
    })
}

fn handle_perf(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FeaturePerfArgs = decode_json(METHOD_FEATURES_PERF, json)?;
    let _ = eval.evaluate(doc)?;
    if let Some(id) = args.id {
        let f = doc
            .features()
            .get(FeatureId(id))
            .map_err(|_| wire_err("features.perf", format!("existing feature id {id}")))?;
        return encode_json(&FeaturePerfEntry {
            id,
            name: f.name().to_owned(),
            kind: f.definition().kind().to_owned(),
        });
    }
    if let Some(name) = args.name {
        let f = doc
            .features()
            .features()
            .iter()
            .find(|f| f.name() == name)
            .ok_or_else(|| wire_err("features.perf", format!("existing feature {name:?}")))?;
        return encode_json(&FeaturePerfEntry {
            id: f.id().0,
            name: f.name().to_owned(),
            kind: f.definition().kind().to_owned(),
        });
    }
    let features = doc
        .features()
        .features()
        .iter()
        .map(|f| FeaturePerfEntry {
            id: f.id().0,
            name: f.name().to_owned(),
            kind: f.definition().kind().to_owned(),
        })
        .collect();
    encode_json(&FeaturePerfListResult { features })
}

fn handle_model_tree(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let params: Vec<String> = doc
        .parameters()
        .ids()
        .iter()
        .filter_map(|&id| doc.parameters().get(id))
        .map(|p| p.name.clone())
        .collect();
    let features: Vec<FeatureInfo> = doc
        .features()
        .features()
        .iter()
        .map(|f| {
            let sup = doc.feature_suppressed(f.id()).unwrap_or(f.suppressed());
            let health = if sup {
                "suppressed".to_owned()
            } else {
                evaluated
                    .health()
                    .iter()
                    .find(|h| h.feature.0 == f.id().0)
                    .and_then(|h| match &h.status {
                        FeatureEvaluationStatus::Failed(e) => Some(format!("{e:?}")),
                        FeatureEvaluationStatus::ConditionFailed(e) => Some(e.to_string()),
                        _ => None,
                    })
                    .unwrap_or_default()
            };
            FeatureInfo {
                id: f.id().0,
                name: f.name().to_owned(),
                kind: f.definition().kind().to_owned(),
                suppressed: sup,
                health,
            }
        })
        .collect();
    encode_json(&ModelTreeResult {
        document: doc.base().metadata().display_name.clone(),
        parameters: Some(params),
        sketches: doc.sketches().sketches().len() as i64,
        features: Some(features),
        bodies: evaluated.body_count() as i64,
    })
}

fn handle_set_eop(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: SetEndOfPartArgs = decode_json(METHOD_DOCUMENT_SET_END_OF_PART, json)?;
    let cutoff = if req.position < 0 {
        None
    } else {
        Some(usize::try_from(req.position).map_err(|_| {
            wire_err(
                "document.setEndOfPart",
                format!("valid index, got {}", req.position),
            )
        })?)
    };
    doc.set_end_of_part(cutoff)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&eop_result(doc.features().end_of_part()))
}

fn handle_set_sketch_settings(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: SetSketchSettingsArgs = decode_json(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, json)?;
    doc.set_sketch_settings(req.settings.clone());
    encode_json(&SketchSettingsResult {
        settings: req.settings,
    })
}

fn handle_set_work_visible(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: SetWorkFeatureVisibleArgs = decode_json(METHOD_WORK_FEATURES_SET_VISIBLE, json)?;
    let origin = match req.ref_.as_str() {
        WORK_REF_YZ_PLANE => Some(OriginItem::YzPlane),
        WORK_REF_XZ_PLANE => Some(OriginItem::XzPlane),
        WORK_REF_XY_PLANE => Some(OriginItem::XyPlane),
        WORK_REF_X_AXIS => Some(OriginItem::XAxis),
        WORK_REF_Y_AXIS => Some(OriginItem::YAxis),
        WORK_REF_Z_AXIS => Some(OriginItem::ZAxis),
        WORK_REF_CENTER => Some(OriginItem::CenterPoint),
        _ => None,
    };
    if let Some(item) = origin {
        doc.set_origin_visible(item, req.visible);
        return encode_json(&OKResult { ok: true });
    }
    let feat = doc
        .features()
        .features()
        .iter()
        .find(|f| f.name() == req.ref_ || f.id().0.to_string() == req.ref_)
        .ok_or_else(|| {
            wire_err(
                "workFeatures.setVisible",
                format!("known work ref {:?}", req.ref_),
            )
        })?;
    let id = feat.id().0;
    doc.set_datum_visible(id, req.visible);
    encode_json(&OKResult { ok: true })
}

fn eop_result(cutoff: Option<usize>) -> EndOfPartResult {
    EndOfPartResult {
        position: cutoff.map(|i| i as i64).unwrap_or(-1),
        rolled_back: cutoff.is_some(),
    }
}

fn feature_detail_reply(doc: &PartDocument, id: FeatureId) -> Result<String, DomainError> {
    let idx = doc
        .features()
        .features()
        .iter()
        .position(|f| f.id() == id)
        .ok_or_else(|| wire_err("features", format!("existing feature id {}", id.0)))?;
    let f = &doc.features().features()[idx];
    let sup = doc.feature_suppressed(id).unwrap_or(f.suppressed());
    encode_json(&FeatureDetailResult {
        feature: FeatureDetail {
            feature_info: FeatureInfo {
                id: id.0,
                name: f.name().to_owned(),
                kind: f.definition().kind().to_owned(),
                suppressed: sup,
                health: if sup { "suppressed" } else { "healthy" }.into(),
            },
            index: idx as i64,
            scalars: None,
            slots: None,
            args: Default::default(),
            inputs: None,
            outputs: None,
        },
    })
}
