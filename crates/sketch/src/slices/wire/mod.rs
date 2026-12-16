// SPDX-License-Identifier: GPL-2.0-only
//! Complete 2D sketch wire dispatch for all 60 extended 2D sketch & exchange endpoints.

mod blocks;
mod constraints_dims;
mod exchange;
mod format_settings;
mod frame_region;
mod geometry_ops;
mod lifecycle;
mod pattern_offset;
mod projection_conics;
mod projection_curves;
mod region_loops;
mod silhouette;
mod text_media;

use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch, SketchPlacement},
    settings::SketchSettingsService,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
use oblikovati_api::{
    Error,
    types::{
        INFERENCE_SCOPE_ALL_GEOMETRY, SketchFormatModes, SketchInferenceScope, SketchSettings,
    },
    wire::*,
};
use oblikovati_foundation::{Dimension, DocumentGuid, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterCollection;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

/// All 60 extended 2D sketch and AutoCAD exchange wire methods dispatched by [`dispatch_extra_wire`].
pub const EXTRA_WIRE_METHODS: &[&str] = &[
    METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
    METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
    METHOD_EXPORT_DXF,
    METHOD_IMPORT_DWG,
    METHOD_IMPORT_DXF,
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

/// Persistent, strongly typed per-document 2D sketch wire session state.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SketchWireSession {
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
    pub(super) coordinate_frames: BTreeMap<u64, StoredCoordinateFrame>,
    #[serde(skip)]
    transient: SketchWireTransient,
}

impl SketchWireSession {
    /// Load host parameter collection and downstream feature dependents before wire dispatch.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// let units = oblikovati_foundation::UnitsOfMeasure::default();
    /// session.set_host_state(oblikovati_parameters::ParameterCollection::new(units), Default::default());
    /// ```
    pub fn set_host_state(
        &mut self,
        parameters: ParameterCollection<u64>,
        feature_dependents: BTreeMap<u64, Vec<SketchDependent>>,
    ) {
        self.transient.host_parameters = Some(parameters);
        self.transient.host_feature_dependents = feature_dependents;
        self.transient.pending_expression_updates.clear();
        self.transient.pending_added_parameters.clear();
    }

    /// Drain parameter expression updates produced by `sketch.driveDimension`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(session.take_updated_expressions().is_empty());
    /// ```
    pub fn take_updated_expressions(&mut self) -> Vec<(u64, String)> {
        std::mem::take(&mut self.transient.pending_expression_updates)
    }

    /// Drain model parameters created by `sketch.autoDimension`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// assert!(session.take_added_parameters().is_empty());
    /// ```
    pub fn take_added_parameters(&mut self) -> Vec<(u64, String, String, Dimension)> {
        std::mem::take(&mut self.transient.pending_added_parameters)
    }

    /// Supply pre-resolved 3D B-Rep edge/face polylines for `sketch.project`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// session.set_host_brep_polylines(std::collections::BTreeMap::new());
    /// ```
    pub fn set_host_brep_polylines(&mut self, polylines: BTreeMap<String, Vec<Vec<[f64; 3]>>>) {
        self.transient.host_brep_polylines = polylines;
    }

    /// Supply evaluated 3D B-Rep face/body facet meshes for `sketch.projectSilhouette`.
    ///
    /// # Example
    /// ```no_run
    /// let mut session = oblikovati_sketch::SketchWireSession::default();
    /// session.set_host_silhouette_facets(Vec::new());
    /// ```
    pub fn set_host_silhouette_facets(&mut self, facets: Vec<(FacetSetResult, bool)>) {
        self.transient.host_silhouette_facets = facets;
    }
}

#[derive(Default, Clone, Debug)]
struct SketchWireTransient {
    host_parameters: Option<ParameterCollection<u64>>,
    host_feature_dependents: BTreeMap<u64, Vec<SketchDependent>>,
    host_brep_polylines: BTreeMap<String, Vec<Vec<[f64; 3]>>>,
    host_silhouette_facets: Vec<(FacetSetResult, bool)>,
    pending_expression_updates: Vec<(u64, String)>,
    pending_added_parameters: Vec<(u64, String, String, Dimension)>,
}

/// Stored authored coordinate frame for a 2D sketch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct StoredCoordinateFrame {
    pub(super) origin: [f64; 3],
    pub(super) x_axis: [f64; 3],
    pub(super) y_axis: [f64; 3],
    pub(super) normal: [f64; 3],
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
            coordinate_frames: BTreeMap::new(),
            transient: SketchWireTransient::default(),
        }
    }
}

pub(super) struct SketchWireHostContext {
    pub parameters: ParameterCollection<u64>,
    pub feature_dependents: BTreeMap<u64, Vec<SketchDependent>>,
    pub brep_polylines: BTreeMap<String, Vec<Vec<[f64; 3]>>>,
    pub silhouette_facets: Vec<(FacetSetResult, bool)>,
    pub updated_expressions: Vec<(u64, String)>,
    pub added_parameters: Vec<(u64, String, String, Dimension)>,
}

pub(super) struct SketchWireContext<'a> {
    pub(super) sketches: &'a mut DocumentSketches,
    pub(super) allocator: &'a mut RecipeIdAllocator,
    pub(super) guid: DocumentGuid,
    pub(super) units: UnitsOfMeasure,
    pub(super) session: &'a mut SketchWireSession,
    pub(super) host: &'a mut SketchWireHostContext,
}

/// Dispatch any of the 60 extended 2D sketch and exchange wire methods.
pub(super) fn dispatch_extra_wire(
    sketches: &mut DocumentSketches,
    allocator: &mut RecipeIdAllocator,
    guid: DocumentGuid,
    units: UnitsOfMeasure,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if !EXTRA_WIRE_METHODS.contains(&method) {
        return None;
    }
    let mut host = take_host_context(session, &units);
    let result = run_wire_context(
        sketches, allocator, guid, units, session, &mut host, method, request,
    );
    store_host_context(session, host);
    Some(result)
}

fn take_host_context(
    session: &mut SketchWireSession,
    units: &UnitsOfMeasure,
) -> SketchWireHostContext {
    let t = &mut session.transient;
    SketchWireHostContext {
        parameters: t
            .host_parameters
            .take()
            .unwrap_or_else(|| ParameterCollection::new(units.clone())),
        feature_dependents: std::mem::take(&mut t.host_feature_dependents),
        brep_polylines: std::mem::take(&mut t.host_brep_polylines),
        silhouette_facets: std::mem::take(&mut t.host_silhouette_facets),
        updated_expressions: Vec::new(),
        added_parameters: Vec::new(),
    }
}

fn store_host_context(session: &mut SketchWireSession, host: SketchWireHostContext) {
    session.transient.host_parameters = Some(host.parameters);
    session.transient.host_feature_dependents = host.feature_dependents;
    session.transient.pending_expression_updates = host.updated_expressions;
    session.transient.pending_added_parameters = host.added_parameters;
}

#[allow(clippy::too_many_arguments)]
fn run_wire_context(
    sketches: &mut DocumentSketches,
    allocator: &mut RecipeIdAllocator,
    guid: DocumentGuid,
    units: UnitsOfMeasure,
    session: &mut SketchWireSession,
    host: &mut SketchWireHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut ctx = SketchWireContext {
        sketches,
        allocator,
        guid,
        units,
        session,
        host,
    };
    route_extra_wire(&mut ctx, method, request)
}

fn route_extra_wire(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    lifecycle::try_dispatch(ctx, method, request)
        .or_else(|| constraints_dims::try_dispatch(ctx, method, request))
        .or_else(|| blocks::try_dispatch(ctx, method, request))
        .or_else(|| text_media::try_dispatch(ctx, method, request))
        .or_else(|| route_secondary_wire(ctx, method, request))
        .unwrap_or_else(|| geometry_ops::dispatch(ctx, method, request))
}

fn route_secondary_wire(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    format_settings::try_dispatch(ctx, method, request)
        .or_else(|| exchange::try_dispatch(ctx, method, request))
        .or_else(|| pattern_offset::try_dispatch(ctx, method, request))
        .or_else(|| frame_region::try_dispatch(ctx, method, request))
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
    if sketches.get(id).is_ok() {
        return Ok(id);
    }
    let ordinal = (index - 1) as usize;
    if let Some(placed) = sketches.sketches().get(ordinal) {
        return Ok(placed.id());
    }
    Err(Error(format!(
        "sketch {index}: expected existing sketch id or 1..={}",
        sketches.sketches().len()
    )))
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

pub(super) fn base_plane_for_sketch(placed: &PlacedSketch) -> SketchPlane {
    match placed.placement() {
        SketchPlacement::OriginPlane(origin) => origin.plane(),
        SketchPlacement::Fixed(plane) => plane,
        _ => SketchPlane::xy(),
    }
}

pub(super) fn all_entity_ids(geom: &Sketch2D) -> Vec<SketchEntityId> {
    let mut ids = Vec::new();
    ids.extend(geom.points().iter().map(|p| p.id));
    ids.extend(geom.lines().iter().map(|l| l.id));
    ids.extend(geom.circles().iter().map(|c| c.id));
    ids.extend(geom.arcs().iter().map(|a| a.id));
    ids.extend(geom.splines().iter().map(|s| s.id()));
    ids.extend(geom.ellipses().iter().map(|e| e.id()));
    ids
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
        return Ok(units.from_preferred(value, Dimension::Length).value);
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
    let parsed: f64 = num.trim().parse().map_err(|e| {
        Error(format!(
            "length {trimmed:?}: expected number with optional unit (mm/cm/m/in): {e}"
        ))
    })?;
    Ok(parsed * scale)
}

pub(super) fn parse_angle_rad(raw: &str, fallback: f64) -> Result<f64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(fallback);
    }
    if let Some(deg) = trimmed.strip_suffix("deg") {
        let v: f64 = deg.trim().parse().map_err(|e| {
            Error(format!(
                "angle {raw:?}: expected finite angle in deg or rad: {e}"
            ))
        })?;
        return Ok(v.to_radians());
    }
    let clean = trimmed.strip_suffix("rad").unwrap_or(trimmed).trim();
    clean.parse::<f64>().map_err(|e| {
        Error(format!(
            "angle {raw:?}: expected finite angle in deg or rad: {e}"
        ))
    })
}

pub(super) fn default_inference_scope() -> SketchInferenceScope {
    INFERENCE_SCOPE_ALL_GEOMETRY
}

pub(super) fn extract_vec2_or_origin(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some([x, y, ..]) => [*x, *y],
        _ => [0.0, 0.0],
    }
}
