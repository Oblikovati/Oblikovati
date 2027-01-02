// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the live advanced surfacing scenarios (#4429).
//!
//! `crates/bdd` connects all areas and runs the scenarios.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod steps;

use oblikovati_bdd_core::{KEYSYM_CONTROL_L, a11y, driver, input_actions, mm_point, wait, world};
