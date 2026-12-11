// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Assembly Cucumber steps migrated from `crates/bdd-legacy/tests/assembly/` (#4302).

pub mod driver;
pub mod driver_ops;
pub mod driver_relations;
pub mod step_support;

mod bom_simplify;
mod browser_placement;
mod constraints;
mod copy_mirror_pattern;
mod doc_basics;
mod doc_saving;
mod in_place_joints;
mod occurrences;
mod parity_browser_occ;
mod parity_constraints_a;
mod parity_constraints_b;
mod parity_constraints_c;
mod parity_copy_mirror;
mod parity_docs;
mod parity_in_place;
mod parity_joints;
mod parity_pattern_bom;
mod parity_rel_common;
mod parity_simplify;
mod relationships;
