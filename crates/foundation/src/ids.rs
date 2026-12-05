// SPDX-License-Identifier: GPL-2.0-only
//! Typed domain entity identifiers and deterministic one-use ID allocation.

use crate::diagnostics::DomainError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt, str::FromStr};

macro_rules! define_typed_id {
    ($name:ident, $label:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(
            Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(u64);

        impl $name {
            /// Construct a validated positive identifier.
            ///
            /// ```
            /// use oblikovati_foundation::DocumentId;
            /// assert!(DocumentId::try_new(1).is_ok());
            /// assert!(DocumentId::try_new(0).is_err());
            /// ```
            pub fn try_new(raw: u64) -> Result<Self, DomainError> {
                if raw == 0 {
                    return Err(DomainError::invalid_id(
                        $label,
                        "0",
                        "a strictly positive non-zero u64 identifier",
                    ));
                }
                Ok(Self(raw))
            }

            /// Return the underlying positive numeric identifier for wire encoding.
            pub const fn raw(self) -> u64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = DomainError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                let raw = input.trim().parse::<u64>().map_err(|_| {
                    DomainError::invalid_id($label, input, "a positive decimal u64 identifier")
                })?;
                Self::try_new(raw)
            }
        }
    };
}

define_typed_id!(
    DocumentId,
    "DocumentId",
    "Unique identifier for an open or persisted document."
);
define_typed_id!(
    FeatureId,
    "FeatureId",
    "Unique identifier for a parametric feature or datum recipe."
);
define_typed_id!(
    SketchId,
    "SketchId",
    "Unique identifier for a 2D or 3D sketch."
);
define_typed_id!(
    SketchEntityId,
    "SketchEntityId",
    "Unique identifier for a sketch geometry, constraint, or dimension entity."
);
define_typed_id!(
    OccurrenceId,
    "OccurrenceId",
    "Unique identifier for an assembly component occurrence."
);
define_typed_id!(
    ParameterId,
    "ParameterId",
    "Unique identifier for a document parameter."
);

/// Deterministic monotonic ID allocator with one-use reservations and retirement tracking.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecipeIdAllocator {
    next: u64,
    reserved: BTreeSet<u64>,
    retired: BTreeSet<u64>,
}

impl RecipeIdAllocator {
    /// Create a fresh allocator starting at ID 1.
    pub fn new() -> Self {
        Self {
            next: 1,
            reserved: BTreeSet::new(),
            retired: BTreeSet::new(),
        }
    }

    /// Allocate the next unused positive identifier, skipping reserved and retired values.
    pub fn allocate(&mut self) -> u64 {
        let mut candidate = self.next.max(1);
        while self.reserved.contains(&candidate) || self.retired.contains(&candidate) {
            candidate = candidate.saturating_add(1);
        }
        self.next = candidate.saturating_add(1);
        candidate
    }

    /// Reserve a specific positive ID so subsequent allocations skip it.
    pub fn reserve(&mut self, id: u64) -> Result<(), DomainError> {
        if id == 0 {
            return Err(DomainError::invalid_id(
                "RecipeId",
                "0",
                "a strictly positive reservation id",
            ));
        }
        if self.retired.contains(&id) || !self.reserved.insert(id) {
            return Err(DomainError::Duplicate {
                kind: "RecipeId",
                key: id.to_string(),
            });
        }
        Ok(())
    }

    /// Claim a previously reserved ID exactly once, moving it out of the pending set.
    pub fn claim_reserved(&mut self, id: u64) -> Result<u64, DomainError> {
        if !self.reserved.remove(&id) {
            return Err(DomainError::NotFound {
                kind: "ReservedRecipeId",
                key: id.to_string(),
            });
        }
        Ok(id)
    }

    /// Permanently retire an ID so neither allocation nor reservation can reuse it.
    pub fn retire(&mut self, id: u64) {
        if id > 0 {
            self.reserved.remove(&id);
            self.retired.insert(id);
            if id >= self.next {
                self.next = id.saturating_add(1);
            }
        }
    }

    /// Record an already-existing ID loaded from a persisted document.
    pub fn observe_existing(&mut self, id: u64) {
        if id >= self.next {
            self.next = id.saturating_add(1);
        }
    }

    pub fn is_retired(&self, id: u64) -> bool {
        self.retired.contains(&id)
    }

    pub fn next_hint(&self) -> u64 {
        self.next.max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_ids_reject_zero_and_parse_valid_wire_strings() {
        assert!(DocumentId::try_new(0).is_err());
        assert!(FeatureId::from_str("abc").is_err());
        assert!(SketchId::from_str("0").is_err());
        let doc = DocumentId::from_str(" 42 ").unwrap();
        assert_eq!(doc.raw(), 42);
        assert_eq!(doc.to_string(), "42");
        assert_eq!(SketchEntityId::try_new(7).unwrap().raw(), 7);
        assert_eq!(OccurrenceId::try_new(9).unwrap().raw(), 9);
        assert_eq!(ParameterId::try_new(11).unwrap().raw(), 11);
    }

    #[test]
    fn allocator_honors_one_use_reservations_and_retirements() {
        let mut alloc = RecipeIdAllocator::new();
        assert_eq!(alloc.allocate(), 1);
        alloc.reserve(2).unwrap();
        assert!(alloc.reserve(2).is_err());
        assert!(alloc.reserve(0).is_err());
        assert_eq!(alloc.allocate(), 3);
        assert_eq!(alloc.claim_reserved(2).unwrap(), 2);
        assert!(alloc.claim_reserved(2).is_err());
        alloc.retire(4);
        assert!(alloc.is_retired(4));
        assert!(alloc.reserve(4).is_err());
        assert_eq!(alloc.allocate(), 5);
        alloc.observe_existing(20);
        assert_eq!(alloc.next_hint(), 21);
        assert_eq!(alloc.allocate(), 21);
    }
}
