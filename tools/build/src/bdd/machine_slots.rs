// SPDX-License-Identifier: GPL-2.0-only
//! The limit for the live scenarios of all worktrees on this machine (#4429).
//!
//! `crates/bdd-core/src/machine_slots.rs` takes a slot for each scenario. This module only tells it
//! where the slots are, in the Git folder that all worktrees share.

use crate::env::git_common_dir;
use std::path::Path;

const COUNT: &str = "OBK_BDD_SLOTS";

/// The variables for the live tests. No Git folder means no limit.
pub(super) fn slot_variables(
    root: &Path,
    environment: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let Some(common) = git_common_dir(root) else {
        return Vec::new();
    };
    let folder = common.join("oblikovati-bdd-slots");
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let count = environment(COUNT).unwrap_or_else(|| default_slots(cores).to_string());
    vec![
        (
            "OBK_BDD_SLOTS_DIR".into(),
            folder.to_string_lossy().into_owned(),
        ),
        (COUNT.into(), count),
    ]
}

/// One live application and its software renderer keep about two cores busy.
pub(super) fn default_slots(cores: usize) -> usize {
    (cores / 2).max(1)
}

#[cfg(test)]
#[path = "machine_slots_tests.rs"]
mod tests;
