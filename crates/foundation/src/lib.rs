// SPDX-License-Identifier: GPL-2.0-only
//! Shared Oblikovati foundation: typed IDs, topology keys, quantities, diagnostics,
//! and polymorphic `Document` / `EditHistory<D>` contracts.

mod allocation;
mod diagnostics;
mod document;
mod guid;
mod ids;
mod quantity;
mod tolerances;

#[cfg(test)]
mod document_tests;
#[cfg(test)]
mod ids_tests;

pub use allocation::{RecipeIdAllocator, RecipeIdError};
pub use diagnostics::{Defect, Diagnostic, DomainError, Severity};
pub use document::{
    CheckpointId, Document, DocumentBase, DocumentKind, DocumentMetadata, EditHistory,
};
pub use guid::{DocumentGuid, DocumentGuidError, SketchReferenceUuid};
pub use ids::{
    BodyKey, DocumentId, EdgeKey, FaceKey, FeatureId, OccurrenceId, ParameterId, ProvenanceRecord,
    ReferenceKey, SketchEntityId, SketchId, VertexKey,
};
pub use quantity::{Dimension, Quantity, QuantityError};
pub use tolerances::{ANGULAR_TOLERANCE_RAD, LENGTH_TOLERANCE_CM};
