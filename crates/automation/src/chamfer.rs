// SPDX-License-Identifier: GPL-2.0-only
//! Typed, certified equal-distance chamfer creation (#4046).
use crate::FilletAccess;
use oblikovati_api::{
    Error,
    wire::{AddFeatureArgs, featureargs::Chamfer},
};
use oblikovati_model::{
    feature::{FeatureId, chamfer::ChamferDefinition},
    history::{DocumentSnapshot, RecipeReservations},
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
    let input: Chamfer =
        crate::part_feature_transaction::decode_feature_args(request, "chamfer", "Chamfer")?;
    validate_options(&input)?;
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
        },
        |snapshot, body, edges| {
            let prepared = prepare_chamfer(snapshot, body, edges, &input.distance)?;
            let name = prepared.name.clone();
            Ok((name, Box::new(move |c, ids| prepared.create(c, ids))))
        },
    )
}

#[cfg(test)]
fn parse_edge_refs(input: &Chamfer) -> Result<Vec<Vec<u8>>, Error> {
    crate::fillet::parse_edge_refs(input.edge_refs.as_deref())
}

fn validate_options(input: &Chamfer) -> Result<(), Error> {
    let mode = &input.chamfer_type;
    let strategy = &input.concave_strategy;
    if (!mode.is_empty() && !mode.eq_ignore_ascii_case("distance"))
        || (!strategy.is_empty() && !strategy.eq_ignore_ascii_case("outward"))
        || !input.distance2.is_empty()
        || !input.angle.is_empty()
        || !input.reference_face.is_empty()
        || !input.partial_start.is_empty()
        || !input.partial_length.is_empty()
    {
        return Err(Error(format!(
            "chamfer options {input:?}: expected equal distance on whole named or geometric edges"
        )));
    }
    Ok(())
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
