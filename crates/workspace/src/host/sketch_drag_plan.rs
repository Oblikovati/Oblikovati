// SPDX-License-Identifier: GPL-2.0-only
//! What a planned move changes in a sketch, until the user or the caller commits it (#4171).

use super::sketch_drag::DragCertificateTuple;
use crate::workspace_state::{CertifiedMoveScope, PendingSketchMovePlan};
use oblikovati_api::wire::{SketchMoveDimensionChange, SketchMoveGeometricChange};
use oblikovati_foundation::{Document, DocumentId};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId};

pub(super) struct PlannedMoveRelaxation {
    pub(super) cert: DragCertificateTuple,
    pub(super) parameter_updates: Vec<(String, String)>,
    pub(super) dimension_changes: Vec<SketchMoveDimensionChange>,
    pub(super) geometric_changes: Vec<SketchMoveGeometricChange>,
    pub(super) requires_dim_approval: bool,
    pub(super) requires_geom_approval: bool,
}

/// The sketch of a planned move, its images that move, and whether the move changes something.
pub(super) struct PlannedMove {
    doc_id: DocumentId,
    doc_generation: u64,
    sketch: DocumentSketchId,
    moved_images: (Vec<SketchEntityId>, [f64; 2]),
    changed: bool,
}

impl PlannedMove {
    pub(super) fn of(
        doc: &PartDocument,
        sketch: DocumentSketchId,
        moved_images: (Vec<SketchEntityId>, [f64; 2]),
        changed: bool,
    ) -> Self {
        Self {
            doc_id: doc.base().id(),
            doc_generation: doc.generation(),
            sketch,
            moved_images,
            changed,
        }
    }
}

impl PlannedMoveRelaxation {
    /// The plan of a move that keeps all dimensions and relations.
    pub(super) fn unmodified(cert: DragCertificateTuple) -> Self {
        Self {
            cert,
            parameter_updates: Vec::new(),
            dimension_changes: Vec::new(),
            geometric_changes: Vec::new(),
            requires_dim_approval: false,
            requires_geom_approval: false,
        }
    }

    /// The plan of a move that has only images: no relation can hold an image, thus the geometry
    /// stays.
    pub(super) fn of_same_geometry(geometry: &Sketch2D) -> Self {
        let scope = CertifiedMoveScope::GlobalAffine;
        Self::unmodified((geometry.clone(), scope, 0.0, 0.0, 0.0))
    }

    pub(super) fn into_pending_plan(self, of: PlannedMove) -> PendingSketchMovePlan {
        PendingSketchMovePlan {
            doc_id: of.doc_id,
            doc_generation: of.doc_generation,
            sketch: of.sketch,
            certified: self.cert.0,
            moved_images: of.moved_images,
            changed: of.changed,
            scope: self.cert.1,
            max_constraint_residual: self.cert.2,
            kkt_residual: self.cert.3,
            tolerance: self.cert.4,
            parameter_updates: self.parameter_updates,
            dimension_changes: self.dimension_changes,
            geometric_changes: self.geometric_changes,
            requires_dim_approval: self.requires_dim_approval,
            requires_geom_approval: self.requires_geom_approval,
        }
    }
}
