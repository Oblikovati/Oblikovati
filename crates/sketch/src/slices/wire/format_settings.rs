// SPDX-License-Identifier: GPL-2.0-only
//! Sketch entity format, format modes, custom line type, and inference settings wire handlers.

use super::{
    CustomLineTypeRecord, SketchWireContext, decode_args, default_inference_scope, encode_reply,
    resolve_sketch_id,
};
use crate::{settings::SketchSettingsService, sketch::SketchEntityId};
use oblikovati_api::{Error, types::SketchEntityFormat, wire::*};

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_GET_ENTITY_FORMAT => get_entity_format(ctx, request),
        METHOD_SKETCH_SET_ENTITY_FORMAT => set_entity_format(ctx, request),
        METHOD_SKETCH_GET_FORMAT_MODES => get_format_modes(ctx),
        METHOD_SKETCH_SET_FORMAT_MODES => set_format_modes(ctx, request),
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE => get_custom_line_type(ctx, request),
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE => set_custom_line_type(ctx, request),
        METHOD_SKETCH_GET_INFERENCE_OPTIONS => get_inference_options(ctx),
        METHOD_SKETCH_SET_INFERENCE_OPTIONS => set_inference_options(ctx, request),
        METHOD_SKETCH_GET_INFERENCE_SCOPE => get_inference_scope(ctx, request),
        METHOD_SKETCH_SET_INFERENCE_SCOPE => set_inference_scope(ctx, request),
        _ => return None,
    })
}

fn get_entity_format(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchEntityFormatArgs = decode_args(METHOD_SKETCH_GET_ENTITY_FORMAT, request)?;
    let entity = SketchEntityId(args.entity_id);
    let found = find_entity_format(ctx, entity);
    let (has_format, format) = match found {
        Some(fmt) => (true, fmt),
        None => (false, SketchEntityFormat::default()),
    };
    encode_reply(&SketchEntityFormatView {
        entity_id: args.entity_id,
        has_format,
        format,
    })
}

fn find_entity_format(
    ctx: &SketchWireContext<'_>,
    entity: SketchEntityId,
) -> Option<SketchEntityFormat> {
    for placed in ctx.sketches.sketches() {
        if let Ok(Some(fmt)) = placed.geometry().entity_format(entity) {
            return Some(fmt.clone());
        }
    }
    None
}

fn set_entity_format(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchEntityFormatArgs = decode_args(METHOD_SKETCH_SET_ENTITY_FORMAT, request)?;
    let entity = SketchEntityId(args.entity_id);
    let sk_id = find_sketch_owning_entity(ctx, entity).ok_or_else(|| {
        Error(format!(
            "entity {}: expected an entity id present in a sketch",
            args.entity_id
        ))
    })?;
    ctx.sketches
        .set_entity_format(sk_id, entity, args.format.clone())
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&SketchEntityFormatView {
        entity_id: args.entity_id,
        has_format: true,
        format: args.format,
    })
}

fn find_sketch_owning_entity(
    ctx: &SketchWireContext<'_>,
    entity: SketchEntityId,
) -> Option<crate::document_sketch::DocumentSketchId> {
    for placed in ctx.sketches.sketches() {
        if sketch_contains_entity(placed.geometry(), entity) {
            return Some(placed.id());
        }
    }
    None
}

fn sketch_contains_entity(geom: &crate::sketch::Sketch2D, id: SketchEntityId) -> bool {
    geom.points().iter().any(|p| p.id == id)
        || geom.lines().iter().any(|l| l.id == id)
        || geom.circles().iter().any(|c| c.id == id)
        || geom.arcs().iter().any(|a| a.id == id)
        || geom.splines().iter().any(|s| s.id() == id)
        || geom.ellipses().iter().any(|e| e.id() == id)
}

fn get_format_modes(ctx: &SketchWireContext<'_>) -> Result<Vec<u8>, Error> {
    encode_reply(&SketchFormatModesView {
        modes: ctx.session.format_modes.clone(),
    })
}

fn set_format_modes(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchFormatModesView = decode_args(METHOD_SKETCH_SET_FORMAT_MODES, request)?;
    ctx.session.format_modes = args.modes.clone();
    ctx.sketches
        .set_show_format(!args.modes.suppress_format_overrides);
    encode_reply(&SketchFormatModesView { modes: args.modes })
}

fn get_custom_line_type(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let reply = match ctx.session.custom_line_types.get(&sk_id.0) {
        Some(rec) => SketchCustomLineTypeResult {
            loaded: true,
            line_type_name: rec.line_type_name.clone(),
            full_file_name: rec.full_file_name.clone(),
            pattern: Some(rec.pattern.clone()),
        },
        None => SketchCustomLineTypeResult::default(),
    };
    encode_reply(&reply)
}

fn set_custom_line_type(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSketchCustomLineTypeArgs =
        decode_args(METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let name = require_linetype_name(&args.line_type_name)?;
    let pattern = resolve_line_type_pattern(args.full_file_name.trim(), name)?;
    store_custom_linetype(ctx, sk_id.0, name, &args.full_file_name, &pattern);
    encode_reply(&SketchCustomLineTypeResult {
        loaded: true,
        line_type_name: name.to_owned(),
        full_file_name: args.full_file_name,
        pattern: Some(pattern),
    })
}

fn require_linetype_name(raw: &str) -> Result<&str, Error> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(Error(format!(
            "lineTypeName {raw:?}: expected non-empty linetype name"
        )));
    }
    Ok(name)
}

fn store_custom_linetype(
    ctx: &mut SketchWireContext<'_>,
    sk_id: u64,
    name: &str,
    file: &str,
    pattern: &[f64],
) {
    ctx.session.custom_line_types.insert(
        sk_id,
        CustomLineTypeRecord {
            full_file_name: file.to_owned(),
            line_type_name: name.to_owned(),
            pattern: pattern.to_vec(),
        },
    );
}

fn resolve_line_type_pattern(file_path: &str, name: &str) -> Result<Vec<f64>, Error> {
    if !file_path.is_empty() && std::path::Path::new(file_path).is_file() {
        let raw = std::fs::read_to_string(file_path).map_err(|e| {
            Error(format!(
                "fullFileName {file_path:?}: failed to read .lin file: {e}"
            ))
        })?;
        if let Some(parsed) = parse_lin_pattern(&raw, name) {
            return Ok(parsed);
        }
    }
    Ok(standard_linetype_pattern(name))
}

fn parse_lin_pattern(content: &str, name: &str) -> Option<Vec<f64>> {
    let mut found_header = false;
    for line in content.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix('*') {
            let def_name = rest.split(',').next().unwrap_or("").trim();
            found_header = def_name.eq_ignore_ascii_case(name);
            continue;
        }
        if found_header && (line.starts_with("A,") || line.starts_with("a,")) {
            let nums: Vec<f64> = line[2..]
                .split(',')
                .filter_map(|tok| tok.trim().parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .collect();
            return (!nums.is_empty()).then_some(nums);
        }
    }
    None
}

fn standard_linetype_pattern(name: &str) -> Vec<f64> {
    match name.to_ascii_uppercase().as_str() {
        "CONTINUOUS" => vec![1.0],
        "CENTER" | "CENTER2" => vec![1.25, -0.25, 0.25, -0.25],
        "HIDDEN" | "HIDDEN2" => vec![0.25, -0.125],
        "PHANTOM" | "PHANTOM2" => vec![1.25, -0.25, 0.25, -0.25, 0.25, -0.25],
        "DOT" | "DOT2" => vec![0.0, -0.25],
        "DASHDOT" => vec![0.5, -0.25, 0.0, -0.25],
        _ => vec![0.5, -0.25],
    }
}

fn get_inference_options(ctx: &SketchWireContext<'_>) -> Result<Vec<u8>, Error> {
    let view = SketchSettingsService::inference_options_view(&ctx.session.settings);
    encode_reply(&view)
}

fn set_inference_options(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: InferenceOptionsView = decode_args(METHOD_SKETCH_SET_INFERENCE_OPTIONS, request)?;
    let updated = SketchSettingsService::with_inference_options(&ctx.session.settings, &args)
        .map_err(|e| Error(e.to_string()))?;
    ctx.session.settings = updated;
    let view = SketchSettingsService::inference_options_view(&ctx.session.settings);
    encode_reply(&view)
}

fn get_inference_scope(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchInferenceScopeArgs = decode_args(METHOD_SKETCH_GET_INFERENCE_SCOPE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let (scope, entities) = ctx
        .session
        .inference_scopes
        .get(&sk_id.0)
        .cloned()
        .unwrap_or_else(|| (default_inference_scope(), Vec::new()));
    encode_reply(&SketchInferenceScopeView {
        sketch_index: args.sketch_index,
        scope,
        entities: Some(entities),
    })
}

fn set_inference_scope(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchInferenceScopeView = decode_args(METHOD_SKETCH_SET_INFERENCE_SCOPE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let entities = args.entities.clone().unwrap_or_default();
    ctx.session
        .inference_scopes
        .insert(sk_id.0, (args.scope.clone(), entities.clone()));
    encode_reply(&SketchInferenceScopeView {
        sketch_index: args.sketch_index,
        scope: args.scope,
        entities: Some(entities),
    })
}
