// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-assembly` Bounded Context: `AssemblyDocument` Aggregate Root,
//! occurrence tree & patterns, Express/Full snapshot evaluation, and FeatureSlices.

mod document;
mod eval;
mod slices;
mod wire;

pub use document::{
    AssemblyDocument, LoadMode, Occurrence, OccurrencePattern, OccurrenceTransform,
    PatternArrangement,
};
pub use eval::{
    AssemblyEvaluationService, ComponentSnapshot, EvaluatedAssembly, EvaluatedOccurrence,
};
pub use slices::{
    AssemblyCommandKind, AssemblyCommandSlice, assembly_command_slice, register_assembly_commands,
};
pub use wire::{assembly_wire_methods, dispatch_assembly_wire};
