// SPDX-License-Identifier: GPL-2.0-only
//! The bodies on a reference layer stay in the picture, but a click does not select them (#4430).

use crate::{types::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::sync::Arc;

/// The part without its reference bodies, for one result. Each pointer move can pick, thus a copy
/// for each pick would make a large part slow.
pub(crate) struct PickablePart {
    evaluated: Arc<EvaluatedPart>,
    part: PartDocument,
}

impl WorkspaceState {
    /// The part `id` as a click sees it, with its result: a body on a reference layer is not
    /// there, thus the click gets the item behind it. A part without such a body is not copied.
    pub(crate) fn pickable_part(
        &mut self,
        id: DocumentId,
    ) -> Result<(Arc<EvaluatedPart>, &PartDocument), WorkspaceError> {
        // The result is the same one until the content changes, thus it identifies the content.
        let evaluated = self.evaluate_part(id)?;
        let kept = self.aux.pickable.take();
        let kept = kept.filter(|kept| Arc::ptr_eq(&kept.evaluated, &evaluated));
        let part = self.require_part(id)?.document();
        let pickable = kept.or_else(|| PickablePart::without_reference_bodies(part, &evaluated));
        let Some(pickable) = pickable else {
            return Ok((evaluated, self.require_part(id)?.document()));
        };
        Ok((evaluated, &self.aux.pickable.insert(pickable).part))
    }
}

impl PickablePart {
    fn without_reference_bodies(
        part: &PartDocument,
        evaluated: &Arc<EvaluatedPart>,
    ) -> Option<Self> {
        let keys = reference_body_keys(part);
        if keys.is_empty() {
            return None;
        }
        let mut part = part.clone();
        for key in keys {
            part.set_body_visible(key, false);
        }
        let evaluated = Arc::clone(evaluated);
        Some(Self { evaluated, part })
    }
}

/// The keys of the bodies on the reference layers, in lower case.
pub(crate) fn reference_body_keys(part: &PartDocument) -> Vec<String> {
    let layers = part.collections().iter();
    let locked = layers.filter(|layer| layer.reference_lock);
    let keys = locked.flat_map(|layer| layer.body_keys.iter().flatten());
    keys.map(|key| key.to_ascii_lowercase()).collect()
}
