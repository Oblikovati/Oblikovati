// SPDX-License-Identifier: GPL-2.0-only
//! Undoable per-entity presentation overrides for selected 2D sketch geometry.
use crate::sketch_recompute::SketchUpdateMode;
use crate::{CommandError, DocumentSession, MutationError, TransactionObserver};
use crate::{editor_selection_scope::EditorSelectionBaseline, selection::SketchPickTarget};
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat, SketchLineType};
use oblikovati_model::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    history::EditError,
    sketch::{SketchEntityId, SketchError},
};

/// One property update applied to every selected owned entity in the active sketch.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchEntityFormatPatch {
    LineType(String),
    LineWeight(f64),
    Color(Option<[u8; 3]>),
}

impl<O: TransactionObserver> DocumentSession<O> {
    /// Apply one presentation override patch to the selected sketch entities in one undo step.
    /// Example: `session.apply_editor_entity_format(sketch, SketchEntityFormatPatch::Color(Some([255, 0, 0])))?;`.
    pub fn apply_editor_entity_format(
        &mut self,
        sketch: DocumentSketchId,
        patch: SketchEntityFormatPatch,
    ) -> Result<usize, CommandError<SketchError>> {
        let (candidate, changed) = self
            .prepare_editor_entity_format(sketch, &patch)
            .map_err(entity_format_error)?;
        if changed == 0 {
            return Ok(0);
        }
        let before = EditorSelectionBaseline::capture(self.snapshot(), self.generation());
        let picks = self.editor_selection.clone();
        let result = self.run_with_recompute(
            "Geometry Properties",
            |snapshot, _| {
                snapshot.sketches = candidate;
                Ok(changed)
            },
            SketchUpdateMode::Explicit,
        );
        match &result {
            Ok(_) => self.retain_editor_pick_identities(&picks),
            Err(_) => self.restore_refused_editor_picks(&before, Some(sketch), &picks),
        }
        result
    }

    fn prepare_editor_entity_format(
        &self,
        sketch: DocumentSketchId,
        patch: &SketchEntityFormatPatch,
    ) -> Result<(DocumentSketches, usize), SketchError> {
        let entities = self.selected_owned_format_entities(sketch)?;
        let mut candidate = self.snapshot().sketches.clone();
        let mut changed = 0usize;
        for entity in entities {
            let current = candidate
                .get(sketch)?
                .geometry()
                .entity_format(entity)?
                .cloned()
                .unwrap_or_default();
            let updated = patched_format(&current, patch);
            if updated != current {
                candidate.set_entity_format(sketch, entity, updated)?;
                changed += 1;
            }
        }
        Ok((candidate, changed))
    }

    fn selected_owned_format_entities(
        &self,
        sketch: DocumentSketchId,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        self.editor_selection
            .validate_scope(self.document, self.generation(), sketch)?;
        let owned = self
            .snapshot()
            .sketches
            .get(sketch)?
            .geometry()
            .owned_entity_ids();
        Ok(self
            .editor_selection
            .items()
            .iter()
            .filter_map(|pick| match pick.target() {
                SketchPickTarget::Entity(id) if owned.contains(&id) => Some(id),
                _ => None,
            })
            .collect())
    }
}

fn patched_format(
    current: &SketchEntityFormat,
    patch: &SketchEntityFormatPatch,
) -> SketchEntityFormat {
    let mut updated = current.clone();
    match patch {
        SketchEntityFormatPatch::LineType(line_type) => {
            updated.line_type = SketchLineType(line_type.clone().into());
        }
        SketchEntityFormatPatch::LineWeight(weight) => {
            updated.line_weight = *weight;
        }
        SketchEntityFormatPatch::Color(Some([r, g, b])) => {
            updated.override_color = Color {
                r: *r,
                g: *g,
                b: *b,
                opacity: 1.0,
                source: OVERRIDE_COLOR_SOURCE,
            };
        }
        SketchEntityFormatPatch::Color(None) => {
            updated.override_color = Default::default();
        }
    }
    updated
}

fn entity_format_error(cause: SketchError) -> CommandError<SketchError> {
    CommandError::Edit(EditError::Mutation(MutationError::Command(cause)))
}
