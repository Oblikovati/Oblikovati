// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the live solid model scenarios (#4429).
//!
//! `crates/bdd` connects all areas and runs the scenarios.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod steps;

use oblikovati_bdd_core::{
    A11yNode, BddArea, KEYSYM_SHIFT_L, KEYSYM_TAB, a11y, driver, mm_point, run_folder, wait, world,
};
