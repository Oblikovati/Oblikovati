// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for the `sketch3d.*` Oblikovati API namespace backed by `SpatialSketch`.

use crate::encode;
use oblikovati_api::{Error, wire::*};
use oblikovati_model::{
    history::DocumentSnapshot, quantity::Dimension, spatial_sketch::SpatialSketch,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

mod advanced;
mod constraints;
mod dimensions;
mod entities;
mod entities_curves;
mod lifecycle;
mod paths;
mod region_properties;
mod surface_contour;
mod surface_curves;
mod surface_eval;
mod surface_resolve;
mod transform;

/// Mutating 3D-sketch commands owned by `FileHost`.
pub const SKETCH3D_COMMAND_METHODS: [&str; 17] = [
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

/// Read-only 3D-sketch queries owned by `FileQueryHost`.
pub const SKETCH3D_QUERY_METHODS: [&str; 10] = [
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

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_LIST => lifecycle::list(files, request),
        METHOD_SKETCH3_D_GET => lifecycle::get(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_ENTITIES => entities::list(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_CONSTRAINTS => constraints::list(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_DIMENSIONS => dimensions::list(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_CONSTRAINT_STATUS => {
            lifecycle::constraint_status(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_PATHS => paths::paths(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_PROFILES => paths::profiles(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_REGION_PROPERTIES => {
            region_properties::query(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_REFERENCE_KEY => {
            lifecycle::reference_key(files, crate::decode(method, request)?)
        }
        _ => Err(Error(format!("unsupported sketch3d query {method:?}"))),
    }
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH3_D_CREATE => lifecycle::create(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_DELETE => lifecycle::delete(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_EDIT => lifecycle::set_edit(files, crate::decode(method, request)?, true),
        METHOD_SKETCH3_D_EXIT_EDIT => {
            lifecycle::set_edit(files, crate::decode(method, request)?, false)
        }
        METHOD_SKETCH3_D_SET_PROPERTY => {
            lifecycle::set_property(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_SOLVE => lifecycle::solve(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_ADD_ENTITY => entities::add(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => surface_curves::add(
            files,
            part_update,
            part_topology,
            crate::decode(method, request)?,
        ),
        METHOD_SKETCH3_D_EDIT_HELIX => advanced::edit_helix(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_INCLUDE => advanced::include(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_INCLUDE_SKETCH => {
            advanced::include_sketch(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE => {
            advanced::set_spline_handle(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_ADD_CONSTRAINT => constraints::add(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_DELETE_CONSTRAINT => {
            constraints::delete(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_ADD_DIMENSION => dimensions::add(files, crate::decode(method, request)?),
        METHOD_SKETCH3_D_DRIVE_DIMENSION => {
            dimensions::drive(files, crate::decode(method, request)?)
        }
        METHOD_SKETCH3_D_TRANSFORM => transform::apply(files, crate::decode(method, request)?),
        _ => Err(Error(format!("unsupported sketch3d command {method:?}"))),
    }
}

pub(super) fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}

pub(super) fn wire_count(count: usize) -> Result<i64, Error> {
    i64::try_from(count).map_err(|_| Error(format!("sketch3d count {count}: exceeds i64 range")))
}

pub(super) fn active_host<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<u64, Error> {
    crate::sketches::owner::active_sketch_host(files)
}

pub(super) fn spatial_at(snapshot: &DocumentSnapshot, index: i64) -> Result<&SpatialSketch, Error> {
    let sketches = snapshot.sketches.spatial_sketches();
    let position = usize::try_from(index).map_err(|_| {
        Error(format!(
            "3D sketch index {index} out of range (part has {} 3D sketches)",
            sketches.len()
        ))
    })?;
    sketches.get(position).ok_or_else(|| {
        Error(format!(
            "3D sketch index {index} out of range (part has {} 3D sketches)",
            sketches.len()
        ))
    })
}

pub(super) fn entity_count(sketch: &SpatialSketch) -> usize {
    sketch.points().len()
        + sketch.lines().len()
        + sketch.arcs().len()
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
    let vars = sketch.points().len().saturating_mul(3);
    let eqs = sketch.constraints().len().saturating_mul(3)
        + sketch.axis_constraints().len().saturating_mul(2)
        + sketch.fix_constraints().len().saturating_mul(3)
        + sketch.colinear_constraints().len().saturating_mul(2)
        + sketch.equal_constraints().len()
        + sketch.parallel_constraints().len().saturating_mul(2)
        + sketch.perpendicular_constraints().len()
        + sketch.tangent_constraints().len().saturating_mul(2)
        + sketch.on_face_constraints().len()
        + sketch.smooth_constraints().len().saturating_mul(3)
        + sketch.dimensions().iter().filter(|dim| !dim.driven).count();
    let (dof, redundant, status) = if eqs > vars {
        (0, eqs - vars, "over")
    } else if eqs == vars {
        (0, 0, "well")
    } else {
        (vars - eqs, 0, "under")
    };
    Ok(DofSummary {
        variables: wire_count(vars)?,
        equations: wire_count(eqs)?,
        dof: wire_count(dof)?,
        redundant: wire_count(redundant)?,
        status,
    })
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
        dimensions_visible: true,
        entity_count: wire_count(entity_count(sketch))?,
        dof: dof.dof,
        editing: false,
        healthy: true,
        shared: false,
        color: String::new(),
        defer_updates: false,
    })
}

pub(super) fn eval_length_cm(
    snapshot: &DocumentSnapshot,
    field: &str,
    expr: &str,
) -> Result<f64, Error> {
    if expr.trim().is_empty() {
        return Ok(0.0);
    }
    snapshot
        .parameters
        .evaluate_scalar_expression(expr, Dimension::Length)
        .map(|quantity| quantity.value)
        .map_err(|cause| Error(format!("sketch3d {field} {expr:?}: {cause}")))
}

pub(super) fn eval_angle_rad(
    snapshot: &DocumentSnapshot,
    field: &str,
    expr: &str,
) -> Result<f64, Error> {
    if expr.trim().is_empty() {
        return Ok(0.0);
    }
    snapshot
        .parameters
        .evaluate_scalar_expression(expr, Dimension::Angle)
        .map(|quantity| quantity.value)
        .map_err(|cause| Error(format!("sketch3d {field} {expr:?}: {cause}")))
}

pub(super) fn point3_at(
    points: &Option<Vec<Option<Vec<f64>>>>,
    index: usize,
) -> Result<[f64; 3], Error> {
    let list = points
        .as_deref()
        .ok_or_else(|| Error(format!("sketch3d: missing point {index}")))?;
    let coords = list
        .get(index)
        .and_then(|item| item.as_deref())
        .ok_or_else(|| Error(format!("sketch3d: point {index} must be [x,y,z]")))?;
    let [x, y, z] = <[f64; 3]>::try_from(coords)
        .map_err(|_| Error(format!("sketch3d: point {index} must be [x,y,z]")))?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!(
            "sketch3d: point {index} coordinates must be finite"
        )));
    }
    Ok([x, y, z])
}

pub(super) fn vec3_opt(
    values: &Option<Vec<f64>>,
    field: &str,
    default: [f64; 3],
) -> Result<[f64; 3], Error> {
    let Some(coords) = values.as_deref().filter(|slice| !slice.is_empty()) else {
        return Ok(default);
    };
    let [x, y, z] = <[f64; 3]>::try_from(coords).map_err(|_| {
        Error(format!(
            "sketch3d: {field} must be [x,y,z], got {} components",
            coords.len()
        ))
    })?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(Error(format!("sketch3d: {field} must be finite")));
    }
    Ok([x, y, z])
}

pub(super) fn active_spatial_sketch_with_doc<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    sketch_index: i64,
) -> Result<(u64, &SpatialSketch), Error> {
    let document = active_host(files)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    Ok((document, spatial_at(snapshot, sketch_index)?))
}

pub(super) fn active_spatial_sketch<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    sketch_index: i64,
) -> Result<&SpatialSketch, Error> {
    Ok(active_spatial_sketch_with_doc(files, sketch_index)?.1)
}

pub(super) fn replace_spatial_recipe(
    snapshot: &mut DocumentSnapshot,
    recipe: &oblikovati_model::spatial_sketch::SpatialSketchRecipe,
) -> Result<(), Error> {
    let updated = SpatialSketch::from_recipe(recipe).map_err(Error)?;
    snapshot
        .sketches
        .replace_spatial(updated)
        .map_err(api_error)
}

pub(super) fn run_spatial_recipe_ok<O, W, F>(
    files: &mut FileWorkspace<O, W, F>,
    label: &str,
    sketch_index: i64,
    mutate: impl FnOnce(
        &DocumentSnapshot,
        &mut oblikovati_model::spatial_sketch::SpatialSketchRecipe,
    ) -> Result<(), Error>,
) -> Result<Vec<u8>, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
{
    let document = active_host(files)?;
    let mut commands = files.commands(document).map_err(api_error)?;
    commands
        .run_projected(
            label,
            |snapshot, _ids| {
                let mut recipe = spatial_at(snapshot, sketch_index)?.recipe();
                mutate(snapshot, &mut recipe)?;
                replace_spatial_recipe(snapshot, &recipe)
            },
            |_snapshot, ()| encode(&OKResult { ok: true }),
        )
        .map_err(api_error)
}
