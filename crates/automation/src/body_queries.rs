// SPDX-License-Identifier: GPL-2.0-only
//! Extended `body.*` and `face.*` geometric, validation, tessellation, and topology queries (#4217).
use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
use cache::{BodyCacheKey, lock_cache, outside_aabb, project_facets};
use oblikovati_api::{Error, wire::*};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

mod cache;

/// Extended body and face queries resolved against the current Martensite part evaluation.
pub const BODY_EXTENDED_QUERY_METHODS: [&str; 19] = [
    METHOD_BODY_RANGE_BOX,
    METHOD_BODY_IS_POINT_INSIDE,
    METHOD_BODY_VALIDATE,
    METHOD_BODY_CALCULATE_FACETS,
    METHOD_BODY_EXISTING_FACETS,
    METHOD_BODY_FACET_TOLERANCES,
    METHOD_BODY_CALCULATE_STROKES,
    METHOD_BODY_EXISTING_STROKES,
    METHOD_BODY_STROKE_TOLERANCES,
    METHOD_FACE_CALCULATE_FACETS,
    METHOD_FACE_CALCULATE_STROKES,
    METHOD_BODY_FACE_EVALUATE,
    METHOD_BODY_CONVEXITY_EDGES,
    METHOD_BODY_BIND_TRANSIENT_KEY,
    METHOD_BODY_SHELLS,
    METHOD_BODY_WIRES,
    METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_MINIMUM_DISTANCE,
];

/// Zero-sized handle retained on `FileContext`; actual storage is shared generation-keyed `cache`.
#[derive(Default)]
pub(crate) struct BodyFacetCache;

/// Resolve an indexed body from the active part using whichever replay/topology owner is attached.
pub(crate) fn with_active_body<O, W, F, T, Fn>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    body_index: i64,
    f: Fn,
) -> Result<T, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    Fn: FnOnce(usize, usize, &NamedSolid, &DocumentEditHistory, DocumentGuid) -> Result<T, String>,
{
    let document = crate::part_owner::active_part(files)?;
    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(owner) => owner,
        None => part_topology.as_deref_mut().ok_or_else(|| {
            Error(format!(
                "body query document {document}: expected an injected part replay or topology owner"
            ))
        })?,
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let workspace = files.workspace();
    let session = workspace
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let session_addr = std::ptr::from_ref(session) as usize;
    let guid = workspace
        .identity(document)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let bodies: Vec<_> = evaluation.ordered_bodies().collect();
    let index = usize::try_from(body_index)
        .ok()
        .filter(|i| *i < bodies.len());
    let Some(index) = index else {
        return Err(Error(format!(
            "body index {body_index}: expected an index in 0..{}",
            bodies.len()
        )));
    };
    let _ = document;
    f(session_addr, index, bodies[index], session.history(), guid).map_err(Error)
}

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    _facet_cache: &mut BodyFacetCache,
    method: &str,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_BODY_RANGE_BOX => {
            let args: BodyRangeBoxArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, body, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    if let Some(hit) = lock_cache().get_range_box(key, args.precise, args.oriented)
                    {
                        return Ok(hit);
                    }
                    let computed =
                        body.body_range_box(history, guid, args.precise, args.oriented)?;
                    lock_cache().insert_range_box(
                        key,
                        args.precise,
                        args.oriented,
                        computed.clone(),
                    );
                    Ok(computed)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_IS_POINT_INSIDE => {
            let args: IsPointInsideArgs = decode(method, encoded)?;
            let point = xyz_arg(args.point.as_deref(), "point")?;
            let shell = args.shell_index.as_deref().copied();
            let containment = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, body, history, guid| {
                    if shell.is_none() && point.iter().all(|v| v.is_finite()) {
                        let tol = if args.on_tolerance > 0.0 && args.on_tolerance.is_finite() {
                            args.on_tolerance
                        } else {
                            1e-6
                        };
                        let key = cache_key(session_addr, guid, history, index);
                        let cached = lock_cache().get_range_box(key, false, false);
                        let aabb = match cached {
                            Some(hit) => hit,
                            None => {
                                let computed = body.body_range_box(history, guid, false, false)?;
                                lock_cache().insert_range_box(key, false, false, computed.clone());
                                computed
                            }
                        };
                        if outside_aabb(&aabb, point, tol) {
                            return Ok("outside".to_owned());
                        }
                    }
                    body.body_is_point_inside(history, guid, shell, point, args.on_tolerance)
                },
            )?;
            encode(&IsPointInsideResult { containment })
        }
        METHOD_BODY_VALIDATE => {
            let args: ValidateBodyArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, body, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    if let Some(hit) = lock_cache().get_validate(key, args.check_level) {
                        return Ok(hit);
                    }
                    let computed = body.body_validate(history, guid, args.check_level)?;
                    lock_cache().insert_validate(key, args.check_level, computed.clone());
                    Ok(computed)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_CALCULATE_FACETS => {
            let args: CalculateFacetsArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, body, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    if let Some(hit) =
                        lock_cache().get_facets(key, args.tolerance, args.include_texture_map)
                    {
                        return Ok(hit);
                    }
                    let computed =
                        body.body_calculate_facets(history, guid, args.tolerance, true)?;
                    let reply = project_facets(&computed, args.include_texture_map);
                    lock_cache().insert_facets(key, args.tolerance, computed);
                    Ok(reply)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_EXISTING_FACETS => {
            let args: CalculateFacetsArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, _, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    let guard = lock_cache();
                    guard
                        .get_facets(key, args.tolerance, args.include_texture_map)
                        .ok_or_else(|| {
                            format!(
                                "no facet set exists at tolerance {} (calculate it first; cached: {:?})",
                                args.tolerance,
                                guard.facet_tolerances(key)
                            )
                        })
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_FACET_TOLERANCES => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let tolerances =
                with_active_body(
                    files,
                    part_update,
                    part_topology,
                    args.body_index,
                    |session_addr, index, _, history, guid| {
                        Ok(lock_cache().facet_tolerances(cache_key(
                            session_addr,
                            guid,
                            history,
                            index,
                        )))
                    },
                )?;
            encode(&FacetTolerancesResult {
                tolerances: (!tolerances.is_empty()).then_some(tolerances),
            })
        }
        METHOD_BODY_CALCULATE_STROKES => {
            let args: CalculateStrokesArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, body, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    if let Some(hit) = lock_cache().get_strokes(key, args.tolerance) {
                        return Ok(hit);
                    }
                    let computed = body.body_calculate_strokes(history, guid, args.tolerance)?;
                    lock_cache().insert_strokes(key, args.tolerance, computed.clone());
                    Ok(computed)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_EXISTING_STROKES => {
            let args: CalculateStrokesArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, _, history, guid| {
                    let key = cache_key(session_addr, guid, history, index);
                    let guard = lock_cache();
                    guard.get_strokes(key, args.tolerance).ok_or_else(|| {
                        format!(
                            "no stroke set exists at tolerance {} (calculate it first; cached: {:?})",
                            args.tolerance,
                            guard.stroke_tolerances(key)
                        )
                    })
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_STROKE_TOLERANCES => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let tolerances = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |session_addr, index, _, history, guid| {
                    Ok(lock_cache().stroke_tolerances(cache_key(
                        session_addr,
                        guid,
                        history,
                        index,
                    )))
                },
            )?;
            encode(&FacetTolerancesResult {
                tolerances: (!tolerances.is_empty()).then_some(tolerances),
            })
        }
        METHOD_FACE_CALCULATE_FACETS => {
            let args: FaceFacetsArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.face_calculate_facets(history, guid, &args.face_key, args.tolerance)
                },
            )?;
            encode(&reply)
        }
        METHOD_FACE_CALCULATE_STROKES => {
            let args: FaceFacetsArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.face_calculate_strokes(history, guid, &args.face_key, args.tolerance)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_FACE_EVALUATE => {
            let args: FaceEvaluateArgs = decode(method, encoded)?;
            let inputs = args.inputs.unwrap_or_default();
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_face_evaluate(history, guid, &args.face_key, &args.mode, &inputs)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_CONVEXITY_EDGES => {
            let args: ConvexityEdgesArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_convexity_edges(history, guid, &args.collection)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_BIND_TRANSIENT_KEY => {
            let args: BindTransientKeyArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_bind_transient_key(history, guid, args.transient_key)
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_SHELLS => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| body.body_shells(history, guid),
            )?;
            encode(&reply)
        }
        METHOD_BODY_WIRES => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| body.body_wires(history, guid),
            )?;
            encode(&reply)
        }
        METHOD_BODY_LOCATE_USING_POINT => {
            let args: LocateUsingPointArgs = decode(method, encoded)?;
            let point = xyz_arg(args.point.as_deref(), "point")?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_locate_using_point(
                        history,
                        guid,
                        point,
                        &args.entity_kind,
                        args.proximity_tolerance,
                    )
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_FIND_USING_RAY => {
            let args: FindUsingRayArgs = decode(method, encoded)?;
            let origin = xyz_arg(args.origin.as_deref(), "origin")?;
            let direction = xyz_arg(args.direction.as_deref(), "direction")?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_find_using_ray(
                        history,
                        guid,
                        origin,
                        direction,
                        args.radius,
                        args.find_first_only,
                    )
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_MINIMUM_DISTANCE => {
            let args: MinimumDistanceArgs = decode(method, encoded)?;
            let points = decode_probe_polyline(args.points.as_deref())?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, _, body, history, guid| {
                    body.body_minimum_distance(history, guid, &points, args.radius)
                },
            )?;
            encode(&reply)
        }
        _ => Err(Error(format!(
            "body extended query {method:?}: expected {BODY_EXTENDED_QUERY_METHODS:?}"
        ))),
    }
}

fn cache_key(
    session_addr: usize,
    document: DocumentGuid,
    history: &DocumentEditHistory,
    body_index: usize,
) -> BodyCacheKey {
    BodyCacheKey {
        session_addr,
        document,
        generation: history.generation(),
        body_index,
    }
}

fn xyz_arg(values: Option<&[f64]>, label: &str) -> Result<[f64; 3], Error> {
    let slice =
        values.ok_or_else(|| Error(format!("{label}: expected 3 coordinates [x, y, z]")))?;
    if slice.len() != 3 {
        return Err(Error(format!(
            "{label}: expected 3 coordinates [x, y, z], got {}",
            slice.len()
        )));
    }
    Ok([slice[0], slice[1], slice[2]])
}

fn decode_probe_polyline(flat: Option<&[f64]>) -> Result<Vec<[f64; 3]>, Error> {
    let slice = flat.unwrap_or(&[]);
    if slice.is_empty() || !slice.len().is_multiple_of(3) {
        return Err(Error(format!(
            "probe points = {} floats, want a non-empty multiple of 3 (x,y,z per point)",
            slice.len()
        )));
    }
    Ok(slice.as_chunks::<3>().0.to_vec())
}
