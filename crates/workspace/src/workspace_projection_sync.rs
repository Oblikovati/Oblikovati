// SPDX-License-Identifier: GPL-2.0-only
//! The linked projections of a part follow each change of their sources: a sketch, or a solid (#4430).

use crate::{
    OpenDocument, WorkspaceError,
    host::{ProjectionSources, projection_sources},
    workspace_state::WorkspaceState,
};
use oblikovati_foundation::{Document, DocumentId, DomainError, RecipeIdError};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketches, SketchEntityId, SketchError};

impl WorkspaceState {
    /// Update the projections in the sketches of a part. A projection can be the source of the
    /// next one, thus one more round follows each change; the number of sketches is the limit.
    pub(crate) fn sync_part_projections(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        for _ in 0..=self.linked_sketch_count(id) {
            let followed = self.follow_projection_sources(id)?;
            if !self.sync_part_cut_edges(id)? && !followed {
                break;
            }
        }
        Ok(())
    }

    fn linked_sketch_count(&self, id: DocumentId) -> usize {
        let sketches = self.sketches_of(id);
        sketches.map_or(0, |sketches| sketches.count_linked_sketches())
    }

    fn follow_projection_sources(&mut self, id: DocumentId) -> Result<bool, WorkspaceError> {
        if self.linked_sketch_count(id) == 0 {
            return Ok(false);
        }
        let sources = projection_sources(self, id);
        let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) else {
            return Ok(false);
        };
        if !needs_move(session.document(), &sources)? {
            return Ok(false);
        }
        let mut moved = Ok(0);
        session.sync_derived_in_place(|part| {
            moved = part.edit_sketches(|sketches, ids, _| {
                let mut reserve = || ids.allocate().map(SketchEntityId);
                move_projections(sketches, &sources, &mut reserve)
            });
        });
        Ok(moved? > 0)
    }
}

/// True when a projection of the part is not at its source. An edit of the part makes a new
/// generation, thus only a trial, which takes no identity of the part, can tell it.
fn needs_move(part: &PartDocument, sources: &ProjectionSources) -> Result<bool, DomainError> {
    let mut next = part.base().reservations().high_water();
    let mut trial_ids = || {
        next += 1;
        Ok(SketchEntityId(next))
    };
    let mut trial = part.sketches().clone();
    Ok(move_projections(&mut trial, sources, &mut trial_ids)? > 0)
}

/// The number of projections that were not at their sources.
fn move_projections(
    sketches: &mut DocumentSketches,
    (planes, strokes): &ProjectionSources,
    reserve: &mut dyn FnMut() -> Result<SketchEntityId, RecipeIdError>,
) -> Result<usize, DomainError> {
    let curves = sketches.refresh_sketch_entity_projections(planes, reserve);
    let solids = sketches.refresh_solid_projections(planes, strokes);
    let failed = |cause: SketchError| DomainError::Validation {
        subject: "linked projections".into(),
        expected: cause.to_string(),
    };
    Ok(curves.map_err(failed)? + solids.map_err(failed)?)
}
