// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-document-saving` (#4302).

mod existing_steps;
mod preview_steps;
mod steps;

use crate::{
    steps::assembly::helpers::{capture_assembly_frame, list_occurrences, refresh_assembly_state},
    world::BddWorld,
};
use oblikovati_api::wire::DocumentInfo;
use std::path::PathBuf;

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

pub(super) fn clean_save_dir(world: &BddWorld) -> PathBuf {
    world
        .scratch_dir
        .as_ref()
        .map(|t| t.path().join("clean-assembly-save"))
        .unwrap_or_else(|| std::env::temp_dir().join("clean-assembly-save"))
}

pub(super) fn proposed_save_name(world: &BddWorld) -> String {
    let raw = world
        .shell
        .active_document_name
        .as_deref()
        .unwrap_or("Assembly1");
    if raw.ends_with(".oad") {
        raw.to_owned()
    } else {
        format!("{raw}.oad")
    }
}

pub(super) fn saved_assembly_path(world: &BddWorld) -> PathBuf {
    let clean_target = clean_save_dir(world).join(proposed_save_name(world));
    if clean_target.is_file() {
        return clean_target;
    }
    if let Some(dir) = world.scratch_dir.as_ref() {
        let single = dir.path().join("fixtures/cad/single-occurrence.oad");
        if single.is_file() {
            return single;
        }
        let two = dir
            .path()
            .join("fixtures/cad/suppression-two-occurrences.oad");
        if two.is_file() {
            return two;
        }
    }
    clean_target
}

pub(super) fn active_doc_wire(world: &BddWorld) -> DocumentInfo {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
        .into_iter()
        .find(|d| d.active)
        .expect("expected an active document")
}
