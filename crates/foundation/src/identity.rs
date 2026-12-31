// SPDX-License-Identifier: GPL-2.0-only
//! Document-scoped identity and persistent reference envelopes.

mod checked_parent;
mod derived;
#[cfg(test)]
mod derived_tests;
mod envelope;
mod file;
mod occurrence_ref;
mod record;
mod semantic;
mod source;

pub(crate) use crate::guid::DocumentGuid;
pub use checked_parent::CheckedParent;
pub(crate) use derived::check_topology_name;
pub use derived::{DerivedReferenceName, topology_reference_document};
pub use envelope::{ReferenceEnvelope, ReferenceEnvelopeError, ReferenceScheme};
pub use file::{FileIdentity, RecipeDigest};
pub use occurrence_ref::OccurrencePath;
pub use record::FileIdentityRecord;
pub use semantic::SemanticReferenceName;
pub(crate) use semantic::family::SemanticFamilies;
pub use source::{GuidSource, IdentityTransitionError, SystemGuidSource};
