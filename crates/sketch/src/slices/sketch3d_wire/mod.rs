// SPDX-License-Identifier: GPL-2.0-only
//! Bounded-context wire handlers for all 27 `METHOD_SKETCH3_D_*` endpoints on [`SpatialSketch`].

mod advanced;
mod constraints;
mod dimensions;
mod entities;
mod entities_curves;
mod host_context;
mod lifecycle;
mod paths;
mod silhouette;
mod surface_curves;
mod transform;

use host_context::SpatialHostContext;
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
            METHOD_SKETCH3_D_DIMENSIONS => {
                dimensions::list(sketches, decode_args(method, request)?)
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
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D};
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
        let host = SpatialHostContext::default();
        dispatch_wire_command_inner(sketches, params, ids, &host, method, request)
    }

    /// Dispatch a mutating or session `sketch3d.*` wire command with evaluated host bodies and planes.
    ///
    /// Each body entry is `(body_name, vec_of_(face_key, normal, boundary_segments))`.
    /// Each plane entry is `(aliases, face_index, [origin, u_axis, v_axis, normal])`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::METHOD_SKETCH3_D_CREATE;
    /// use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D};
    /// let mut sketches = DocumentSketches::default();
    /// let params = ParameterSheet::new(UnitsOfMeasure::default());
    /// let mut ids = RecipeIdAllocator::default();
    /// let _ = Sketch3D::dispatch_wire_command_with_context(
    ///     &mut sketches, &params, &mut ids, &[], &[], METHOD_SKETCH3_D_CREATE, b"{}"
    /// );
    /// ```
    #[allow(clippy::type_complexity)]
    pub fn dispatch_wire_command_with_context(
        sketches: &mut DocumentSketches,
        params: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
        bodies: &[(String, Vec<(Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>)>)],
        planes: &[(Vec<String>, usize, [[f64; 3]; 4])],
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let host = SpatialHostContext::from_slices(bodies, planes, &[], &[]);
        dispatch_wire_command_inner(sketches, params, ids, &host, method, request)
    }

    /// Dispatch a mutating or session `sketch3d.*` wire command with evaluated bodies, planes, and 3D include refs.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_api::wire::METHOD_SKETCH3_D_CREATE;
    /// use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_sketch::{DocumentSketches, Sketch3D};
    /// let mut sketches = DocumentSketches::default();
    /// let params = ParameterSheet::new(UnitsOfMeasure::default());
    /// let mut ids = RecipeIdAllocator::default();
    /// let _ = Sketch3D::dispatch_wire_command_with_host(
    ///     &mut sketches, &params, &mut ids, (&[], &[], &[], &[]), METHOD_SKETCH3_D_CREATE, b"{}"
    /// );
    /// ```
    #[allow(clippy::type_complexity)]
    pub fn dispatch_wire_command_with_host(
        sketches: &mut DocumentSketches,
        params: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
        context: (
            &[(String, Vec<(Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>)>)],
            &[(Vec<String>, usize, [[f64; 3]; 4])],
            &[(Vec<String>, [f64; 3])],
            &[(Vec<String>, [[f64; 3]; 2])],
        ),
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let host = SpatialHostContext::from_slices(context.0, context.1, context.2, context.3);
        dispatch_wire_command_inner(sketches, params, ids, &host, method, request)
    }
}

fn dispatch_wire_command_inner(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_CREATE => lifecycle::create(sketches, ids, decode_args(method, request)?),
        METHOD_SKETCH3_D_DELETE => lifecycle::delete(sketches, decode_args(method, request)?),
        METHOD_SKETCH3_D_EDIT => lifecycle::set_edit(sketches, decode_args(method, request)?, true),
        METHOD_SKETCH3_D_EXIT_EDIT => {
            lifecycle::set_edit(sketches, decode_args(method, request)?, false)
        }
        METHOD_SKETCH3_D_SET_PROPERTY => {
            lifecycle::set_property(sketches, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_SOLVE => lifecycle::solve(sketches, decode_args(method, request)?),
        _ => dispatch_wire_command_geom(sketches, params, ids, host, method, request),
    }
}

fn dispatch_wire_query_ext(
    sketches: &DocumentSketches,
    doc_guid: &str,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_CONSTRAINT_STATUS => {
            lifecycle::constraint_status(sketches, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_PATHS => paths::paths(sketches, decode_args(method, request)?),
        METHOD_SKETCH3_D_PROFILES => paths::profiles(sketches, decode_args(method, request)?),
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
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_ADD_ENTITY => {
            entities::add(sketches, params, ids, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => {
            surface_curves::add(sketches, params, ids, host, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_EDIT_HELIX => advanced::edit_helix(sketches, params, request),
        METHOD_SKETCH3_D_INCLUDE => {
            advanced::include(sketches, ids, host, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_INCLUDE_SKETCH => {
            advanced::include_sketch(sketches, ids, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE => {
            advanced::set_spline_handle(sketches, ids, decode_args(method, request)?)
        }
        _ => dispatch_wire_command_relations(sketches, params, ids, host, method, request),
    }
}

fn dispatch_wire_command_relations(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    host: &SpatialHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_ADD_CONSTRAINT => {
            constraints::add(sketches, ids, host, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_DELETE_CONSTRAINT => {
            constraints::delete(sketches, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_ADD_DIMENSION => {
            dimensions::add(sketches, params, ids, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_DRIVE_DIMENSION => {
            dimensions::drive(sketches, params, decode_args(method, request)?)
        }
        METHOD_SKETCH3_D_TRANSFORM => {
            transform::apply(sketches, params, ids, decode_args(method, request)?)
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

pub(super) fn sketch_info(index: usize, sketch: &SpatialSketch) -> Result<Sketch3DInfo, Error> {
    let dof = analyze_dof(sketch)?;
    let name = sketch
        .name()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("3D Sketch{}", index + 1));
    Ok(Sketch3DInfo {
        index: wire_count(index)?,
        name,
        visible: sketch.visible(),
        dimensions_visible: sketch.dimensions_visible(),
        entity_count: wire_count(entity_count(sketch))?,
        dof: dof.dof,
        editing: sketch.editing(),
        healthy: true,
        shared: false,
        color: sketch.color().to_owned(),
        defer_updates: sketch.defer_updates(),
    })
}
