// SPDX-License-Identifier: GPL-2.0-only
//! `designReps.setAppearance` needs the appearances of the project and of the catalog, which the
//! assembly does not know (#4428).

use super::decode_wire_arguments;
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{
    Error,
    wire::{METHOD_DESIGN_REPS_SET_APPEARANCE, SetAppearanceArgs},
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_assets::AppearanceAsset;
use oblikovati_foundation::{DocumentId, DomainError};

/// The appearance that the request names; an unknown one is refused before the edit.
pub(super) fn appearance_of_request(
    ws: &WorkspaceState,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Option<AppearanceAsset>, Error> {
    if method != METHOD_DESIGN_REPS_SET_APPEARANCE {
        return Ok(None);
    }
    let args: SetAppearanceArgs = decode_wire_arguments(method, request)?;
    let assembly = ws.document(id).and_then(|open| open.as_assembly());
    let Some(session) = assembly.filter(|_| !args.appearance_id.is_empty()) else {
        return Ok(None);
    };
    let found = ws.appearance_for(session.document(), &args.appearance_id);
    let refusal = |reason| Error(format!("{method} appearanceId: {reason}"));
    found.cloned().map(Some).map_err(refusal)
}

/// The assembly keeps a copy, thus its file shows the same color in another project.
pub(super) fn keep_appearance(
    doc: &mut AssemblyDocument,
    appearance: Option<AppearanceAsset>,
) -> Result<(), DomainError> {
    let Some(appearance) = appearance else {
        return Ok(());
    };
    let kept = doc.assets_mut().embed_appearance(&appearance);
    kept.map(|_| ()).map_err(|reason| DomainError::Validation {
        subject: "appearance of a design view".into(),
        expected: reason,
    })
}
