// SPDX-License-Identifier: GPL-2.0-only
//! Extended `body.*` geometric, validation, tessellation, and topology queries (#4217).
use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// Extended body queries resolved against the current Martensite part evaluation.
pub const BODY_EXTENDED_QUERY_METHODS: [&str; 11] = [
    METHOD_BODY_RANGE_BOX,
    METHOD_BODY_IS_POINT_INSIDE,
    METHOD_BODY_VALIDATE,
    METHOD_BODY_CALCULATE_FACETS,
    METHOD_BODY_EXISTING_FACETS,
    METHOD_BODY_FACET_TOLERANCES,
    METHOD_BODY_SHELLS,
    METHOD_BODY_WIRES,
    METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_MINIMUM_DISTANCE,
];

/// Session-local tolerance-keyed facet cache for `body.calculateFacets` / `body.existingFacets`.
#[derive(Default)]
pub(crate) struct BodyFacetCache {
    entries: BTreeMap<(u64, Vec<u8>, u64), FacetSetResult>,
}

impl BodyFacetCache {
    fn get(
        &self,
        document: u64,
        body_key: &[u8],
        tolerance: f64,
        include_texture_map: bool,
    ) -> Option<FacetSetResult> {
        let cached = self
            .entries
            .get(&(document, body_key.to_vec(), tolerance.to_bits()))?;
        Some(project_facets(cached, include_texture_map))
    }

    fn insert(&mut self, document: u64, body_key: Vec<u8>, tolerance: f64, facets: FacetSetResult) {
        self.entries
            .insert((document, body_key, tolerance.to_bits()), facets);
    }

    fn tolerances(&self, document: u64, body_key: &[u8]) -> Vec<f64> {
        let mut tols: Vec<f64> = self
            .entries
            .keys()
            .filter(|(doc, key, _)| *doc == document && key.as_slice() == body_key)
            .map(|(_, _, bits)| f64::from_bits(*bits))
            .collect();
        tols.sort_by(f64::total_cmp);
        tols.dedup();
        tols
    }
}

fn project_facets(cached: &FacetSetResult, include_texture_map: bool) -> FacetSetResult {
    let mut out = cached.clone();
    if !include_texture_map {
        out.texture_coordinates = None;
    }
    out
}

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
    Fn: FnOnce(u64, &NamedSolid, &DocumentEditHistory, DocumentGuid) -> Result<T, String>,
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
    f(document, bodies[index], session.history(), guid).map_err(Error)
}

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    facet_cache: &mut BodyFacetCache,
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
                |_, body, history, guid| {
                    body.body_range_box(history, guid, args.precise, args.oriented)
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
                |_, body, history, guid| {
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
                |_, body, history, guid| body.body_validate(history, guid, args.check_level),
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
                |document, body, history, guid| {
                    let body_key = body.body_reference_key(history, guid)?.to_vec();
                    if let Some(hit) = facet_cache.get(
                        document,
                        &body_key,
                        args.tolerance,
                        args.include_texture_map,
                    ) {
                        return Ok(hit);
                    }
                    let computed =
                        body.body_calculate_facets(history, guid, args.tolerance, true)?;
                    let reply = project_facets(&computed, args.include_texture_map);
                    facet_cache.insert(document, body_key, args.tolerance, computed);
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
                |document, body, history, guid| {
                    let body_key = body.body_reference_key(history, guid)?.to_vec();
                    facet_cache
                        .get(
                            document,
                            &body_key,
                            args.tolerance,
                            args.include_texture_map,
                        )
                        .ok_or_else(|| {
                            format!(
                                "no facet set exists at tolerance {} (calculate it first; cached: {:?})",
                                args.tolerance,
                                facet_cache.tolerances(document, &body_key)
                            )
                        })
                },
            )?;
            encode(&reply)
        }
        METHOD_BODY_FACET_TOLERANCES => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let tolerances = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |document, body, history, guid| {
                    let body_key = body.body_reference_key(history, guid)?;
                    Ok(facet_cache.tolerances(document, body_key))
                },
            )?;
            encode(&FacetTolerancesResult {
                tolerances: (!tolerances.is_empty()).then_some(tolerances),
            })
        }
        METHOD_BODY_SHELLS => {
            let args: BodyIndexArgs = decode(method, encoded)?;
            let reply = with_active_body(
                files,
                part_update,
                part_topology,
                args.body_index,
                |_, body, history, guid| body.body_shells(history, guid),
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
                |_, body, history, guid| body.body_wires(history, guid),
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
                |_, body, history, guid| {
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
                |_, body, history, guid| {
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
                |_, body, history, guid| {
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
