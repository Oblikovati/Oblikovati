// SPDX-License-Identifier: GPL-2.0-only
//! Typed, certified chamfer creation supporting equal-distance, two-distance, and distance-angle modes (#4046, #4237).
use crate::{FilletAccess, chamfer_v2::ChamferV2Inputs, draft::geom::GeomFaceSelector};
use oblikovati_api::{
    Error,
    wire::{AddFeatureArgs, featureargs::Chamfer},
};
use oblikovati_model::{
    feature::{FeatureId, chamfer::ChamferDefinition, chamfer_options::ChamferMode},
    history::{DocumentSnapshot, RecipeReservations},
    quantity::Dimension,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

const SURFACE_DIST_TOL_CM: f64 = 1e-2;

struct ResolvedReferenceFace {
    body_key: Option<Vec<u8>>,
    face_key: Vec<u8>,
}

struct BodyFaceMatch {
    body_key: Vec<u8>,
    face_key: Vec<u8>,
}

struct RankedFaceHit {
    flipped: bool,
    center_dist: f64,
    surf_dist: f64,
    matched: BodyFaceMatch,
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn FilletAccess>,
    mut replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    mut request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let tangent_propagation =
        crate::fillet::extract_tangent_propagation(&mut request, "chamfer", true)?;
    let reference_face_geom = extract_reference_face_geom(&mut request)?;
    let mut raw = request.args.0.unwrap_or_else(|| serde_json::json!({}));
    let face_selectors = crate::fillet::extract_face_selectors(&mut raw, "chamfer")?;
    let input: Chamfer = serde_json::from_value(raw).map_err(|cause| {
        Error(format!(
            "chamfer arguments: expected the canonical Chamfer object: {cause}"
        ))
    })?;
    let mode = validate_options(&input, reference_face_geom.is_some())?;
    let resolved_face = resolve_reference_face(
        files,
        &mut replay,
        &input.reference_face,
        reference_face_geom.as_ref(),
    )?;
    crate::fillet::apply_edge_blend(
        files,
        backend,
        replay,
        crate::fillet::EdgeBlendRequest {
            label: "chamfer",
            command_name: "Create chamfer",
            blend_kind: oblikovati_model::feature::part::PartBlendKind::Chamfer,
            edge_refs: input.edge_refs.as_deref(),
            edges_geom: input.edges_geom.as_deref(),
            tangent_propagation,
            face_refs: face_selectors.face_refs.as_deref(),
            faces_geom: face_selectors.faces_geom.as_deref(),
        },
        |snapshot, body, edges| {
            let reference_face = match resolved_face {
                Some(ResolvedReferenceFace {
                    body_key: Some(face_body),
                    face_key,
                }) => {
                    if face_body != body {
                        return Err(Error(
                            "chamfer referenceFaceGeom: expected a face on the same solid body as the selected edges"
                                .into(),
                        ));
                    }
                    Some(face_key)
                }
                Some(ResolvedReferenceFace {
                    body_key: None,
                    face_key,
                }) => Some(face_key),
                None => None,
            };
            let prepared = match mode {
                ChamferMode::EqualDistance => {
                    prepare_chamfer(snapshot, body, edges, &input.distance)?
                }
                ChamferMode::TwoDistances => crate::chamfer_v2::prepare_chamfer_v2(
                    snapshot,
                    &ChamferV2Inputs {
                        body,
                        edges,
                        mode,
                        distance: input.distance.clone(),
                        distance2: Some(input.distance2.clone()),
                        angle_deg: 45.0,
                        reference_face,
                        reversed: false,
                        edge_chain_second: false,
                        setback_second: false,
                        partial: None,
                    },
                )?,
                ChamferMode::DistanceAndAngle => {
                    let angle_deg = resolve_angle_deg(snapshot, &input.angle)?;
                    crate::chamfer_v2::prepare_chamfer_v2(
                        snapshot,
                        &ChamferV2Inputs {
                            body,
                            edges,
                            mode,
                            distance: input.distance.clone(),
                            distance2: None,
                            angle_deg,
                            reference_face,
                            reversed: false,
                            edge_chain_second: false,
                            setback_second: false,
                            partial: None,
                        },
                    )?
                }
            };
            let name = prepared.name.clone();
            Ok((name, Box::new(move |c, ids| prepared.create(c, ids))))
        },
    )
}

fn extract_reference_face_geom(
    request: &mut AddFeatureArgs,
) -> Result<Option<GeomFaceSelector>, Error> {
    let Some(serde_json::Value::Object(map)) = request.args.0.as_mut() else {
        return Ok(None);
    };
    let Some(value) = map.remove("referenceFaceGeom") else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let selector: GeomFaceSelector = serde_json::from_value(value).map_err(|cause| {
        Error(format!(
            "chamfer referenceFaceGeom: expected {{ \"point\": [x, y, z], \"normal\": [nx, ny, nz] }}: {cause}"
        ))
    })?;
    Ok(Some(selector))
}

fn resolve_reference_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: &mut Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    reference_face_hex: &str,
    reference_face_geom: Option<&GeomFaceSelector>,
) -> Result<Option<ResolvedReferenceFace>, Error> {
    let trimmed = reference_face_hex.trim();
    if !trimmed.is_empty() {
        let face_key = crate::reference_bytes::hex_bytes(trimmed)?;
        return Ok(Some(ResolvedReferenceFace {
            body_key: None,
            face_key,
        }));
    }
    let Some(selector) = reference_face_geom else {
        return Ok(None);
    };
    let document = crate::part_owner::active_part(files)?;
    let Some(owner) = replay.as_mut() else {
        return Err(Error(
            "chamfer referenceFaceGeom: expected an active part replay owner".into(),
        ));
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    match crate::draft::geom::resolve_geom_face(
        &**owner,
        files,
        document,
        guid,
        selector,
        "chamfer referenceFaceGeom",
    ) {
        Ok((body_key, face_key)) => Ok(Some(ResolvedReferenceFace {
            body_key: Some(body_key),
            face_key,
        })),
        Err(primary_err) => {
            if let Some(matched) =
                fallback_match_face_by_point_and_normal(&**owner, files, document, guid, selector)?
            {
                return Ok(Some(ResolvedReferenceFace {
                    body_key: Some(matched.body_key),
                    face_key: matched.face_key,
                }));
            }
            Err(primary_err)
        }
    }
}

fn fallback_match_face_by_point_and_normal<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    owner: &dyn crate::PartUpdateAccess<O, W, F>,
    files: &FileWorkspace<O, W, F>,
    document: u64,
    guid: oblikovati_model::identity::DocumentGuid,
    selector: &GeomFaceSelector,
) -> Result<Option<BodyFaceMatch>, Error> {
    let (Some(raw_pt), Some(raw_norm)) = (selector.point.as_deref(), selector.normal.as_deref())
    else {
        return Ok(None);
    };
    let Ok(pt) = <[f64; 3]>::try_from(raw_pt) else {
        return Ok(None);
    };
    let Ok(norm) = <[f64; 3]>::try_from(raw_norm) else {
        return Ok(None);
    };
    if !pt.iter().chain(norm.iter()).all(|v| v.is_finite()) {
        return Ok(None);
    }
    let norm_len = (norm[0] * norm[0] + norm[1] * norm[1] + norm[2] * norm[2]).sqrt();
    if !norm_len.is_finite() || norm_len <= 1e-12 {
        return Ok(None);
    }
    let unit_normal = [norm[0] / norm_len, norm[1] / norm_len, norm[2] / norm_len];
    let session = files.workspace().session(document).map_err(api_error)?;
    let units = session.snapshot().parameters.units();
    let scale = units.working_scale();
    let query_point = pt.map(|v| units.from_preferred(v, Dimension::Length).value);
    let dist_tol = (SURFACE_DIST_TOL_CM / scale).max(1e-3);
    let history = session.history();
    let current = owner.current_part(files, document).map_err(Error)?;

    let mut best: Option<RankedFaceHit> = None;
    for body in current.ordered_bodies() {
        let Some((flipped, center_dist, surf_dist, face_key)) = body
            .match_face_by_point_and_normal(history, guid, query_point, unit_normal, dist_tol)
            .map_err(Error)?
        else {
            continue;
        };
        let body_key = body
            .body_reference_key(history, guid)
            .map_err(Error)?
            .to_vec();
        let replace = match &best {
            None => true,
            Some(prev) => {
                (flipped, center_dist, surf_dist) < (prev.flipped, prev.center_dist, prev.surf_dist)
            }
        };
        if replace {
            best = Some(RankedFaceHit {
                flipped,
                center_dist,
                surf_dist,
                matched: BodyFaceMatch { body_key, face_key },
            });
        }
    }
    Ok(best.map(|hit| hit.matched))
}

#[cfg(test)]
fn parse_edge_refs(input: &Chamfer) -> Result<Vec<Vec<u8>>, Error> {
    crate::fillet::parse_edge_refs(input.edge_refs.as_deref())
}

pub(crate) fn parse_chamfer_mode(raw: &str) -> Result<ChamferMode, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("distance")
        || trimmed.eq_ignore_ascii_case("equal")
        || trimmed.eq_ignore_ascii_case("equal-distance")
        || trimmed.eq_ignore_ascii_case("equaldistance")
    {
        return Ok(ChamferMode::EqualDistance);
    }
    if trimmed.eq_ignore_ascii_case("two-distance")
        || trimmed.eq_ignore_ascii_case("two-distances")
        || trimmed.eq_ignore_ascii_case("distance-distance")
        || trimmed.eq_ignore_ascii_case("twodistance")
        || trimmed.eq_ignore_ascii_case("twodistances")
        || trimmed.eq_ignore_ascii_case("distancedistance")
    {
        return Ok(ChamferMode::TwoDistances);
    }
    if trimmed.eq_ignore_ascii_case("distance-angle")
        || trimmed.eq_ignore_ascii_case("distance-and-angle")
        || trimmed.eq_ignore_ascii_case("distanceangle")
        || trimmed.eq_ignore_ascii_case("distanceandangle")
    {
        return Ok(ChamferMode::DistanceAndAngle);
    }
    Err(Error(format!(
        "chamfer chamferType {raw:?}: expected one of [\"equal\", \"equal-distance\", \"distance\", \"two-distance\", \"two-distances\", \"distance-distance\", \"distance-angle\", \"distance-and-angle\"]"
    )))
}

fn validate_options(input: &Chamfer, has_reference_face_geom: bool) -> Result<ChamferMode, Error> {
    let strategy = input.concave_strategy.trim();
    if !strategy.is_empty() && !strategy.eq_ignore_ascii_case("outward") {
        return Err(Error(format!(
            "chamfer concaveStrategy {:?}: expected \"outward\" or an empty default",
            input.concave_strategy
        )));
    }
    if !input.partial_start.trim().is_empty() || !input.partial_length.trim().is_empty() {
        return Err(Error(
            "chamfer partialStart/partialLength: partial-edge chamfer is not yet supported through the bridge"
                .into(),
        ));
    }
    let has_ref_face = !input.reference_face.trim().is_empty();
    if has_ref_face && has_reference_face_geom {
        return Err(Error(
            "chamfer referenceFace and referenceFaceGeom: specify only one reference face selector"
                .into(),
        ));
    }
    let mode = parse_chamfer_mode(&input.chamfer_type)?;
    let has_distance2 = !input.distance2.trim().is_empty();
    let has_angle = !input.angle.trim().is_empty();
    match mode {
        ChamferMode::EqualDistance => {
            if has_distance2 || has_angle || has_ref_face || has_reference_face_geom {
                return Err(Error(format!(
                    "chamfer equal-distance mode: unexpected distance2, angle, or referenceFace in {input:?}"
                )));
            }
        }
        ChamferMode::TwoDistances => {
            if !has_distance2 {
                return Err(Error(
                    "chamfer two-distance mode: expected a positive distance2 expression".into(),
                ));
            }
            if has_angle {
                return Err(Error(
                    "chamfer two-distance mode: angle is not accepted; use chamferType \"distance-angle\""
                        .into(),
                ));
            }
        }
        ChamferMode::DistanceAndAngle => {
            if !has_angle {
                return Err(Error(
                    "chamfer distance-angle mode: expected an angle expression in (0, 90) degrees"
                        .into(),
                ));
            }
            if has_distance2 {
                return Err(Error(
                    "chamfer distance-angle mode: distance2 is not accepted; use chamferType \"two-distance\""
                        .into(),
                ));
            }
        }
    }
    Ok(mode)
}

fn resolve_angle_deg(snapshot: &DocumentSnapshot, raw: &str) -> Result<f64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(Error(
            "chamfer angle \"\": expected a non-empty angle expression in (0, 90) degrees".into(),
        ));
    }
    let quantity = snapshot
        .parameters
        .evaluate_scalar_expression(trimmed, Dimension::Angle)
        .map_err(|cause| Error(format!("chamfer angle {raw:?}: {cause}")))?;
    let angle_deg = quantity.value.to_degrees();
    if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 90.0 {
        return Err(Error(format!(
            "chamfer angle {raw:?} ({angle_deg} deg): expected finite angle in (0, 90) degrees"
        )));
    }
    Ok(angle_deg)
}

/// A validated draft that can be applied to a private document candidate.
#[derive(Clone)]
pub struct PreparedChamfer {
    name: String,
    definition: ChamferDefinition,
}
impl PreparedChamfer {
    /// Construct from pre-validated name and definition.
    pub(crate) fn from_parts(name: String, definition: ChamferDefinition) -> Self {
        Self { name, definition }
    }
    /// Append the draft to a candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        candidate: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        candidate
            .create_chamfer(&self.name, self.definition, ids)
            .map_err(api_error)
    }
}

/// Prepare a named edge set and length expression; example: `prepare_chamfer(snapshot, body, edges, "1 mm")?`.
pub fn prepare_chamfer(
    snapshot: &DocumentSnapshot,
    body: Vec<u8>,
    edges: Vec<Vec<u8>>,
    distance: &str,
) -> Result<PreparedChamfer, Error> {
    let distance = crate::extrusion::positive_length(snapshot, distance, "chamfer distance")?;
    let definition = ChamferDefinition::new(body, edges, distance).map_err(Error)?;
    Ok(PreparedChamfer {
        name: crate::fillet::next_name(snapshot, "Chamfer")?,
        definition,
    })
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}

#[cfg(test)]
#[path = "../tests/chamfer/mod.rs"]
mod tests;
