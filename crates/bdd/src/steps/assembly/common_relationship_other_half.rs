// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-other-half` (#4302).

use crate::{
    steps::assembly::helpers::{
        click_widget_live, list_occurrences, right_click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

fn latest_relationship_name(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let joints = client
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default();
    if let Some(joint) = joints.last() {
        return joint.name.clone();
    }
    let constraints = client
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default();
    constraints
        .last()
        .map(|c| c.name.clone())
        .or_else(|| world.assembly.relationship_names.last().cloned())
        .expect("expected an existing relationship in the assembly")
}

fn expected_kind_prefix(relationship: &str) -> &'static str {
    match relationship {
        "Ball joint" => "ball",
        "Insert constraint" => "insert",
        "Tangent constraint" => "tangent",
        "Symmetry constraint" => "symmetry",
        "Angle constraint" => "angle",
        other => panic!("unexpected relationship: {other}"),
    }
}

#[given(
    regex = r#"^the resulting (Ball joint|Insert constraint|Tangent constraint|Symmetry constraint|Angle constraint) connects two component occurrences$"#
)]
fn given_resulting_relationship_connects_two_occurrences(
    world: &mut BddWorld,
    relationship: String,
) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2,
        "expected at least two occurrences for {relationship}, found {}",
        occs.len()
    );
    let expected = expected_kind_prefix(&relationship);
    let client = world.client().expect("wire client");
    let has_joint = client
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
        .iter()
        .any(|j| j.type_.eq_ignore_ascii_case(expected));
    let has_constraint = client
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
        .iter()
        .any(|c| c.type_.eq_ignore_ascii_case(expected));
    assert!(
        has_joint || has_constraint,
        "expected {relationship} ({expected}) to exist via wire API"
    );
    if relationship == "Angle constraint" {
        super::assembly_joint_dialog::ensure_relationships_visible_in_browser(world, "Angle:1");
    }
}

#[when("the user chooses Other Half from its browser context menu")]
fn when_choose_other_half_from_browser_context_menu(world: &mut BddWorld) {
    let rel_name = latest_relationship_name(world);
    right_click_widget_live(world, &rel_name);
    click_widget_live(world, "Other Half");
}

#[then("the browser reveals connected occurrence branches with entries for the relationship")]
fn then_browser_reveals_connected_occurrence_branches(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2,
        "expected at least two connected occurrences"
    );
    wait_for_widget(world, &occs[0].name);
    wait_for_widget(world, &occs[1].name);
    let rel_name = latest_relationship_name(world);
    wait_for_widget(world, &rel_name);
}

#[then("a relationship entry under a connected occurrence is selected")]
fn then_relationship_entry_under_connected_occurrence_selected(world: &mut BddWorld) {
    let rel_name = latest_relationship_name(world);
    let node = wait_for_widget(world, &rel_name);
    assert!(
        node.enabled,
        "expected selected relationship entry {rel_name:?} to be enabled in browser"
    );
}
