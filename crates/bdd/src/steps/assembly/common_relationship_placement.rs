// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-placement` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, list_occurrences,
        open_assembly_fixture, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative `extrusion/extrusion-rect-8mm.opd` component staged"
)]
fn given_rigid_separated_staged(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected two component occurrences in rigid-assembly-separated-relative-candidate.oad"
    );
    assert!(
        occs[0].grounded && !occs[1].grounded,
        "expected first occurrence grounded and second occurrence movable"
    );
}

#[then(regex = r#"^the (Place Constraint|Place Joint) opens$"#)]
fn then_placement_window_opens(world: &mut BddWorld, window: String) {
    let other = match window.as_str() {
        "Place Constraint" => "Place Joint",
        "Place Joint" => "Place Constraint",
        other => panic!("unexpected placement window: {other}"),
    };
    wait_for_widget(world, &window);
    assert_widget_absent(world, other);
    world.assembly.active_dialog = Some(window);
}

#[then(regex = r#"^the command requests the first (geometry to constrain|component origin)$"#)]
fn then_command_requests_first_reference(world: &mut BddWorld, reference: String) {
    let (dialog, selector) = match reference.as_str() {
        "geometry to constrain" => ("Place Constraint", "Select 1"),
        "component origin" => ("Place Joint", "Origin 1"),
        other => panic!("unexpected placement reference: {other}"),
    };
    wait_for_widget(world, dialog);
    let node = wait_for_widget(world, selector);
    assert!(
        node.enabled,
        "expected first selector {selector:?} enabled in {dialog:?}"
    );
}

#[when("the user cancels the placement")]
fn when_user_cancels_placement(world: &mut BddWorld) {
    let active = world
        .assembly
        .active_dialog
        .as_deref()
        .expect("expected Place Constraint or Place Joint open before cancelling");
    wait_for_widget(world, active);
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[then("the placement window closes and the command status returns to Ready")]
fn then_placement_closes_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Constraint");
    assert_widget_absent(world, "Place Joint");
    wait_for_widget(world, "Ready");
}

#[then("both existing component occurrences remain visible")]
fn then_both_occurrences_remain_visible(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert_eq!(
        occs.len(),
        2,
        "expected both component occurrences to remain in the assembly"
    );
    for occ in &occs {
        assert!(
            occ.visible && !occ.suppressed,
            "expected occurrence {} to remain visible and unsuppressed",
            occ.name
        );
    }
    capture_assembly_frame(world, "common-relationship-placement-visible");
}
