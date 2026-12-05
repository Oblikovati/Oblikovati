// SPDX-License-Identifier: GPL-2.0-only
//! Document-scoped recipe identity: pure identity types live in `oblikovati-foundation`,
//! while feature/history-coupled helpers stay here during the M50 strangler migration.

mod bindings;
mod datum_ref;
mod prism_name;

pub use bindings::{ExactReferenceBindings, PreparedExactReferenceBindings};
pub use datum_ref::{DATUM_REF_V2_PREFIX, DatumReference};
pub use oblikovati_foundation::{
    DerivedReferenceName, DocumentGuid, DocumentGuidError, DocumentIdentityIndex,
    DocumentSaveError, DocumentSaveTarget, FileIdentity, FileIdentityRecord, GuidSource,
    IdentityRecordError, IdentityRegistration, IdentityRegistrationError, IdentityTransitionError,
    OCCURRENCE_REF_V1_PREFIX, OccurrencePath, OccurrenceReference, RecipeDigest, RecipeIdAllocator,
    RecipeIdError, ReferenceEnvelope, ReferenceEnvelopeError, ReferenceScheme,
    SemanticReferenceName, SketchReferenceUuid, SystemGuidSource, topology_reference_document,
};
pub use prism_name::{
    SketchPrismReferenceRole, sketch_prism_output_reference_name, sketch_prism_reference_name,
};
