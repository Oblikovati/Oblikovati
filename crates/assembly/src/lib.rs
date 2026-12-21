// SPDX-License-Identifier: GPL-2.0-only
//! Assembly Bounded Context: encapsulated `AssemblyDocument` aggregate root, immutable
//! `EvaluatedPart` / `EvaluatedAssembly` evaluation, Express cached-mesh validation,
//! backward-compatible `.opd` `AssemblyCodec`, and `FeatureSlice` command registry.

mod assembly;
mod assembly_bom;
mod assembly_constraint;
mod assembly_copy;
mod assembly_in_place;
mod assembly_joint;
mod assembly_mirror;
mod assembly_pattern;
#[cfg(test)]
mod bc_tests;
mod codec;
#[cfg(test)]
mod coverage_tests;
mod document;
mod document_ops;
mod eval;
mod express;
mod slices;
#[cfg(test)]
mod slices_tests;
mod tolerances;

// --- Narrow Public Bounded-Context Facade (19 items <= 30 ceiling) ---
pub use assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};
pub use assembly_bom::{BomRow, BomViewTab};
pub use assembly_in_place::effective_bom_structure;
pub use assembly_joint::AssemblyJointRecipe;
pub use assembly_pattern::AssemblyPatternRecipe;
pub use codec::AssemblyCodec;
pub use document::{AssemblyDocument, OccurrenceAssetOverride, identity_transform};
pub use eval::{
    AssemblyEvaluationService, ComponentSnapshot, ComponentSnapshotRegistry, EvaluatedAssembly,
    EvaluatedOccurrence, compose_placements,
};
pub use express::{
    AssemblyLoadMode, AssemblySourceRecord, ExpressSourceState, SavedAssemblyTriangle,
    SavedAssemblyView,
};
pub use slices::{
    ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS, AssemblyCommandKind, AssemblyCommandSlice,
};

/// Temporary narrow bridge for legacy horizontal crates (`model`, `persistence`, `session`)
/// during the M50 Strangler-Fig cutover; forbidden in all non-legacy crates by `archguard`.
#[doc(hidden)]
pub mod legacy {
    pub mod assembly {
        pub use crate::assembly::*;
    }
    pub mod assembly_bom {
        pub use crate::assembly_bom::*;
    }
    pub mod assembly_constraint {
        pub use crate::assembly_constraint::*;
    }
    pub mod assembly_copy {
        pub use crate::assembly_copy::*;
    }
    pub mod assembly_in_place {
        pub use crate::assembly_in_place::*;
    }
    pub mod assembly_joint {
        pub use crate::assembly_joint::*;
    }
    pub mod assembly_mirror {
        pub use crate::assembly_mirror::*;
    }
    pub mod assembly_pattern {
        pub use crate::assembly_pattern::*;
    }
}
