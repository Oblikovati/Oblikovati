// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the live assembly scenarios (#4429).
//!
//! `crates/bdd` connects all areas and runs the scenarios.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod steps;

#[cfg(not(target_os = "macos"))]
use oblikovati_bdd_core::KEYSYM_ALT_L;
use oblikovati_bdd_core::{
    A11yNode, KEYSYM_CONTROL_L, KEYSYM_SHIFT_L, a11y, driver, input, input_actions,
    named_key_keysym, wait, world, world_state,
};
