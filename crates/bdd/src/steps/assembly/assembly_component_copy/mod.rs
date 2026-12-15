// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-copy` (#4302).

mod exclude_cancel_steps;
mod options_naming_steps;
mod select_place_steps;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};

pub(super) const COPY_FIXTURE: &str =
    "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad";
pub(super) const COPY_DIALOG: &str = "Copy Components";

pub(super) fn open_staged_copy_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, COPY_FIXTURE);
    assert!(
        list_occurrences(world).len() >= 2,
        "expected staged copy assembly fixture to contain at least 2 occurrences"
    );
}

pub(super) fn open_copy_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Copy Components: Status").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Copy");
    let _ = wait_for_widget(world, "Copy Components: Status");
    world.assembly.active_dialog = Some(COPY_DIALOG.into());
}

pub(super) fn select_copy_occurrence(world: &mut BddWorld, name: &str) {
    let _ = click_widget_live(world, name);
    let _ = wait_for_widget(world, "[Blue Copy]");
}

pub(super) fn viewport_center(world: &BddWorld) -> [i16; 2] {
    world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window required for viewport click")
        .center()
}

pub(super) fn finish_viewport_placement(world: &mut BddWorld) {
    let pt = viewport_center(world);
    world
        .click_at(pt)
        .expect("click viewport to place copied components");
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}
