// SPDX-License-Identifier: GPL-2.0-only
//! Extended Part wire handlers: transient B-Rep, non-parametric base, stitch, body & surface queries.

#[path = "wire_analysis_surface.rs"]
mod wire_analysis_surface;
#[path = "wire_body_queries.rs"]
mod wire_body_queries;
#[path = "wire_brep_ext.rs"]
mod wire_brep_ext;

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        non_parametric_base::{
            BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
        stitch::{StitchDefinition, StitchRecipe},
    },
    features::{wire_cut_edges, wire_helpers::wire_err},
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::{
    BodyInfo, BodyListResult, BodyTopology, BrepCreateFromDefinitionArgs, BrepHandleArgs,
    BrepListResult, CreatePrimitiveArgs, ListWorkSurfacesResult, METHOD_BODY_LIST,
    METHOD_BREP_CREATE_FROM_DEFINITION, METHOD_BREP_CREATE_PRIMITIVE, METHOD_BREP_DELETE,
    METHOD_BREP_DESCRIBE, METHOD_BREP_LIST, METHOD_MODEL_REFERENCE_KEYS,
    METHOD_SKETCH_PROJECT_CUT_EDGES, METHOD_WORK_SURFACES_LIST, ReferenceKeysResult, TopologyRef,
    WorkSurfaceInfo,
    featureargs::{
        KIND_NON_PARAMETRIC_BASE_FEATURE, KIND_STITCH, NonParametricBaseFeature, Stitch,
    },
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Dispatch extended Part B-Rep, body, surface, reference-key, and cut-edge wire methods.
pub(crate) fn dispatch_extended(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    if let Some(reply) = try_dispatch_surfacing_family(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = try_dispatch_brep(eval, method, json) {
        return reply;
    }
    if let Some(reply) =
        crate::features::wire_surfacing_inspect::try_dispatch_inspect(doc, eval, method, json)
    {
        return reply;
    }
    if let Some(reply) =
        crate::features::wire_surfacing_locators::try_dispatch_locators(doc, eval, method, json)
    {
        return reply;
    }
    if let Some(reply) =
        crate::features::wire_surfacing_studio::try_dispatch_studio(doc, method, json)
    {
        return reply;
    }
    if let Some(reply) = crate::features::wire_sketch3d::try_dispatch_sketch3d(doc, method, json) {
        return reply;
    }
    if let Some(reply) = crate::features::wire_model_states::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = crate::features::wire_design_views::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = crate::features::wire_lifecycle::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = crate::features::wire_freeform::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = wire_body_queries::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = wire_brep_ext::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    if let Some(reply) = wire_analysis_surface::try_dispatch(doc, eval, method, json) {
        return reply;
    }
    match method {
        METHOD_BODY_LIST => handle_body_list(doc, eval),
        METHOD_WORK_SURFACES_LIST => handle_work_surfaces_list(doc, eval),
        METHOD_MODEL_REFERENCE_KEYS => handle_reference_keys(doc, eval),
        METHOD_SKETCH_PROJECT_CUT_EDGES => wire_cut_edges::project_cut_edges(doc, eval, json),
        other => Err(wire_err("part wire method", format!("unknown {other:?}"))),
    }
}

fn try_dispatch_surfacing_family(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    crate::features::wire_surfacing::try_dispatch_surfacing(doc, eval, method, json)
        .or_else(|| {
            crate::features::wire_surfacing_inspect::try_dispatch_inspect(doc, eval, method, json)
        })
        .or_else(|| {
            crate::features::wire_surfacing_locators::try_dispatch_locators(doc, eval, method, json)
        })
        .or_else(|| crate::features::wire_surfacing_studio::try_dispatch_studio(doc, method, json))
}

/// Parse `features.add` for `kind = "nonParametricBaseFeature"`.
pub(crate) fn wire_add_non_parametric(
    doc: &PartDocument,
    eval: &PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let input: NonParametricBaseFeature = serde_json::from_value(p.clone())
        .map_err(|e| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, e))?;
    let body_def = resolve_npb_body(&input, eval)?;
    let out_opt = (!input.output_type.trim().is_empty()).then_some(input.output_type.as_str());
    let out_type = parse_output_type(out_opt, body_def.solid)?;
    let def = NonParametricBaseDefinition::new(body_def, out_type)
        .map_err(|e| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, e))?;
    let name = npb_feature_name(doc, input.name);
    Ok((
        name,
        PartFeatureDefinition::NonParametricBase(Box::new(def)),
    ))
}

fn npb_feature_name(doc: &PartDocument, raw: String) -> String {
    if raw.trim().is_empty() {
        format!("Base{}", doc.features().features().len() + 1)
    } else {
        raw
    }
}

/// Parse `features.add` for `kind = "stitch"`.
pub(crate) fn wire_add_stitch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let input: Stitch = serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_STITCH, e))?;
    let surfaces = resolve_stitch_surfaces(doc, eval, extract_explicit_stitch_surfaces(p))?;
    let recipe = build_stitch_recipe(surfaces, &input, p)?;
    let def = StitchDefinition::from_recipe(recipe).map_err(|e| wire_err(KIND_STITCH, e))?;
    let name = format!("Stitch Surface{}", doc.features().features().len() + 1);
    Ok((name, PartFeatureDefinition::Stitch(Box::new(def))))
}

fn build_stitch_recipe(
    surfaces: Vec<Vec<u8>>,
    input: &Stitch,
    raw: &Value,
) -> Result<StitchRecipe, DomainError> {
    let tol_opt = (!input.tolerance.trim().is_empty()).then_some(input.tolerance.as_str());
    let maintain = raw.get("maintainAsSurface").is_none() || input.maintain_as_surface;
    Ok(StitchRecipe {
        version: 1,
        surfaces,
        maintain_as_surface: maintain,
        maximum_tolerance_mm: parse_tolerance_mm(tol_opt)?,
        show_edge_conditions: false,
        show_near_tangent: false,
    })
}

fn try_dispatch_brep(
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_BREP_LIST => handle_brep_list(eval),
        METHOD_BREP_CREATE_PRIMITIVE => handle_brep_primitive(eval, json),
        METHOD_BREP_CREATE_FROM_DEFINITION => handle_brep_from_def(eval, json),
        METHOD_BREP_DESCRIBE => handle_brep_describe(eval, json),
        METHOD_BREP_DELETE => handle_brep_delete(eval, method, json),
        _ => return None,
    })
}

fn handle_brep_list(eval: &PartEvaluationService) -> Result<String, DomainError> {
    let handles = eval.transient_brep().list_handles();
    encode_json(&BrepListResult {
        handles: (!handles.is_empty()).then_some(handles),
    })
}

fn handle_brep_primitive(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CreatePrimitiveArgs = decode_json(METHOD_BREP_CREATE_PRIMITIVE, json)?;
    let res = eval
        .transient_brep_mut()
        .create_primitive(&args)
        .map_err(|e| wire_err(METHOD_BREP_CREATE_PRIMITIVE, e))?;
    encode_json(&res)
}

fn handle_brep_describe(eval: &PartEvaluationService, json: &str) -> Result<String, DomainError> {
    let args: BrepHandleArgs = decode_json(METHOD_BREP_DESCRIBE, json)?;
    let res = eval
        .transient_brep()
        .describe(args.handle)
        .map_err(|e| wire_err(METHOD_BREP_DESCRIBE, e))?;
    encode_json(&res)
}

fn handle_brep_delete(
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepHandleArgs = decode_json(method, json)?;
    eval.transient_brep_mut()
        .delete(args.handle)
        .map_err(|e| wire_err(method, e))?;
    encode_json(&oblikovati_api::wire::OKResult { ok: true })
}

fn handle_brep_from_def(
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BrepCreateFromDefinitionArgs = decode_json(METHOD_BREP_CREATE_FROM_DEFINITION, json)?;
    let model = BrepBodyModel::from(&args.definition);
    let res = eval
        .transient_brep_mut()
        .create_from_model_definition(&model)
        .map_err(|e| wire_err(METHOD_BREP_CREATE_FROM_DEFINITION, e))?;
    encode_json(&res)
}

fn handle_body_list(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let bodies: Result<Vec<BodyInfo>, DomainError> = evaluated
        .evaluation()
        .ordered_body_slots()
        .enumerate()
        .map(|(index, ((fid, _), solid))| build_body_info(doc, index, fid, solid, &evaluated))
        .collect();
    encode_json(&BodyListResult {
        bodies: Some(bodies?),
    })
}

pub(super) fn body_key_and_topo<'a>(
    solid: &'a NamedSolid,
    evaluated: &'a EvaluatedPart,
    ctx: &'static str,
) -> Result<(&'a [u8], crate::kernel::TopologySummary), DomainError> {
    let key = solid
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(ctx, e))?;
    let topo = solid
        .topology_summary(evaluated.scope(), evaluated.document_guid(), key)
        .map_err(|e| wire_err(ctx, e))?;
    Ok((key, topo))
}

pub(super) fn build_body_info(
    doc: &PartDocument,
    index: usize,
    feature_id: crate::feature::FeatureId,
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
) -> Result<BodyInfo, DomainError> {
    let (raw_key, topo) = body_key_and_topo(solid, evaluated, METHOD_BODY_LIST)?;
    let key = hex_key(raw_key);
    let name = doc
        .body_name(&key)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Body{}", feature_id.0));
    let visible = doc.work_surface_visible(&key);
    Ok(BodyInfo {
        index: index as i64,
        name,
        solid: topo.solid,
        visible,
        shells: topo.shells as i64,
        faces: topo.faces as i64,
        edges: topo.edges as i64,
        vertices: topo.vertices as i64,
        key,
        ..BodyInfo::default()
    })
}

fn handle_work_surfaces_list(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let surfaces = work_surfaces_snapshot(doc, eval)?;
    encode_json(&ListWorkSurfacesResult {
        surfaces: Some(surfaces),
    })
}

pub(super) fn work_surfaces_snapshot(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<WorkSurfaceInfo>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let mut surfaces = Vec::new();
    for (index, ((fid, _), solid)) in evaluated.evaluation().ordered_body_slots().enumerate() {
        let (raw_key, topo) = body_key_and_topo(solid, &evaluated, METHOD_WORK_SURFACES_LIST)?;
        if !topo.solid {
            surfaces.push(work_surface_info(doc, index as i64, fid, raw_key));
        }
    }
    Ok(surfaces)
}

fn work_surface_info(
    doc: &PartDocument,
    index: i64,
    fid: crate::feature::FeatureId,
    raw_key: &[u8],
) -> WorkSurfaceInfo {
    let key = hex_key(raw_key);
    let name = doc
        .body_name(&key)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Srf{}", fid.0));
    WorkSurfaceInfo {
        index,
        name,
        visible: doc.work_surface_visible(&key),
        ref_: key,
        bodies: 1,
        ..WorkSurfaceInfo::default()
    }
}

fn handle_reference_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<String, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let bodies: Vec<BodyTopology> = evaluated
        .evaluation()
        .ordered_body_slots()
        .map(|(_, solid)| build_body_topology(solid, &evaluated))
        .collect();
    encode_json(&ReferenceKeysResult {
        bodies: Some(bodies),
    })
}

fn build_body_topology(solid: &NamedSolid, evaluated: &EvaluatedPart) -> BodyTopology {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    let faces = to_topo_refs(solid.face_reference_keys(scope, guid).unwrap_or_default());
    let edges = to_topo_refs(solid.edge_reference_keys(scope, guid).unwrap_or_default());
    BodyTopology {
        faces: Some(faces),
        edges: Some(edges),
        ..BodyTopology::default()
    }
}

fn to_topo_refs(keys: Vec<Vec<u8>>) -> Vec<TopologyRef> {
    keys.iter()
        .map(|k| TopologyRef {
            key: hex_key(k),
            ..TopologyRef::default()
        })
        .collect()
}

fn resolve_npb_body(
    input: &NonParametricBaseFeature,
    eval: &PartEvaluationService,
) -> Result<BrepBodyModel, DomainError> {
    if input.body_handle > 0 {
        let handle = i64::try_from(input.body_handle)
            .map_err(|e| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, e))?;
        return eval
            .transient_brep()
            .definition_for_handle(handle)
            .cloned()
            .map_err(|e| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, e));
    }
    let def = input
        .definition
        .as_deref()
        .ok_or_else(|| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, "bodyHandle or definition"))?;
    Ok(BrepBodyModel::from(def))
}

fn parse_output_type(
    raw: Option<&str>,
    solid: bool,
) -> Result<NonParametricBaseOutputType, DomainError> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(text) => NonParametricBaseOutputType::parse(text)
            .map_err(|e| wire_err(KIND_NON_PARAMETRIC_BASE_FEATURE, e)),
        None => Ok(NonParametricBaseOutputType::default_for_solid(solid)),
    }
}

fn extract_explicit_stitch_surfaces(p: &Value) -> Option<Vec<String>> {
    p.get("surfaces")?
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .filter(|list| !list.is_empty())
}

fn resolve_stitch_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    explicit: Option<Vec<String>>,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if let Some(hex_keys) = explicit.filter(|list| !list.is_empty()) {
        return hex_keys.iter().map(|k| decode_hex_key(k)).collect();
    }
    let evaluated = eval.evaluate(doc)?;
    let mut keys = Vec::new();
    for (_, solid) in evaluated.evaluation().ordered_body_slots() {
        if let Ok((raw_key, topo)) = body_key_and_topo(solid, &evaluated, KIND_STITCH)
            && !topo.solid
        {
            keys.push(raw_key.to_vec());
        }
    }
    Ok(keys)
}

pub(super) fn decode_hex_key(raw: &str) -> Result<Vec<u8>, DomainError> {
    let trimmed = raw.trim();
    if !trimmed.len().is_multiple_of(2) {
        return Err(wire_err("reference key", "even-length hex string"));
    }
    (0..trimmed.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&trimmed[i..i + 2], 16).map_err(|e| wire_err("reference key hex", e))
        })
        .collect()
}

pub(super) fn parse_tolerance_mm(raw: Option<&str>) -> Result<f64, DomainError> {
    let Some(text) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(0.1);
    };
    let mut parts = text.split_whitespace();
    let num = parts
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v > 0.0)
        .ok_or_else(|| wire_err("stitch tolerance", "positive finite number"))?;
    let unit = parts.next().unwrap_or("mm").to_ascii_lowercase();
    Ok(match unit.as_str() {
        "cm" => num * 10.0,
        "m" => num * 1000.0,
        "in" => num * 25.4,
        _ => num,
    })
}

pub(super) fn decode_json<T: for<'de> Deserialize<'de>>(
    subject: &str,
    raw: &str,
) -> Result<T, DomainError> {
    serde_json::from_str(raw).map_err(|e| wire_err(subject, e))
}

pub(super) fn encode_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| wire_err("wire encode", e))
}
