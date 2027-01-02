// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the live sketch scenarios (#4429).
//!
//! `crates/bdd` connects all areas and runs the scenarios.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod steps;

use oblikovati_bdd_core::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L, a11y, mm_point, named_key_keysym, wait, world,
};
