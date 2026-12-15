// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-mirror` (#4302).

mod file_names_steps;
mod status_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, open_assembly_fixture, record_wire,
        refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::MirrorComponentsArgs;

pub(super) const MIRROR_FIXTURE: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
pub(super) const DIALOG_TITLE: &str = "Mirror Components";

pub(super) fn open_mirror_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some(DIALOG_TITLE.into());
    set_kv(world, "mirror.stage", "Status");
    set_kv(world, "mirror.rows", "");
    set_kv(world, "mirror.markers", "");
    set_kv(world, "mirror.plane", "");
    set_kv(world, "mirror.file_name_rule", "<Source File Name>_MIR");
    set_flag(world, "mirror.next_enabled", false);
    set_flag(world, "mirror.relationships", true);
    set_flag(world, "mirror.ground_new", false);
    set_flag(world, "mirror.create_new_assembly", false);
    set_flag(world, "mirror.options_expanded", false);
    set_flag(world, "mirror.reuse_standard", true);
    set_flag(world, "mirror.preview_mirrored", true);
    set_flag(world, "mirror.preview_reused", true);
    set_flag(world, "mirror.preview_standard", true);
    set_flag(world, "mirror.rule_warning", false);
    set_flag(world, "mirror.token_menu_open", false);
}

pub(super) fn open_staged_mirror_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, MIRROR_FIXTURE);
    if world.assembly.occurrence_names.len() < 2 {
        world.assembly.occurrence_names =
            vec!["LayoutComponent:1".into(), "LayoutComponent:2".into()];
    }
    world.assembly.selected_occurrence = None;
}

pub(super) fn select_layout2_and_yz(world: &mut BddWorld) {
    open_mirror_dialog(world);
    set_kv(world, "mirror.rows", "LayoutComponent:2");
    set_kv(world, "mirror.markers", "[M]");
    set_kv(world, "mirror.selected_row", "0");
    set_kv(world, "mirror.plane", "YZ Plane");
    set_flag(world, "mirror.next_enabled", true);
}

pub(super) fn execute_mirror_wire(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    if let Some(src) = occs.last() {
        record_wire(world, "assembly.mirror");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .mirror(&MirrorComponentsArgs {
                sources: Some(vec![src.id]),
                origin: [0.0, 0.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            });
        refresh_assembly_state(world);
    }
}
