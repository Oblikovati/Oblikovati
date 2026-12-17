// SPDX-License-Identifier: GPL-2.0-only
//! Wire router for `analysis.measure` and `analysis.continuity` plus shared edge-key resolution
//! served by `PartFeatureSlice` and `WorkspaceHost` (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_continuity::handle_continuity, wire_helpers::wire_err, wire_measure::handle_measure,
    },
    kernel::NamedSolid,
};
use oblikovati_api::wire::{METHOD_ANALYSIS_CONTINUITY, METHOD_ANALYSIS_MEASURE};
use oblikovati_foundation::DomainError;

/// Dispatch `analysis.measure` and `analysis.continuity` wire methods on a live [`PartDocument`].
pub(super) fn try_dispatch_body_analysis(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_ANALYSIS_MEASURE => handle_measure(doc, eval, json),
        METHOD_ANALYSIS_CONTINUITY => handle_continuity(doc, eval, json),
        _ => return None,
    })
}

pub(super) fn resolve_or_first_edge(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    explicit: &str,
    subject: &str,
) -> Result<String, DomainError> {
    if !explicit.trim().is_empty() {
        return Ok(explicit.trim().to_owned());
    }
    solid
        .edge_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err(subject, e))
}
