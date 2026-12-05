// SPDX-License-Identifier: GPL-2.0-only
//! Document-scoped identity, persistent reference envelopes, and workspace identity index.

mod derived;
mod envelope;
mod file;
mod occurrence_ref;
mod record;
mod semantic;
mod source;
mod workspace;

pub(crate) use crate::guid::DocumentGuid;
pub use derived::{DerivedReferenceName, topology_reference_document};
pub use envelope::{ReferenceEnvelope, ReferenceEnvelopeError, ReferenceScheme};
pub use file::{FileIdentity, RecipeDigest};
pub use occurrence_ref::{OCCURRENCE_REF_V1_PREFIX, OccurrencePath, OccurrenceReference};
pub use record::{FileIdentityRecord, IdentityRecordError};
pub use semantic::SemanticReferenceName;
pub use source::{GuidSource, IdentityTransitionError, SystemGuidSource};
pub use workspace::{
    DocumentIdentityIndex, DocumentSaveError, DocumentSaveTarget, IdentityRegistration,
    IdentityRegistrationError,
};
