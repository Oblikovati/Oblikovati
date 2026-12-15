// SPDX-License-Identifier: GPL-2.0-only
//! Sketch formatting, custom line types, glyph visibility, inference preferences, and reference keys.

use super::{
    decode_wire_arguments, encode_wire_reply, ok_reply,
    sketch::{active_part, active_part_id, resolve_sketch_id, sketch_err},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    types::{SketchFormatModes, SketchInferenceScope},
    wire::*,
};
use oblikovati_foundation::Document;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchSettingsService};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(super) struct LoadedLineType {
    pub(super) line_type_name: String,
    pub(super) full_file_name: String,
    pub(super) pattern: Vec<f64>,
}

#[derive(Clone, Debug)]
pub(super) struct PendingSketchMove {
    pub(super) doc_id: u64,
    pub(super) sketch: DocumentSketchId,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) vector: [f64; 2],
}

/// Host-side transient sketch edit/format state owned by `HostExtState`.
#[derive(Clone, Debug, Default)]
pub(crate) struct SketchHostState {
    pub(super) editing: Option<(u64, DocumentSketchId)>,
    pub(super) format_modes: SketchFormatModes,
    pub(super) line_types: BTreeMap<(u64, u64), LoadedLineType>,
    pub(super) inference_scopes: BTreeMap<(u64, u64), (SketchInferenceScope, Vec<u64>)>,
    pub(super) move_plans: BTreeMap<String, PendingSketchMove>,
    pub(super) next_token: u64,
}

pub(super) const METHODS: &[&str] = &[
    METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_SKETCH_SET_FORMAT_MODES,
    METHOD_SKETCH_GET_ENTITY_FORMAT,
    METHOD_SKETCH_SET_ENTITY_FORMAT,
    METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_GET_INFERENCE_OPTIONS,
    METHOD_SKETCH_SET_INFERENCE_OPTIONS,
    METHOD_SKETCH_GET_INFERENCE_SCOPE,
    METHOD_SKETCH_SET_INFERENCE_SCOPE,
    METHOD_SKETCH_REFERENCE_KEY,
    METHOD_SKETCH_RESOLVE_REFERENCE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_GET_FORMAT_MODES => encode_wire_reply(&SketchFormatModesView {
            modes: ws.host_ext.sketch.format_modes.clone(),
        }),
        METHOD_SKETCH_SET_FORMAT_MODES => set_format_modes(ws, request),
        METHOD_SKETCH_GET_ENTITY_FORMAT => get_entity_format(ws, request),
        METHOD_SKETCH_SET_ENTITY_FORMAT => set_entity_format(ws, request),
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE => get_custom_line_type(ws, request),
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE => set_custom_line_type(ws, request),
        METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY => get_glyph_visibility(ws, request),
        METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY => set_one_glyph(ws, request),
        METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY => set_all_glyphs(ws, request),
        METHOD_SKETCH_GET_INFERENCE_OPTIONS => get_inference_options(ws),
        METHOD_SKETCH_SET_INFERENCE_OPTIONS => set_inference_options(ws, request),
        METHOD_SKETCH_GET_INFERENCE_SCOPE => get_inference_scope(ws, request),
        METHOD_SKETCH_SET_INFERENCE_SCOPE => set_inference_scope(ws, request),
        METHOD_SKETCH_REFERENCE_KEY => reference_key(ws, request),
        METHOD_SKETCH_RESOLVE_REFERENCE => resolve_reference(ws, request),
        _ => return None,
    })
}

fn set_format_modes(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchFormatModesView =
        decode_wire_arguments(METHOD_SKETCH_SET_FORMAT_MODES, request)?;
    ws.host_ext.sketch.format_modes = args.modes.clone();
    encode_wire_reply(&args)
}

fn active_edit_sketch(ws: &WorkspaceState) -> Result<(u64, DocumentSketchId), Error> {
    let doc = active_part(ws)?;
    let doc_id = doc.base().id().raw();
    if let Some((d, s)) = ws.host_ext.sketch.editing
        && d == doc_id
    {
        return Ok((d, s));
    }
    doc.sketches()
        .sketches()
        .last()
        .map(|s| (doc_id, s.id()))
        .ok_or_else(|| Error("sketch entity format: expected an active sketch".into()))
}

fn get_entity_format(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchEntityFormatArgs =
        decode_wire_arguments(METHOD_SKETCH_GET_ENTITY_FORMAT, request)?;
    let (_, sk_id) = active_edit_sketch(ws)?;
    let geom = active_part(ws)?
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry();
    let fmt = geom
        .entity_format(SketchEntityId(args.entity_id))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&SketchEntityFormatView {
        entity_id: args.entity_id,
        has_format: fmt.is_some(),
        format: fmt.cloned().unwrap_or_default(),
    })
}

fn set_entity_format(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchEntityFormatArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_ENTITY_FORMAT, request)?;
    let (_, sk_id) = active_edit_sketch(ws)?;
    let id = active_part_id(ws)?;
    let (view, _) = ws
        .edit_part(id, "Set Sketch Entity Format", |doc| {
            doc.edit_sketches(|sketches, _, _| {
                sketches
                    .set_entity_format(sk_id, SketchEntityId(args.entity_id), args.format.clone())
                    .map_err(sketch_err)
            })?;
            let geom = doc.sketches().get(sk_id).map_err(sketch_err)?.geometry();
            let fmt = geom
                .entity_format(SketchEntityId(args.entity_id))
                .map_err(sketch_err)?;
            Ok(SketchEntityFormatView {
                entity_id: args.entity_id,
                has_format: fmt.is_some(),
                format: fmt.cloned().unwrap_or_default(),
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&view)
}

fn get_custom_line_type(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let key = (doc.base().id().raw(), sk_id.0);
    let reply = match ws.host_ext.sketch.line_types.get(&key) {
        Some(loaded) => SketchCustomLineTypeResult {
            loaded: true,
            line_type_name: loaded.line_type_name.clone(),
            full_file_name: loaded.full_file_name.clone(),
            pattern: Some(loaded.pattern.clone()),
        },
        None => SketchCustomLineTypeResult::default(),
    };
    encode_wire_reply(&reply)
}

fn set_custom_line_type(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchCustomLineTypeArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let key = (doc.base().id().raw(), sk_id.0);
    if args.line_type_name.trim().is_empty() {
        return Err(Error(
            "sketch.setCustomLineType: lineTypeName is empty".into(),
        ));
    }
    if let Some(existing) = ws.host_ext.sketch.line_types.get(&key)
        && !args.replace_existing
        && existing.line_type_name == args.line_type_name
    {
        return Err(Error(format!(
            "sketch.setCustomLineType: {:?} already loaded",
            args.line_type_name
        )));
    }
    let src = std::fs::read_to_string(&args.full_file_name).map_err(|e| {
        Error(format!(
            "sketch.setCustomLineType: reading {:?}: {e}",
            args.full_file_name
        ))
    })?;
    let defs = parse_lin_file(&src)?;
    let (name, pattern) = defs
        .into_iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(&args.line_type_name))
        .ok_or_else(|| {
            Error(format!(
                "sketch.setCustomLineType: {:?} not found",
                args.line_type_name
            ))
        })?;
    let loaded = LoadedLineType {
        line_type_name: name.clone(),
        full_file_name: args.full_file_name.clone(),
        pattern: pattern.clone(),
    };
    ws.host_ext.sketch.line_types.insert(key, loaded);
    encode_wire_reply(&SketchCustomLineTypeResult {
        loaded: true,
        line_type_name: name,
        full_file_name: args.full_file_name,
        pattern: Some(pattern),
    })
}

fn parse_lin_file(src: &str) -> Result<Vec<(String, Vec<f64>)>, Error> {
    let mut defs = Vec::new();
    let mut pending: Option<String> = None;
    for raw in src.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('*') {
            let name = rest.split(',').next().unwrap_or("").trim();
            if !name.is_empty() {
                pending = Some(name.to_owned());
            }
        } else if let Some(name) = pending.take() {
            let nums: Vec<f64> = line
                .split(',')
                .skip(1)
                .filter_map(|t| t.trim().parse::<f64>().ok())
                .collect();
            defs.push((name, nums));
        }
    }
    if defs.is_empty() {
        return Err(Error(
            "sketch.setCustomLineType: no linetype definitions found".into(),
        ));
    }
    Ok(defs)
}

fn get_glyph_visibility(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ConstraintGlyphsVisibilityArgs =
        decode_wire_arguments(METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let sk = doc
        .sketches()
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?;
    let mut rel_ids: Vec<u64> = sk
        .geometry()
        .geometric_constraints()
        .map(|c| c.id.0)
        .collect();
    rel_ids.sort_unstable();
    encode_wire_reply(&ConstraintGlyphsVisibilityResult {
        shown: sk.constraints_shown(),
        relation_i_ds: Some(rel_ids),
        hidden_i_ds: Some(
            sk.hidden_constraint_glyphs()
                .iter()
                .map(|id| id.0)
                .collect(),
        ),
    })
}

fn set_one_glyph(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ConstraintGlyphVisibilityArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Set Constraint Glyph Visibility", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .set_constraint_glyph_visible(
                    sk_id,
                    oblikovati_foundation::SketchConstraintId(args.constraint_id),
                    args.visible,
                )
                .map_err(sketch_err)
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn set_all_glyphs(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AllConstraintGlyphsVisibilityArgs =
        decode_wire_arguments(METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY, request)?;
    let id = active_part_id(ws)?;
    ws.edit_part(id, "Set All Constraint Glyphs Visibility", |doc| {
        let sk_id = resolve_sketch_id(doc, args.sketch_index)?;
        doc.edit_sketches(|sketches, _, _| {
            sketches
                .set_constraints_shown(sk_id, args.visible)
                .map_err(sketch_err)
        })
    })
    .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn get_inference_options(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let view = SketchSettingsService::inference_options_view(doc.sketch_settings());
    encode_wire_reply(&view)
}

fn set_inference_options(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: InferenceOptionsView =
        decode_wire_arguments(METHOD_SKETCH_SET_INFERENCE_OPTIONS, request)?;
    let id = active_part_id(ws)?;
    let (view, _) = ws
        .edit_part(id, "Set Inference Options", |doc| {
            let next = SketchSettingsService::with_inference_options(doc.sketch_settings(), &args)
                .map_err(sketch_err)?;
            doc.set_sketch_settings(next);
            Ok(SketchSettingsService::inference_options_view(
                doc.sketch_settings(),
            ))
        })
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&view)
}

fn get_inference_scope(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchInferenceScopeArgs =
        decode_wire_arguments(METHOD_SKETCH_GET_INFERENCE_SCOPE, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let key = (doc.base().id().raw(), sk_id.0);
    let (scope, entities) = ws
        .host_ext
        .sketch
        .inference_scopes
        .get(&key)
        .cloned()
        .unwrap_or_default();
    encode_wire_reply(&SketchInferenceScopeView {
        sketch_index: args.sketch_index,
        scope,
        entities: Some(entities),
    })
}

fn set_inference_scope(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchInferenceScopeView =
        decode_wire_arguments(METHOD_SKETCH_SET_INFERENCE_SCOPE, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let key = (doc.base().id().raw(), sk_id.0);
    let entities = args.entities.clone().unwrap_or_default();
    ws.host_ext
        .sketch
        .inference_scopes
        .insert(key, (args.scope.clone(), entities.clone()));
    encode_wire_reply(&SketchInferenceScopeView {
        sketch_index: args.sketch_index,
        scope: args.scope,
        entities: Some(entities),
    })
}

fn reference_key(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_wire_arguments(METHOD_SKETCH_REFERENCE_KEY, request)?;
    let doc = active_part(ws)?;
    let sk_id = resolve_sketch_id(doc, args.sketch_index).map_err(|e| Error(e.to_string()))?;
    let key = format!("sketch:{}:{}", doc.guid(), sk_id.0);
    encode_wire_reply(&SketchReferenceKeyResult { reference_key: key })
}

fn resolve_reference(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ResolveSketchReferenceArgs =
        decode_wire_arguments(METHOD_SKETCH_RESOLVE_REFERENCE, request)?;
    let doc = active_part(ws)?;
    let prefix = format!("sketch:{}:", doc.guid());
    let Some(rest) = args.reference_key.strip_prefix(&prefix) else {
        return encode_wire_reply(&ResolveSketchReferenceResult::default());
    };
    let mut parts = rest.split(':');
    let Ok(raw_sk) = parts.next().unwrap_or("").parse::<u64>() else {
        return encode_wire_reply(&ResolveSketchReferenceResult::default());
    };
    let Some(sk) = doc
        .sketches()
        .sketches()
        .iter()
        .find(|s| s.id().0 == raw_sk)
    else {
        return encode_wire_reply(&ResolveSketchReferenceResult::default());
    };
    let entity_id = parts
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    encode_wire_reply(&ResolveSketchReferenceResult {
        found: true,
        kind: if entity_id != 0 {
            "sketchEntity"
        } else {
            "sketch"
        }
        .into(),
        sketch_index: sk.id().0 as i64,
        entity_id,
    })
}
