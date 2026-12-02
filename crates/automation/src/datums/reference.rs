// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::identity::{DatumReference, DocumentGuid};

pub(super) fn encode_reference(
    document: DocumentGuid,
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Result<String, Error> {
    let reference = DatumReference::new(document, id)
        .map_err(Error)?
        .to_string();
    verify_reference(document, snapshot, id, &reference)?;
    Ok(reference)
}

pub(super) fn decode_reference(
    document: DocumentGuid,
    snapshot: &DocumentSnapshot,
    reference: &str,
) -> Result<FeatureId, Error> {
    let id = DatumReference::parse_for_document(reference, document).map_err(Error)?;
    snapshot.work_geometry.get(id).map_err(api_error)?;
    Ok(id)
}

pub(super) fn verify_reference(
    document: DocumentGuid,
    snapshot: &DocumentSnapshot,
    id: FeatureId,
    reference: &str,
) -> Result<(), Error> {
    let resolved = decode_reference(document, snapshot, reference)?;
    if resolved != id {
        return Err(Error(format!(
            "datum reference {reference:?} resolves to {resolved:?}: expected {id:?}"
        )));
    }
    Ok(())
}
