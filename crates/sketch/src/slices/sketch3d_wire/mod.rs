// SPDX-License-Identifier: GPL-2.0-only
//! Bounded-context wire handlers for all 27 `METHOD_SKETCH3_D_*` endpoints on [`SpatialSketch`].

mod advanced;
mod constraints;
mod dimensions;
mod entities;
mod entities_curves;
mod entities_helix;
mod host_context;
mod lifecycle;
mod model_curves;
mod paths;
mod silhouette;
mod spline_handles;
mod surface_curves;
mod transform;

pub use host_context::SpatialHostGeometry;
use lifecycle::{eval_angle_rad, eval_length_cm, parse_finite_vec3, point3_at, vec3_opt};

use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    sketch::SketchEntityId,
    spatial_sketch::SpatialSketch,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use serde::{Serialize, de::DeserializeOwned};

impl SpatialSketch {
    /// Canonical direction-vector length tolerance shared with host plane extraction.
    pub const DIRECTION_TOL: f64 = crate::tolerances::DIRECTION_TOL;

    /// All 10 read-only `sketch3d.*` wire query methods.
    pub const WIRE_QUERY_METHODS: [&'static str; 10] = [
        METHOD_SKETCH3_D_LIST,
        METHOD_SKETCH3_D_GET,
        METHOD_SKETCH3_D_ENTITIES,
        METHOD_SKETCH3_D_CONSTRAINTS,
        METHOD_SKETCH3_D_DIMENSIONS,
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        METHOD_SKETCH3_D_PATHS,
        METHOD_SKETCH3_D_PROFILES,
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        METHOD_SKETCH3_D_REFERENCE_KEY,
    ];

    /// All 17 mutating/session `sketch3d.*` wire command methods.
    pub const WIRE_COMMAND_METHODS: [&'static str; 17] = [
        METHOD_SKETCH3_D_CREATE,
        METHOD_SKETCH3_D_DELETE,
        METHOD_SKETCH3_D_EDIT,
        METHOD_SKETCH3_D_EXIT_EDIT,
        METHOD_SKETCH3_D_SET_PROPERTY,
        METHOD_SKETCH3_D_SOLVE,
        METHOD_SKETCH3_D_ADD_ENTITY,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        METHOD_SKETCH3_D_EDIT_HELIX,
        METHOD_SKETCH3_D_INCLUDE,
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        METHOD_SKETCH3_D_DELETE_CONSTRAINT,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        METHOD_SKETCH3_D_TRANSFORM,
    ];

    /// Complete list of all 27 `METHOD_SKETCH3_D_*` wire endpoints.
    pub const WIRE_METHODS: [&'static str; 27] = [
        METHOD_SKETCH3_D_LIST,
        METHOD_SKETCH3_D_GET,
        METHOD_SKETCH3_D_ENTITIES,
        METHOD_SKETCH3_D_CONSTRAINTS,
        METHOD_SKETCH3_D_DIMENSIONS,
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        METHOD_SKETCH3_D_PATHS,
        METHOD_SKETCH3_D_PROFILES,
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        METHOD_SKETCH3_D_REFERENCE_KEY,
        METHOD_SKETCH3_D_CREATE,
        METHOD_SKETCH3_D_DELETE,
        METHOD_SKETCH3_D_EDIT,
        METHOD_SKETCH3_D_EXIT_EDIT,
        METHOD_SKETCH3_D_SET_PROPERTY,
        METHOD_SKETCH3_D_SOLVE,
        METHOD_SKETCH3_D_ADD_ENTITY,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        METHOD_SKETCH3_D_EDIT_HELIX,
        METHOD_SKETCH3_D_INCLUDE,
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        METHOD_SKETCH3_D_DELETE_CONSTRAINT,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        METHOD_SKETCH3_D_TRANSFORM,
    ];

    /// Dispatch a read-only `sketch3d.*` wire query against `sketches`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::METHOD_SKETCH3_D_LIST;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D};
    /// let sketches = DocumentSketches::default();
    /// let bytes = Sketch3D::dispatch_wire_query(&sketches, "doc-1", METHOD_SKETCH3_D_LIST, b"{}").unwrap();
    /// assert!(!bytes.is_empty());
    /// ```
    pub fn dispatch_wire_query(
        sketches: &DocumentSketches,
        doc_guid: &str,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_SKETCH3_D_LIST => lifecycle::list(sketches, request),
            METHOD_SKETCH3_D_GET => lifecycle::get(sketches, decode_args(method, request)?),
            METHOD_SKETCH3_D_ENTITIES => {
                entities::list(sketches, doc_guid, decode_args(method, request)?)
            }
            METHOD_SKETCH3_D_CONSTRAINTS => {
                constraints::list(sketches, decode_args(method, request)?)
            }
            _ => dispatch_wire_query_ext(sketches, doc_guid, method, request),
        }
    }

    /// Dispatch a mutating or session `sketch3d.*` wire command with an empty host context.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::METHOD_SKETCH3_D_CREATE;
    /// use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D, SpatialHostGeometry};
    /// let mut sketches = DocumentSketches::default();
    /// let params = ParameterSheet::new(UnitsOfMeasure::default());
    /// let mut ids = RecipeIdAllocator::default();
    /// let bytes = Sketch3D::dispatch_wire_command(
    ///     &mut sketches, &params, &mut ids, METHOD_SKETCH3_D_CREATE, b"{}"
    /// ).unwrap();
    /// assert!(!bytes.is_empty());
    /// ```
    pub fn dispatch_wire_command(
        sketches: &mut DocumentSketches,
        params: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let host = SpatialHostGeometry::default();
        dispatch_wire_command_inner(sketches, params, ids, &host, method, request)
    }

    /// Dispatch a mutating or session `sketch3d.*` wire command with evaluated bodies, planes,
    /// points, segments, and curved edges. A curved edge has the center and the normal of a round
    /// edge, and its path.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::METHOD_SKETCH3_D_CREATE;
    /// use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D, SpatialHostGeometry};
    /// let mut sketches = DocumentSketches::default();
    /// let params = ParameterSheet::new(UnitsOfMeasure::default());
    /// let mut ids = RecipeIdAllocator::default();
    /// let _ = Sketch3D::dispatch_wire_command_with_host(
    ///     &mut sketches, &params, &mut ids, &SpatialHostGeometry::default(), METHOD_SKETCH3_D_CREATE, b"{}"
    /// );
    /// ```
    pub fn dispatch_wire_command_with_host(
        sketches: &mut DocumentSketches,
        params: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
        host: &SpatialHostGeometry,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        dispatch_wire_command_inner(sketches, params, ids, host, method, request)
    }
}

struct CommandCtx<'a> {
    sketches: &'a mut DocumentSketches,
    params: &'a ParameterSheet,
    ids: &'a mut RecipeIdAllocator,
    host: &'a SpatialHostGeometry,
}

fn dispatch_wire_command_inner(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostGeometry,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let mut ctx = CommandCtx {
        sketches,
        params,
        ids,
        host,
    };
    dispatch_command_lifecycle(&mut ctx, method, request)
}

fn dispatch_command_lifecycle(
    ctx: &mut CommandCtx<'_>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    let sk = &mut *ctx.sketches;
    match method {
        METHOD_SKETCH3_D_CREATE => lifecycle::create(sk, ctx.ids, decode_args(method, req)?),
        METHOD_SKETCH3_D_DELETE => lifecycle::delete(sk, decode_args(method, req)?),
        METHOD_SKETCH3_D_EDIT | METHOD_SKETCH3_D_EXIT_EDIT => lifecycle::set_edit(
            sk,
            decode_args(method, req)?,
            method == METHOD_SKETCH3_D_EDIT,
        ),
        METHOD_SKETCH3_D_SET_PROPERTY => lifecycle::set_property(sk, decode_args(method, req)?),
        METHOD_SKETCH3_D_SOLVE => lifecycle::solve(sk, decode_args(method, req)?),
        _ => dispatch_wire_command_geom(ctx, method, req),
    }
}

pub(super) type EntityInfoHead = (
    i64,
    u64,
    oblikovati_api::types::Sketch3DEntityKind,
    bool,
    bool,
);

pub(super) fn build_entity_info(
    (index, id, kind, construction, fixed): EntityInfoHead,
    (points, radius): (Vec<[f64; 3]>, f64),
    (reference_key, coordinate_system): (String, String),
) -> Sketch3DEntityInfo {
    let pts = (!points.is_empty()).then(|| points.into_iter().map(|p| Some(p.to_vec())).collect());
    Sketch3DEntityInfo {
        index,
        id,
        kind: kind.0.into_owned(),
        construction,
        points: pts,
        radius,
        reference_key,
        moveable_status: if fixed { "fixed" } else { "free" }.to_owned(),
        coordinate_system,
    }
}

fn dispatch_wire_query_ext(
    sketches: &DocumentSketches,
    doc_guid: &str,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_DIMENSIONS => dimensions::list(sketches, decode_args(method, request)?),
        METHOD_SKETCH3_D_CONSTRAINT_STATUS => {
            lifecycle::constraint_status(sketches, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_PATHS => paths::paths(sketches, decode_args(method, request)?),
        METHOD_SKETCH3_D_PROFILES => paths::profiles(sketches, decode_args(method, request)?),
        _ => dispatch_wire_query_meta(sketches, doc_guid, method, request),
    }
}

fn dispatch_wire_query_meta(
    sketches: &DocumentSketches,
    doc_guid: &str,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_REGION_PROPERTIES => {
            paths::region_properties(sketches, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_REFERENCE_KEY => {
            lifecycle::reference_key(sketches, doc_guid, decode_args(method, request)?)
        }
        _ => Err(Error(format!("unsupported sketch3d query {method:?}"))),
    }
}

fn dispatch_wire_command_geom(
    ctx: &mut CommandCtx<'_>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_ADD_ENTITY => {
            entities::add(ctx.sketches, ctx.params, ctx.ids, decode_args(method, req)?)
        }
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => {
            let args = decode_args(method, req)?;
            surface_curves::add(ctx.sketches, ctx.params, ctx.ids, ctx.host, args)
        }
        METHOD_SKETCH3_D_EDIT_HELIX => entities_helix::edit_helix(ctx.sketches, ctx.params, req),
        METHOD_SKETCH3_D_INCLUDE => {
            advanced::include(ctx.sketches, ctx.ids, ctx.host, decode_args(method, req)?)
        }
        _ => dispatch_wire_command_relations(ctx, method, req),
    }
}

fn dispatch_wire_command_relations(
    ctx: &mut CommandCtx<'_>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    if method == METHOD_SKETCH3_D_INCLUDE_SKETCH {
        return advanced::include_sketch(ctx.sketches, ctx.ids, decode_args(method, req)?);
    }
    if method == METHOD_SKETCH3_D_SET_SPLINE_HANDLE {
        return spline_handles::set_spline_handle(ctx.sketches, ctx.ids, decode_args(method, req)?);
    }
    if method == METHOD_SKETCH3_D_ADD_CONSTRAINT {
        return constraints::add(ctx.sketches, ctx.ids, ctx.host, decode_args(method, req)?);
    }
    if method == METHOD_SKETCH3_D_DELETE_CONSTRAINT {
        return constraints::delete(ctx.sketches, decode_args(method, req)?);
    }
    dispatch_wire_command_dims(ctx, method, req)
}

fn dispatch_wire_command_dims(
    ctx: &mut CommandCtx<'_>,
    method: &str,
    req: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_ADD_DIMENSION => {
            dimensions::add(ctx.sketches, ctx.params, ctx.ids, decode_args(method, req)?)
        }
        METHOD_SKETCH3_D_DRIVE_DIMENSION => {
            dimensions::drive(ctx.sketches, ctx.params, decode_args(method, req)?)
        }
        METHOD_SKETCH3_D_TRANSFORM => {
            transform::apply(ctx.sketches, ctx.params, ctx.ids, decode_args(method, req)?)
        }
        _ => Err(Error(format!("unsupported sketch3d command {method:?}"))),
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
    if !value.is_object() && !value.is_null() {
        return Err(Error(format!(
            "method {method:?}: got {value}, expected JSON object or null"
        )));
    }
    serde_json::from_value::<Option<T>>(value)
        .map(Option::unwrap_or_default)
        .map_err(|e| Error(format!("method {method:?}: invalid arguments: {e}")))
}

pub(super) fn encode_reply<T: Serialize>(reply: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(reply)
        .map_err(|e| Error(format!("sketch3d wire response: expected JSON: {e}")))
}

pub(super) fn api_err(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}

pub(super) fn wire_count(count: usize) -> Result<i64, Error> {
    i64::try_from(count).map_err(|_| Error(format!("sketch3d count {count}: exceeds i64")))
}

pub(super) fn alloc_sketch_id(ids: &mut RecipeIdAllocator) -> Result<DocumentSketchId, Error> {
    ids.allocate().map(DocumentSketchId).map_err(api_err)
}

pub(super) fn alloc_entity_id(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, Error> {
    ids.allocate().map(SketchEntityId).map_err(api_err)
}

/// Allocate the next entity id for a new free point at `position` and append it to `recipe`.
/// Callers allocate in the same order as before so recipe ids stay stable.
pub(super) fn push_new_point(
    recipe: &mut crate::spatial_sketch::SpatialSketchRecipe,
    ids: &mut RecipeIdAllocator,
    position: [f64; 3],
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity_id(ids)?;
    recipe
        .points
        .push(crate::spatial_sketch::SpatialSketchPoint { id, position });
    Ok(id)
}

pub(super) fn spatial_at(sketches: &DocumentSketches, index: i64) -> Result<&SpatialSketch, Error> {
    let list = sketches.spatial_sketches();
    let pos = usize::try_from(index).map_err(|_| {
        Error(format!(
            "3D sketch index {index} out of range (part has {} 3D sketches)",
            list.len()
        ))
    })?;
    list.get(pos).ok_or_else(|| {
        Error(format!(
            "3D sketch index {index} out of range (part has {} 3D sketches)",
            list.len()
        ))
    })
}

pub(super) fn entity_count(sketch: &SpatialSketch) -> usize {
    sketch.points().len()
        + sketch.lines().len()
        + sketch.arcs().len()
        + sketch.circles().len()
        + sketch.splines().len()
        + sketch.helices().len()
        + sketch.equation_curves().len()
        + sketch.curves_on_face().len()
        + sketch.included_curves().len()
        + sketch.intersection_curves().len()
        + sketch.projected_curves().len()
        + sketch.silhouette_curves().len()
}

pub(super) struct DofSummary {
    pub variables: i64,
    pub equations: i64,
    pub dof: i64,
    pub redundant: i64,
    pub status: &'static str,
}

pub(super) fn analyze_dof(sketch: &SpatialSketch) -> Result<DofSummary, Error> {
    let vars = sketch
        .points()
        .len()
        .saturating_mul(3)
        .saturating_add(sketch.circles().len().saturating_mul(4));
    let eqs = count_equations(sketch);
    let (dof, redundant, status) = match eqs.cmp(&vars) {
        std::cmp::Ordering::Greater => (0, eqs - vars, "over"),
        std::cmp::Ordering::Equal => (0, 0, "well"),
        std::cmp::Ordering::Less => (vars - eqs, 0, "under"),
    };
    Ok(DofSummary {
        variables: wire_count(vars)?,
        equations: wire_count(eqs)?,
        dof: wire_count(dof)?,
        redundant: wire_count(redundant)?,
        status,
    })
}

fn count_equations(sketch: &SpatialSketch) -> usize {
    sketch.constraints().len().saturating_mul(3)
        + sketch.axis_constraints().len().saturating_mul(2)
        + sketch.fix_constraints().len().saturating_mul(3)
        + sketch.colinear_constraints().len().saturating_mul(2)
        + sketch.equal_constraints().len()
        + sketch.parallel_constraints().len().saturating_mul(2)
        + sketch.perpendicular_constraints().len()
        + sketch.tangent_constraints().len().saturating_mul(2)
        + sketch.on_face_constraints().len()
        + sketch.smooth_constraints().len().saturating_mul(3)
        + sketch.dimensions().iter().filter(|d| !d.driven).count()
}

pub(super) fn sketch_info(
    sketches: &DocumentSketches,
    index: usize,
    sketch: &SpatialSketch,
) -> Result<Sketch3DInfo, Error> {
    let default_name = || format!("3D Sketch{}", index + 1);
    Ok(Sketch3DInfo {
        index: wire_count(index)?,
        name: sketch.name().map_or_else(default_name, str::to_owned),
        visible: sketch.visible(),
        dimensions_visible: sketch.dimensions_visible(),
        entity_count: wire_count(entity_count(sketch))?,
        dof: analyze_dof(sketch)?.dof,
        editing: sketch.editing(),
        healthy: true,
        shared: sketches.is_shared(sketch.id()),
        color: sketch.color().to_owned(),
        defer_updates: sketch.defer_updates(),
    })
}
