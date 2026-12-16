// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-in-place-component` (#4302).

mod given_steps;
mod then_props_bom_steps;
mod then_steps;
mod when_steps;

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, record_wire,
        refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddVirtualArgs;

pub(super) const BLANK_ASSEMBLY_FIXTURE: &str = "fixtures/cad/blank-metric-assembly.oad";
pub(super) const CREATE_DIALOG: &str = "Create In-Place Component";

pub(super) fn open_create_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("New Component Name").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Create");
    let _ = wait_for_widget(world, "New Component Name");
    world.assembly.active_dialog = Some(CREATE_DIALOG.into());
}

pub(super) fn create_virtual_component(
    world: &mut BddWorld,
    name: &str,
    bom_structure: Option<&str>,
) {
    ensure_assembly_document(world);
    record_wire(world, "assembly.addVirtual");
    world
        .client()
        .expect("wire client")
        .assembly()
        .add_virtual(&AddVirtualArgs {
            name: name.into(),
            part_number: name.into(),
            structure: bom_structure.unwrap_or("normal").to_lowercase(),
            ..Default::default()
        })
        .expect("assembly.addVirtual should succeed");
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}

pub(super) fn pick_assembly_xy_plane(world: &mut BddWorld) {
    if world.find_widget("XY Plane").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
    }
    let _ = click_widget_live(world, "XY Plane");
    refresh_assembly_state(world);
}

pub(super) fn choose_return(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return");
    assert_widget_absent(world, "Return");
    refresh_assembly_state(world);
}
