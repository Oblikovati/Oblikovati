// SPDX-License-Identifier: GPL-2.0-only
//! Pure domain foundation: typed IDs, semantic topology keys, dimensional quantities,
//! structured diagnostics, base document contracts, and numerical solver re-exports.

mod diagnostics;
mod document;
mod ids;
mod quantity;
mod topology_keys;
mod vec3;

/// Re-export of the pure numerical constraint solver crate (`oblikovati-solve`).
pub mod solve {
    pub use oblikovati_solve::*;
}

pub use diagnostics::{Defect, Diagnostic, DiagnosticSeverity, DomainError};
pub use document::{
    Document, DocumentBase, DocumentKind, DocumentMetadata, EditHistory, EditTransaction,
    HistoryCheckpoint, PropertyValue, RawPackageSections,
};
pub use ids::{
    DocumentId, FeatureId, OccurrenceId, ParameterId, RecipeIdAllocator, SketchEntityId, SketchId,
};
pub use quantity::{Dimension, Quantity, UnitRegistry};
pub use topology_keys::{
    BodyKey, EdgeKey, FaceKey, ProvenanceKind, ProvenanceRecord, ReferenceKey, VertexKey,
};
pub use vec3::Vec3;
