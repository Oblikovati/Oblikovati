// SPDX-License-Identifier: GPL-2.0-only
//! Typed, certified equal-distance chamfer creation (#4046).
use crate::FilletAccess;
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

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn FilletAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    mut request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let tangent_propagation =
        crate::fillet::extract_tangent_propagation(&mut request, "chamfer", true)?;
    let mut raw = request.args.0.unwrap_or_else(|| serde_json::json!({}));
    let face_selectors = crate::fillet::extract_face_selectors(&mut raw, "chamfer")?;
    let input: Chamfer = serde_json::from_value(raw).map_err(|cause| {
        Error(format!(
            "chamfer arguments: expected the canonical Chamfer object: {cause}"
        ))
    })?;
    let mode = validate_options(&input)?;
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
            let prepared = match mode {
                ChamferMode::EqualDistance => {
                    prepare_chamfer(snapshot, body, edges, &input.distance)?
                }
                ChamferMode::DistanceAndAngle => {
                    let angle_deg = evaluate_angle_deg(snapshot, &input.angle)?;
                    let reference_face = parse_optional_face_ref(&input.reference_face)?;
                    crate::prepare_chamfer_v2(
                        snapshot,
                        &crate::ChamferV2Inputs {
                            body,
                            edges,
                            mode: ChamferMode::DistanceAndAngle,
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
                ChamferMode::TwoDistances => {
                    let reference_face = parse_optional_face_ref(&input.reference_face)?;
                    crate::prepare_chamfer_v2(
                        snapshot,
                        &crate::ChamferV2Inputs {
                            body,
                            edges,
                            mode: ChamferMode::TwoDistances,
                            distance: input.distance.clone(),
                            distance2: Some(input.distance2.clone()),
                            angle_deg: 45.0,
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

#[cfg(test)]
fn parse_edge_refs(input: &Chamfer) -> Result<Vec<Vec<u8>>, Error> {
    crate::fillet::parse_edge_refs(input.edge_refs.as_deref())
}

fn validate_options(input: &Chamfer) -> Result<ChamferMode, Error> {
    let strategy = &input.concave_strategy;
    if (!strategy.is_empty() && !strategy.eq_ignore_ascii_case("outward"))
        || !input.partial_start.is_empty()
        || !input.partial_length.is_empty()
    {
        return Err(Error(format!(
            "chamfer options {input:?}: expected equal distance, distance-and-angle, or two-distances on whole edges or faces"
        )));
    }
    let normalized = input.chamfer_type.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "" | "distance" | "equal" | "equal-distance" => {
            if !input.distance2.is_empty()
                || !input.angle.is_empty()
                || !input.reference_face.is_empty()
            {
                return Err(Error(format!(
                    "chamfer options {input:?}: expected equal distance without distance2, angle, or referenceFace"
                )));
            }
            Ok(ChamferMode::EqualDistance)
        }
        "distanceandangle" | "distance-and-angle" | "distance_and_angle" => {
            if input.angle.trim().is_empty() || !input.distance2.is_empty() {
                return Err(Error(format!(
                    "chamfer options {input:?}: distance-and-angle mode requires angle and omits distance2"
                )));
            }
            Ok(ChamferMode::DistanceAndAngle)
        }
        "twodistances" | "two-distances" | "two_distances" => {
            if input.distance2.trim().is_empty() || !input.angle.is_empty() {
                return Err(Error(format!(
                    "chamfer options {input:?}: two-distances mode requires distance2 and omits angle"
                )));
            }
            Ok(ChamferMode::TwoDistances)
        }
        _ => Err(Error(format!(
            "chamfer chamferType {:?}: expected distance, distance-and-angle, or two-distances",
            input.chamfer_type
        ))),
    }
}

fn evaluate_angle_deg(snapshot: &DocumentSnapshot, source: &str) -> Result<f64, Error> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err(Error(
            "chamfer angle \"\": expected a non-empty angle expression in (0, 90) degrees".into(),
        ));
    }
    let quantity = snapshot
        .parameters
        .evaluate_scalar_expression(trimmed, Dimension::Angle)
        .map_err(|cause| Error(format!("chamfer angle {source:?}: {cause}")))?;
    Ok(quantity.value.to_degrees())
}

fn parse_optional_face_ref(raw: &str) -> Result<Option<Vec<u8>>, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    crate::reference_bytes::hex_bytes(trimmed).map(Some)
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
