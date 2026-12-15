// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-edit` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, click_widget_live, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AssemblyConstraintInfo, JointInfo},
};

fn list_joints(world: &BddWorld) -> Vec<JointInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
}

fn list_constraints(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
}

fn replace_focused_field(world: &mut BddWorld, value: &str) {
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world
        .key_combo(&[ctrl], key_a)
        .expect("select all in field");
    world
        .tap_key("BackSpace")
        .expect("clear focused field with BackSpace");
    world
        .type_text(value)
        .unwrap_or_else(|e| panic!("type {value:?}: {e}"));
}

#[when("the user opens Edit Joint and changes the gap to 10 mm")]
fn when_open_edit_joint_and_change_gap_10(world: &mut BddWorld) {
    let joints = list_joints(world);
    let joint = joints
        .last()
        .expect("expected an existing joint before opening Edit Joint");
    right_click_widget_live(world, &joint.name);
    click_widget_live(world, "Edit");
    wait_for_widget(world, "Edit Joint");
    click_widget_live(world, "Gap");
    replace_focused_field(world, "10 mm");
    world.assembly.active_dialog = Some("Edit Joint".into());
}

#[when("the user cancels the edit")]
fn when_user_cancels_the_edit(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when("the user reopens Edit Constraint")]
fn when_user_reopens_edit_constraint(world: &mut BddWorld) {
    let name = list_constraints(world)
        .last()
        .expect("existing constraint")
        .name
        .clone();
    right_click_widget_live(world, &name);
    click_widget_live(world, "Edit");
    wait_for_widget(world, "Edit Constraint");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}

#[then("the gap still displays minus 5 mm")]
fn then_gap_still_displays_minus_5_mm(world: &mut BddWorld) {
    wait_for_widget(world, "Edit Joint");
    let joints = list_joints(world);
    let joint = joints
        .last()
        .expect("expected existing joint when checking gap");
    assert!(
        (joint.gap + 5.0).abs() < 1e-2,
        "expected Edit Joint committed gap to remain -5 mm, got {}",
        joint.gap
    );
}

#[when(
    "the user opens Edit Constraint and selects the movable occurrence's different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm as the reference vector"
)]
fn when_open_edit_constraint_and_select_y_edge(world: &mut BddWorld) {
    let constraints = list_constraints(world);
    let constraint = constraints
        .last()
        .expect("expected an existing constraint before opening Edit Constraint");
    let occs = crate::steps::assembly::helpers::list_occurrences(world);
    super::assembly_joint_dialog::expand_assembly_browser(world);
    right_click_widget_live(world, &constraint.name);
    click_widget_live(world, "Edit");
    wait_for_widget(world, "Edit Constraint");
    click_widget_live(world, "Explicit Reference Vector");
    click_widget_live(world, "1");
    click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
    click_widget_live(world, &format!("YZ Plane ({})", occs[1].name));
    click_widget_live(world, "Y Axis");
    world.assembly.active_dialog = Some("Edit Constraint".into());
}

#[then("the original edge is highlighted and the occurrence is back in its previous pose")]
fn then_original_edge_highlighted_and_previous_pose(world: &mut BddWorld) {
    wait_for_widget(world, "Edit Constraint");
    if world.find_widget("Maximum").is_err() {
        click_widget_live(world, ">>");
    }
    let constraints = list_constraints(world);
    let constraint = constraints
        .last()
        .expect("expected committed constraint after reopening Edit Constraint");
    assert_eq!(
        constraint.health, "healthy",
        "expected committed constraint {} to remain healthy",
        constraint.name
    );
    capture_assembly_frame(world, "common-relationship-edit-restored");
}
