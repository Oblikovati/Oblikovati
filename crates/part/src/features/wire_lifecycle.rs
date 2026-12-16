// SPDX-License-Identifier: GPL-2.0-only
//! Canonical feature lifecycle, model tree, end-of-part, sketch settings, and datum visibility handlers.

use crate::{
    FeatureEvaluationStatus,
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, FeatureReadKey},
    features::{
        wire::{decode_json, encode_json, feature_detail_result},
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

/// Dispatch Part feature and work-feature lifecycle wire methods when matched.
pub(crate) fn try_dispatch_lifecycle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_FEATURES_DELETE => handle_delete(doc, eval, json),
        METHOD_FEATURES_DEPENDENCIES => handle_dependencies(doc, json),
        METHOD_FEATURES_RENAME => handle_rename(doc, eval, json),
        METHOD_FEATURES_REORDER => handle_reorder(doc, eval, json),
        METHOD_FEATURES_SET_SUPPRESSED => handle_set_suppressed(doc, eval, json),
        METHOD_FEATURES_PERF => handle_perf(doc, eval, json),
        METHOD_MODEL_TREE => handle_model_tree(doc, eval),
        METHOD_DOCUMENT_GET_END_OF_PART => encode_json(&eop_result(doc.features().end_of_part())),
        METHOD_DOCUMENT_SET_END_OF_PART => handle_set_eop(doc, eval, json),
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS => encode_json(&SketchSettingsResult {
            settings: doc.sketch_settings().clone(),
        }),
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS => handle_set_sketch_settings(doc, json),
        METHOD_WORK_FEATURES_DELETE => handle_work_feature_delete(doc, eval, json),
        METHOD_WORK_FEATURES_SET_VISIBLE => handle_work_feature_visible(doc, json),
        _ => return None,
    })
}

fn handle_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FeatureRefArgs = decode_json(METHOD_FEATURES_DELETE, json)?;
    doc.delete_feature(FeatureId(args.id))?;
    let _ = eval.evaluate(doc)?;
    encode_json(&DeleteFeatureResult {
        id: args.id,
        deleted: true,
    })
}

fn handle_rename(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: RenameFeatureArgs = decode_json(METHOD_FEATURES_RENAME, json)?;
    let name = args.name.trim();
    if name.is_empty() {
        return Err(wire_err("features.rename", "non-empty feature name"));
    }
    let id = FeatureId(args.id);
    doc.rename_feature(id, name)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, id)?)
}

fn handle_reorder(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: ReorderFeatureArgs = decode_json(METHOD_FEATURES_REORDER, json)?;
    let index = usize::try_from(args.new_index).map_err(|_| {
        wire_err(
            format!("reorder newIndex {}", args.new_index),
            "non-negative feature index",
        )
    })?;
    let id = FeatureId(args.id);
    doc.reorder_feature(id, index)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, id)?)
}

fn handle_set_suppressed(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: SetFeatureSuppressedArgs = decode_json(METHOD_FEATURES_SET_SUPPRESSED, json)?;
    let id = FeatureId(args.id);
    doc.set_suppressed(id, args.suppressed)?;
    let evaluated = eval.evaluate(doc)?;
    encode_json(&feature_detail_result(doc, &evaluated, id)?)
}

fn handle_dependencies(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: FeatureDependenciesArgs = decode_json(METHOD_FEATURES_DEPENDENCIES, json)?;
    let target = FeatureId(args.id);
    let feature = doc
        .features()
        .get(target)
        .map_err(|e| wire_err(format!("features.dependencies id {}", args.id), e))?;
    let (feats, sketches, params, planes) = collect_upstream_reads(doc, target, feature.reads());
    let (dep_feats, dep_sketches) = collect_downstream_dependents(doc, target);
    encode_json(&FeatureDependenciesResult {
        id: args.id,
        feature_i_ds: non_empty_vec(feats),
        sketch_i_ds: non_empty_vec(sketches),
        parameter_i_ds: non_empty_vec(params),
        work_plane_i_ds: non_empty_vec(planes),
        dependent_feature_i_ds: non_empty_vec(dep_feats),
        dependent_sketch_i_ds: non_empty_vec(dep_sketches),
    })
}

type UpstreamSets = (BTreeSet<u64>, BTreeSet<u64>, BTreeSet<u64>, BTreeSet<u64>);

fn collect_upstream_reads(
    doc: &PartDocument,
    target: FeatureId,
    reads: &crate::feature::FeatureReadFootprint,
) -> UpstreamSets {
    let (mut feats, mut sketches, mut params, mut planes): UpstreamSets = Default::default();
    for key in reads.keys() {
        match *key {
            FeatureReadKey::Feature(fid) if fid != target => {
                if doc
                    .features()
                    .get(fid)
                    .is_ok_and(|f| f.definition().kind() == "work-plane")
                {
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
    (feats, sketches, params, planes)
}

fn collect_downstream_dependents(
    doc: &PartDocument,
    target: FeatureId,
) -> (BTreeSet<u64>, BTreeSet<u64>) {
    let key = FeatureReadKey::Feature(target);
    let dep_feats = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.id() != target && f.reads().keys().contains(&key))
        .map(|f| f.id().0)
        .collect();
    let dep_sketches = doc
        .sketches()
        .sketches()
        .iter()
        .filter(|s| s.read_footprint().keys().contains(&key))
        .map(|s| s.id().0)
        .collect();
    (dep_feats, dep_sketches)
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

fn handle_work_feature_delete(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeleteWorkFeatureArgs = decode_json(METHOD_WORK_FEATURES_DELETE, json)?;
    if parse_origin_item(&args.ref_).is_some() {
        return Err(wire_err(
            format!("workFeatures.delete {:?}", args.ref_),
            "user datum reference (cannot delete origin work feature)",
        ));
    }
    let id = resolve_user_datum_ref(doc, &args.ref_)?;
    let removed = delete_datum_with_policy(doc, id, &args.ref_, args.retain_dependents)?;
    let _ = eval.evaluate(doc)?;
    encode_json(&DeleteWorkFeatureResult {
        deleted: Some(removed),
    })
}

fn delete_datum_with_policy(
    doc: &mut PartDocument,
    root: FeatureId,
    root_ref: &str,
    retain_dependents: bool,
) -> Result<Vec<String>, DomainError> {
    let mut order = Vec::new();
    if !retain_dependents {
        collect_dependent_datums(doc, root, &mut order);
    }
    order.push((root, root_ref.to_owned()));
    let mut deleted = Vec::with_capacity(order.len());
    for (id, label) in order {
        doc.delete_feature(id)?;
        deleted.push(label);
    }
    Ok(deleted)
}

fn collect_dependent_datums(
    doc: &PartDocument,
    parent: FeatureId,
    out: &mut Vec<(FeatureId, String)>,
) {
    let key = FeatureReadKey::Feature(parent);
    let children: Vec<(FeatureId, String)> = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.id() != parent && f.reads().keys().contains(&key))
        .filter_map(|f| datum_ref_for(f.definition().kind(), f.id()).map(|r| (f.id(), r)))
        .collect();
    for (cid, cref) in children {
        collect_dependent_datums(doc, cid, out);
        if !out.iter().any(|(existing, _)| *existing == cid) {
            out.push((cid, cref));
        }
    }
}

fn datum_ref_for(kind: &str, id: FeatureId) -> Option<String> {
    match kind {
        "work-plane" => Some(format!("plane/{}", id.0)),
        "work-axis" => Some(format!("axis/{}", id.0)),
        "work-point" => Some(format!("point/{}", id.0)),
        _ => None,
    }
}

fn handle_work_feature_visible(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let args: SetWorkFeatureVisibleArgs = decode_json(METHOD_WORK_FEATURES_SET_VISIBLE, json)?;
    if let Some(origin) = parse_origin_item(&args.ref_) {
        doc.set_origin_visible(origin, args.visible);
        return encode_json(&OKResult { ok: true });
    }
    let id = resolve_user_datum_ref(doc, &args.ref_)?;
    doc.set_datum_visible(id, args.visible)?;
    encode_json(&OKResult { ok: true })
}

fn resolve_user_datum_ref(doc: &PartDocument, raw: &str) -> Result<FeatureId, DomainError> {
    let trimmed = raw.trim();
    if let Some((prefix, num)) = trimmed.split_once('/')
        && let Ok(raw_id) = num.parse::<u64>()
    {
        return match_datum_feature(doc, prefix, raw_id, trimmed);
    }
    if let Some(found) = doc
        .features()
        .features()
        .iter()
        .find(|f| f.name() == trimmed || f.id().0.to_string() == trimmed)
        && datum_ref_for(found.definition().kind(), found.id()).is_some()
    {
        return Ok(found.id());
    }
    Err(wire_err(
        format!("work feature ref {trimmed:?}"),
        "plane/<id>, axis/<id>, point/<id>, or existing datum name",
    ))
}

fn match_datum_feature(
    doc: &PartDocument,
    prefix: &str,
    raw_id: u64,
    full_ref: &str,
) -> Result<FeatureId, DomainError> {
    let expected_kind = match prefix {
        "plane" => "work-plane",
        "axis" => "work-axis",
        "point" => "work-point",
        _ => {
            return Err(wire_err(
                format!("work feature ref {full_ref:?}"),
                "plane/<id>, axis/<id>, or point/<id>",
            ));
        }
    };
    let id = FeatureId(raw_id);
    if doc
        .features()
        .get(id)
        .is_ok_and(|f| f.definition().kind() == expected_kind)
    {
        return Ok(id);
    }
    Err(wire_err(
        format!("work feature ref {full_ref:?}"),
        format!("existing {expected_kind} feature"),
    ))
}

fn parse_origin_item(reference: &str) -> Option<OriginItem> {
    match reference {
        WORK_REF_YZ_PLANE => Some(OriginItem::YzPlane),
        WORK_REF_XZ_PLANE => Some(OriginItem::XzPlane),
        WORK_REF_XY_PLANE => Some(OriginItem::XyPlane),
        WORK_REF_X_AXIS => Some(OriginItem::XAxis),
        WORK_REF_Y_AXIS => Some(OriginItem::YAxis),
        WORK_REF_Z_AXIS => Some(OriginItem::ZAxis),
        WORK_REF_CENTER => Some(OriginItem::CenterPoint),
        _ => None,
    }
}

fn eop_result(cutoff: Option<usize>) -> EndOfPartResult {
    EndOfPartResult {
        position: cutoff.map(|i| i as i64).unwrap_or(-1),
        rolled_back: cutoff.is_some(),
    }
}

fn non_empty_vec(set: BTreeSet<u64>) -> Option<Vec<u64>> {
    (!set.is_empty()).then(|| set.into_iter().collect())
}
