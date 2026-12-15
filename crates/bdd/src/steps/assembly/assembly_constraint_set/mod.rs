// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-constraint-set` (#4302).

mod steps_given;
mod steps_then;
mod steps_when;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, double_click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, record_wire, refresh_assembly_state, right_click_widget_live,
        wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, AssemblyConstraintInfo, AssemblyHealthResult, ConstraintGeomRef},
};

pub(super) fn list_constraints(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
}

pub(super) fn list_flushes(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    list_constraints(world)
        .into_iter()
        .filter(|c| c.type_.eq_ignore_ascii_case("flush"))
        .collect()
}

pub(super) fn solve_health(world: &mut BddWorld) -> AssemblyHealthResult {
    record_wire(world, "assemblyConstraints.solve");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .solve(&EmptyObject::default())
        .expect("assemblyConstraints.solve should succeed")
}

pub(super) fn sync_relationships(world: &mut BddWorld) {
    let names: Vec<String> = list_constraints(world)
        .into_iter()
        .map(|c| c.name)
        .collect();
    world.assembly.relationship_names = names;
    refresh_assembly_state(world);
}

pub(super) fn open_constraint_set_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    click_widget_live(world, "Constraint Set");
    world.assembly.active_dialog = Some("Place Constraint".into());
}

pub(super) fn open_staged_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

pub(super) fn add_three_flushes_wire(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let a = occs.first().expect("first occurrence").id;
    let b = occs.get(1).expect("second occurrence").id;
    for plane in ["XY Plane", "YZ Plane", "XZ Plane"] {
        add_single_flush_wire(world, a, b, plane, 0.0);
    }
    sync_relationships(world);
}

fn add_single_flush_wire(world: &mut BddWorld, a: u64, b: u64, plane: &str, offset: f64) {
    record_wire(world, "assemblyConstraints.addFlush");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: plane.to_owned(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: plane.to_owned(),
            },
            offset,
        })
        .unwrap_or_else(|e| panic!("assemblyConstraints.addFlush({plane}): {e}"));
}

pub(super) fn flush_name_at(world: &BddWorld, idx: usize) -> String {
    let flushes = list_flushes(world);
    flushes
        .get(idx)
        .unwrap_or_else(|| panic!("expected Flush at index {idx}, found {}", flushes.len()))
        .name
        .clone()
}

pub(super) fn open_flush_edit_at(world: &mut BddWorld, idx: usize) {
    let name = flush_name_at(world, idx);
    double_click_widget_live(world, &name);
    wait_for_widget(world, "Edit Constraint");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}

pub(super) fn toggle_flush_suppress_menu(world: &mut BddWorld, idx: usize) {
    let name = flush_name_at(world, idx);
    right_click_widget_live(world, &name);
    click_widget_live(world, "Suppress");
    sync_relationships(world);
}

pub(super) fn enter_text_in_widget(world: &mut BddWorld, widget: &str, text: &str) {
    click_widget_live(world, widget);
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {widget:?}: {e}"));
    world
        .tap_key("Return")
        .unwrap_or_else(|e| panic!("confirm {widget:?} with Return: {e}"));
}

pub(super) fn click_viewport_center(world: &mut BddWorld) {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds required for viewport click")
        .center();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click viewport center {center:?}: {e}"));
}
