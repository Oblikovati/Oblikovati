// SPDX-License-Identifier: GPL-2.0-only

//! Document-scoped recipe identity, independent of session IDs and geometry.

mod bindings;
mod datum_ref;
mod derived;
mod occurrence_ref;
mod prism_name;
mod semantic;
pub use bindings::{ExactReferenceBindings, PreparedExactReferenceBindings};
pub use datum_ref::{DATUM_REF_V2_PREFIX, DatumReference};
pub use derived::{DerivedReferenceName, topology_reference_document};
pub use oblikovati_foundation::{
    DocumentGuid, DocumentGuidError, RecipeIdAllocator, RecipeIdError, SketchReferenceUuid,
};
pub use occurrence_ref::{OCCURRENCE_REF_V1_PREFIX, OccurrencePath, OccurrenceReference};
pub use prism_name::{
    SketchPrismReferenceRole, sketch_prism_output_reference_name, sketch_prism_reference_name,
};
pub use semantic::SemanticReferenceName;
mod envelope;
mod file;
mod record;
mod source;
mod workspace;
pub use envelope::{ReferenceEnvelope, ReferenceEnvelopeError, ReferenceScheme};
pub use file::{FileIdentity, RecipeDigest};
pub use record::{FileIdentityRecord, IdentityRecordError};
pub use source::{GuidSource, IdentityTransitionError, SystemGuidSource};
pub use workspace::{
    DocumentIdentityIndex, DocumentSaveError, DocumentSaveTarget, IdentityRegistration,
    IdentityRegistrationError,
};
