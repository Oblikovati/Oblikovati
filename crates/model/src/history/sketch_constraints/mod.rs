// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    identity::RecipeIdError,
    sketch::SketchConstraintId,
};
use std::collections::BTreeMap;

mod transition;

pub use oblikovati_sketch::legacy::reservations::{
    SketchConstraintReservationError, SketchConstraintReservations,
};

pub(super) fn constraint_ids(sketches: &DocumentSketches, sketch: DocumentSketchId) -> Vec<u64> {
    sketches
        .get(sketch)
        .map(|placed| {
            placed
                .geometry()
                .constraints()
                .iter()
                .map(|constraint| constraint.id.0)
                .collect()
        })
        .unwrap_or_default()
}
