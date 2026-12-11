// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Assembly Cucumber steps migrated from `crates/bdd-legacy/tests/assembly/` (#4302).

pub mod driver;
pub mod driver_ops;
pub mod driver_relations;

mod bom_simplify;
mod browser_placement;
mod constraints;
mod copy_mirror_pattern;
mod doc_basics;
mod doc_saving;
mod in_place_joints;
mod occurrences;
mod relationships;
