// SPDX-License-Identifier: GPL-2.0-only
//! Assembly Bounded Context: encapsulated `AssemblyDocument` aggregate root, immutable
//! `EvaluatedPart` / `EvaluatedAssembly` evaluation, Express cached-mesh validation,
//! backward-compatible `.opd` `AssemblyCodec`, and `FeatureSlice` command registry.

mod assembly;
mod assembly_constraint;
mod assembly_in_place;
mod assembly_joint;
mod assembly_pattern;
#[cfg(test)]
mod bc_tests;
mod bill;
mod codec;
#[cfg(test)]
mod coverage_tests;
mod document;
mod document_ops;
mod eval;
mod express;
mod machining;
mod occurrence_frame;
#[cfg(test)]
mod occurrence_frame_tests;
#[cfg(test)]
mod placement_tests;
mod positioning;
#[cfg(test)]
mod saved_lists_tests;
mod slices;
#[cfg(test)]
mod slices_tests;
mod tolerances;
#[cfg(test)]
mod wire_reps_tests;
mod wire_state_codec;

// --- Narrow Public Bounded-Context Facade (16 items <= 30 ceiling) ---
pub use assembly::AssemblyOccurrenceRecipe;
pub use assembly_in_place::{
    default_bom_structure, effective_bom_structure, is_bom_structure_overridden,
};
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
pub use occurrence_frame::inverse_placement;
pub use slices::{
    ASSEMBLY_COMMAND_METHODS, ASSEMBLY_EXTRA_METHODS, AssemblyCommandKind, AssemblyCommandSlice,
    AssemblySources, PatternElement, PatternLayout, PatternRecord, RelationshipChange,
    RelationshipKey, RelationshipRecord, RelationshipRequest,
};
