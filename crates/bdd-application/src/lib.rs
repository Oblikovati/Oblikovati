// SPDX-License-Identifier: GPL-2.0-only
//! The steps of the live application scenarios (#4429).
//!
//! `crates/bdd` connects all areas and runs the scenarios.
#![cfg_attr(test, allow(unused_crate_dependencies))]

pub mod steps;

use oblikovati_bdd_core::{
    BddArea, KEYSYM_CONTROL_L, a11y, ascii_to_keysym, input, input_actions, input_platform,
    mm_point, wait, world, world_widgets,
};
#[cfg(target_os = "linux")]
use oblikovati_bdd_core::{input_windows, interpolate_drag_points};
