// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-saving` (#4302).

mod existing_steps;
mod preview_steps;
mod steps;

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, get_kv, list_occurrences, refresh_assembly_state, set_kv,
    },
    world::BddWorld,
};

pub(super) fn expect_occurrences_visible(world: &mut BddWorld, expected: usize) {
    refresh_assembly_state(world);
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        expected,
        "expected {expected} component occurrences, got {}",
        occs.len()
    );
    assert!(
        occs.iter().all(|o| o.visible && !o.suppressed),
        "expected all {expected} occurrences visible and unsuppressed"
    );
    capture_assembly_frame(world, "assembly-saving-visible");
}

pub(super) fn saved_assembly_path(world: &BddWorld) -> String {
    get_kv(world, "saving.saved_path")
        .unwrap_or_else(|| panic!("expected saved assembly path recorded in world"))
        .to_owned()
}

pub(super) fn record_saved_path(world: &mut BddWorld, path: &std::path::Path) {
    set_kv(
        world,
        "saving.saved_path",
        path.to_string_lossy().into_owned(),
    );
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        set_kv(world, "saving.saved_file_name", name);
    }
}
