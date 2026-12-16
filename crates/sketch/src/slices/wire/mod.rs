// SPDX-License-Identifier: GPL-2.0-only
//! Complete 2D sketch wire dispatch for all 54 extended `METHOD_SKETCH_*` endpoints.

mod blocks;
mod constraints_dims;
mod format_settings;
mod geometry_ops;
mod lifecycle;
mod text_media;

use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch},
    settings::SketchSettingsService,
    sketch::SketchEntityId,
};
use oblikovati_api::{
    Error,
    types::{
        INFERENCE_SCOPE_ALL_GEOMETRY, SketchFormatModes, SketchInferenceScope, SketchSettings,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentGuid, RecipeIdAllocator, UnitsOfMeasure};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

/// All 54 extended 2D sketch wire methods dispatched by [`dispatch_extra_wire`].
pub const EXTRA_WIRE_METHODS: &[&str] = &[
    METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY,
    METHOD_SKETCH_ADD_BLOCK_INSTANCE,
    METHOD_SKETCH_ADD_FILL_REGION,
    METHOD_SKETCH_ADD_IMAGE,
    METHOD_SKETCH_ADD_PATTERN,
    METHOD_SKETCH_ADD_TEXT,
    METHOD_SKETCH_AUTO_DIMENSION,
    METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    METHOD_SKETCH_BLOCK_DEFINITION_DELETE,
    METHOD_SKETCH_BLOCK_DEFINITION_LIST,
    METHOD_SKETCH_CONSTRAINTS,
    METHOD_SKETCH_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_COPY_TO,
    METHOD_SKETCH_DELETE,
    METHOD_SKETCH_DELETE_CONSTRAINT,
    METHOD_SKETCH_DELETE_DIMENSION,
    METHOD_SKETCH_DEPENDENTS,
    METHOD_SKETCH_DRIVE_DIMENSION,
    METHOD_SKETCH_EDIT,
    METHOD_SKETCH_EDIT_TEXT,
    METHOD_SKETCH_EXIT_EDIT,
    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
    METHOD_SKETCH_GET,
    METHOD_SKETCH_GET_COORDINATE_FRAME,
    METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_GET_ENTITY_FORMAT,
    METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_SKETCH_GET_INFERENCE_OPTIONS,
    METHOD_SKETCH_GET_INFERENCE_SCOPE,
    METHOD_SKETCH_GET_TEXT,
    METHOD_SKETCH_LIST,
    METHOD_SKETCH_LIST_BLOCK_INSTANCES,
    METHOD_SKETCH_MOVE_DIMENSION,
    METHOD_SKETCH_OFFSET,
    METHOD_SKETCH_PREVIEW_COORDINATE_FRAME,
    METHOD_SKETCH_PROFILES,
    METHOD_SKETCH_PROJECT,
    METHOD_SKETCH_PROJECT_SILHOUETTE,
    METHOD_SKETCH_REFERENCE_KEY,
    METHOD_SKETCH_REGION_PROPERTIES,
    METHOD_SKETCH_RESOLVE_REFERENCE,
    METHOD_SKETCH_SET_ALL_CONSTRAINT_GLYPHS_VISIBILITY,
    METHOD_SKETCH_SET_BLOCK_DEFINITION_COLOR,
    METHOD_SKETCH_SET_BLOCK_INSTANCE_COLOR,
    METHOD_SKETCH_SET_CONSTRAINT_GLYPH_VISIBILITY,
    METHOD_SKETCH_SET_COORDINATE_FRAME,
    METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
    METHOD_SKETCH_SET_ENTITY_FORMAT,
    METHOD_SKETCH_SET_FORMAT_MODES,
    METHOD_SKETCH_SET_INFERENCE_OPTIONS,
    METHOD_SKETCH_SET_INFERENCE_SCOPE,
    METHOD_SKETCH_SET_PROPERTY,
    METHOD_SKETCH_SET_SPLINE_HANDLE,
    METHOD_SKETCH_SET_TEXT_FONT,
    METHOD_SKETCH_SOLVE,
];

/// Persistent per-workspace 2D sketch wire session metadata.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct SketchWireSession {
    pub(super) editing_sketch: Option<u64>,
    pub(super) settings: SketchSettings,
    pub(super) format_modes: SketchFormatModes,
    pub(super) inference_scopes: BTreeMap<u64, (SketchInferenceScope, Vec<u64>)>,
    pub(super) custom_line_types: BTreeMap<u64, CustomLineTypeRecord>,
    pub(super) text_fonts: BTreeMap<(u64, u64), (String, String)>,
    pub(super) fill_regions: BTreeMap<u64, Vec<FillRegionRecord>>,
    pub(super) shared_sketches: BTreeSet<u64>,
    pub(super) deferred_sketches: BTreeSet<u64>,
    pub(super) frame_generations: BTreeMap<u64, u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct CustomLineTypeRecord {
    pub(super) full_file_name: String,
    pub(super) line_type_name: String,
    pub(super) pattern: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct FillRegionRecord {
    pub(super) entity_id: u64,
    pub(super) seed: [f64; 2],
    pub(super) style: String,
}

impl Default for SketchWireSession {
    fn default() -> Self {
        Self {
            editing_sketch: None,
            settings: SketchSettingsService::default_settings(),
            format_modes: SketchFormatModes::default(),
            inference_scopes: BTreeMap::new(),
            custom_line_types: BTreeMap::new(),
            text_fonts: BTreeMap::new(),
            fill_regions: BTreeMap::new(),
            shared_sketches: BTreeSet::new(),
            deferred_sketches: BTreeSet::new(),
            frame_generations: BTreeMap::new(),
        }
    }
}

/// Mutable execution context for extended 2D sketch wire endpoints.
pub(super) struct SketchWireContext<'a> {
    pub(super) sketches: &'a mut DocumentSketches,
    pub(super) allocator: &'a mut RecipeIdAllocator,
    pub(super) guid: DocumentGuid,
    pub(super) units: UnitsOfMeasure,
    pub(super) session: &'a mut SketchWireSession,
}

/// Dispatch any of the 54 extended 2D sketch wire methods.
pub(super) fn dispatch_extra_wire(
    sketches: &mut DocumentSketches,
    allocator: &mut RecipeIdAllocator,
    guid: DocumentGuid,
    units: UnitsOfMeasure,
    session_state: &mut serde_json::Value,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if !EXTRA_WIRE_METHODS.contains(&method) {
        return None;
    }
    let mut session = load_session(session_state);
    let mut ctx = SketchWireContext {
        sketches,
        allocator,
        guid,
        units,
        session: &mut session,
    };
    let result = route_extra_wire(&mut ctx, method, request);
    if result.is_ok() {
        save_session(session_state, &session);
    }
    Some(result)
}

fn route_extra_wire(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    if let Some(res) = lifecycle::try_dispatch(ctx, method, request) {
        return res;
    }
    if let Some(res) = constraints_dims::try_dispatch(ctx, method, request) {
        return res;
    }
    if let Some(res) = blocks::try_dispatch(ctx, method, request) {
        return res;
    }
    if let Some(res) = text_media::try_dispatch(ctx, method, request) {
        return res;
    }
    if let Some(res) = format_settings::try_dispatch(ctx, method, request) {
        return res;
    }
    geometry_ops::dispatch(ctx, method, request)
}

fn load_session(value: &serde_json::Value) -> SketchWireSession {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

fn save_session(target: &mut serde_json::Value, session: &SketchWireSession) {
    if let Ok(encoded) = serde_json::to_value(session) {
        *target = encoded;
    }
}

pub(super) fn decode_args<T: DeserializeOwned + Default>(
    method: &str,
    request: &[u8],
) -> Result<T, Error> {
    if request.is_empty() {
        return Ok(T::default());
    }
    let value: serde_json::Value = serde_json::from_slice(request)
        .map_err(|e| Error(format!("method {method:?}: expected JSON object: {e}")))?;
    if value.is_null() {
        return Ok(T::default());
    }
    serde_json::from_value(value)
        .map_err(|e| Error(format!("method {method:?}: invalid arguments: {e}")))
}

pub(super) fn encode_reply<T: Serialize>(reply: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(reply).map_err(|e| Error(format!("sketch wire reply encoding failed: {e}")))
}

pub(super) fn ok_reply() -> Result<Vec<u8>, Error> {
    encode_reply(&OKResult { ok: true })
}

pub(super) fn resolve_sketch_id(
    sketches: &DocumentSketches,
    index: i64,
) -> Result<DocumentSketchId, Error> {
    if index <= 0 {
        return Err(Error(format!("sketchIndex {index}: expected positive id")));
    }
    let id = DocumentSketchId(index as u64);
    sketches
        .get(id)
        .map(|_| id)
        .map_err(|e| Error(format!("sketch {index}: {e}")))
}

pub(super) fn get_sketch(sketches: &DocumentSketches, index: i64) -> Result<&PlacedSketch, Error> {
    let id = resolve_sketch_id(sketches, index)?;
    sketches
        .get(id)
        .map_err(|e| Error(format!("sketch {index}: {e}")))
}

pub(super) fn alloc_entity(allocator: &mut RecipeIdAllocator) -> Result<SketchEntityId, Error> {
    allocator
        .allocate()
        .map(SketchEntityId)
        .map_err(|e| Error(format!("allocate entity id: {e}")))
}

pub(super) fn parse_length_cm(
    raw: &str,
    units: &UnitsOfMeasure,
    fallback: f64,
) -> Result<f64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(fallback);
    }
    if let Ok(value) = trimmed.parse::<f64>() {
        return Ok(units
            .from_preferred(value, oblikovati_foundation::Dimension::Length)
            .value);
    }
    parse_unit_bearing_length_cm(trimmed)
}

fn parse_unit_bearing_length_cm(trimmed: &str) -> Result<f64, Error> {
    let (num, scale) = if let Some(v) = trimmed.strip_suffix("mm") {
        (v, 0.1)
    } else if let Some(v) = trimmed.strip_suffix("cm") {
        (v, 1.0)
    } else if let Some(v) = trimmed.strip_suffix("in") {
        (v, 2.54)
    } else if let Some(v) = trimmed.strip_suffix('m') {
        (v, 100.0)
    } else {
        (trimmed, 1.0)
    };
    let parsed: f64 = num
        .trim()
        .parse()
        .map_err(|e| Error(format!("length {trimmed:?}: {e}")))?;
    Ok(parsed * scale)
}

pub(super) fn parse_angle_rad(raw: &str, fallback: f64) -> Result<f64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(fallback);
    }
    if let Some(deg) = trimmed.strip_suffix("deg") {
        let v: f64 = deg
            .trim()
            .parse()
            .map_err(|e| Error(format!("angle {raw:?}: {e}")))?;
        return Ok(v.to_radians());
    }
    let clean = trimmed.strip_suffix("rad").unwrap_or(trimmed).trim();
    clean
        .parse::<f64>()
        .map_err(|e| Error(format!("angle {raw:?}: {e}")))
}

pub(super) fn default_inference_scope() -> SketchInferenceScope {
    INFERENCE_SCOPE_ALL_GEOMETRY
}
