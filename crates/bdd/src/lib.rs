// SPDX-License-Identifier: GPL-2.0-only
//! Black-box BDD runner for Oblikovati: it connects the steps of all areas (#4429).
//!
//! The steps of an area are in its own crate, for example crates/bdd-sketch, and the application
//! driver is in crates/bdd-core. A scenario can use the steps of each area, thus the tests of this
//! crate link all of them.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub use oblikovati_bdd_core::*;

use oblikovati_bdd_application as _;
use oblikovati_bdd_assembly as _;
use oblikovati_bdd_drawing as _;
use oblikovati_bdd_part as _;
use oblikovati_bdd_sketch as _;
use oblikovati_bdd_sketch3d as _;
use oblikovati_bdd_surface as _;

#[cfg(test)]
mod binding_tests;
