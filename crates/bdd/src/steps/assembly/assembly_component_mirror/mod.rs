// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-mirror` (#4302).

mod file_names_steps;
mod status_steps;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        record_wire, refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::MirrorComponentsArgs;

pub(super) const MIRROR_FIXTURE: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
pub(super) const DIALOG_TITLE: &str = "Mirror Components";

pub(super) fn open_mirror_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Mirror Plane").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Mirror");
    let _ = wait_for_widget(world, "Mirror Plane");
    world.assembly.active_dialog = Some(DIALOG_TITLE.into());
}

pub(super) fn open_staged_mirror_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, MIRROR_FIXTURE);
    assert!(
        list_occurrences(world).len() >= 2,
        "expected staged mirror assembly fixture to contain at least 2 occurrences"
    );
    world.assembly.selected_occurrence = None;
}

pub(super) fn select_layout2_and_yz(world: &mut BddWorld) {
    open_mirror_dialog(world);
    let _ = click_widget_live(world, "LayoutComponent:2");
    let _ = wait_for_widget(world, "[M]");
    let _ = click_widget_live(world, "YZ Plane");
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
}

pub(super) fn execute_mirror_wire(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let src = occs
        .last()
        .expect("expected at least one occurrence to mirror");
    record_wire(world, "assembly.mirror");
    world
        .client()
        .expect("wire client")
        .assembly()
        .mirror(&MirrorComponentsArgs {
            sources: Some(vec![src.id]),
            origin: [0.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        })
        .expect("assembly.mirror should succeed");
    refresh_assembly_state(world);
}
