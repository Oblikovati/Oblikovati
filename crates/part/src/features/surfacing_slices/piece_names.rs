// SPDX-License-Identifier: GPL-2.0-only
//! The names of the two meshes that Mesh Subset makes of one (#4405): the rest of `Scan` is
//! `Scan_1`, and the subset is `Scan_2`. The next subset of `Scan_1` is `Scan_3`.
use super::surface_repair::{KIND_EDIT_MESH, is_new_subset};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    },
    features::{
        PartFeatureSlice, panel_input::PanelRequest, wire_helpers::wire_err,
        wire_surfacing_refs::surface_reference_in,
    },
};
use oblikovati_api::wire::{BodyInfo, featureargs::SurfacingEntityRef};
use oblikovati_foundation::DomainError;

/// The names of the two meshes, before the source mesh goes away.
pub(crate) struct PieceNames {
    rest: String,
    subset: String,
}

/// The names for the pieces of a new subset; `None` for each other request.
///
/// # Example
/// ```ignore
/// let names = piece_names::for_request(doc, &evaluated, &request)?;
/// ```
pub(crate) fn for_request(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    request: &PanelRequest,
) -> Result<Option<PieceNames>, DomainError> {
    let args = &request.body["args"];
    if !is_new_subset(request) {
        return Ok(None);
    }
    let selector = SurfacingEntityRef {
        reference_key: args["surface"].as_str().unwrap_or_default().to_owned(),
        ..Default::default()
    };
    let rows = PartFeatureSlice::body_rows(doc, evaluated)?;
    let source = source_row((doc, evaluated), &selector, &rows)?;
    let taken: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    let is_piece = is_subset(doc, FeatureId(source.feature_id));
    Ok(Some(piece_names(&source.name, is_piece, &taken)))
}

/// The row of the mesh that the request divides.
fn source_row<'a>(
    (doc, evaluated): (&PartDocument, &EvaluatedPart),
    selector: &SurfacingEntityRef,
    rows: &'a [BodyInfo],
) -> Result<&'a BodyInfo, DomainError> {
    let label = format!("{KIND_EDIT_MESH}.surface");
    let source = surface_reference_in((doc, evaluated), selector, &label)?;
    let place: (&crate::history::DocumentEditHistory, _) =
        (evaluated.scope(), evaluated.document_guid());
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let index = slots.position(|((made_by, _), body)| {
        Some(made_by) == source.bound_feature_id() && source.names_body(body, place)
    });
    let row = index.and_then(|index| rows.get(index));
    row.ok_or_else(|| wire_err(label, "a mesh that the part has now"))
}

/// Whether the feature `id` is already one of the pieces of a subset.
fn is_subset(doc: &PartDocument, id: FeatureId) -> bool {
    let feature = doc.features().get(id).ok();
    let made = feature.and_then(|feature| match feature.definition() {
        PartFeatureDefinition::Surfacing(made) => Some(made.operation()),
        _ => None,
    });
    let kind = made.and_then(|operation| match operation {
        SurfacingOperation::MeshSurface { kind, .. } => Some(*kind),
        _ => None,
    });
    kind == Some(SurfacingMeshKind::MeshSubset)
}

fn piece_names(source: &str, is_piece: bool, taken: &[&str]) -> PieceNames {
    let numbered = source.rsplit_once('_');
    let numbered = numbered.filter(|(_, number)| number.parse::<u32>().is_ok());
    let base = numbered.filter(|_| is_piece).map(|(base, _)| base);
    let names = (1_u32..).map(|number| format!("{}_{number}", base.unwrap_or(source)));
    let mut free = names.filter(|name| !taken.contains(&name.as_str()));
    let mut next = || free.next().unwrap_or_else(|| source.to_owned());
    // A piece keeps its name when it loses one more part.
    let rest = base.map_or_else(&mut next, |_| source.to_owned());
    PieceNames {
        rest,
        subset: next(),
    }
}

impl PieceNames {
    /// Give the names to the bodies of the features after the first `known` ones: the subset, and
    /// then the rest, which takes the place of the source.
    pub(crate) fn give(
        self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        known: usize,
    ) -> Result<(), DomainError> {
        let made = doc.features().features().iter().skip(known);
        let made: Vec<u64> = made.map(|feature| feature.id().0).collect();
        let evaluated = eval.evaluate(doc)?;
        let rows = PartFeatureSlice::body_rows(doc, &evaluated)?;
        for (feature, name) in made.into_iter().zip([self.subset, self.rest]) {
            let row = rows.iter().find(|row| row.feature_id == feature);
            let row = row.ok_or_else(|| wire_err(&name, format!("a body of feature {feature}")))?;
            doc.set_body_name(row.key.clone(), name);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "piece_names_tests.rs"]
mod tests;
