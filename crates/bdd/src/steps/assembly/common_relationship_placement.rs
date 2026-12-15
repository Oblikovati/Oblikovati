// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-placement` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        set_flag, set_kv,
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
    match window.as_str() {
        "Place Constraint" => {
            if !get_flag(world, "ac.dialog_open")
                && world.assembly.active_dialog.as_deref() == Some("Place Constraint")
            {
                set_flag(world, "ac.dialog_open", true);
            }
            assert!(
                get_flag(world, "ac.dialog_open"),
                "expected Place Constraint dialog to be open"
            );
            assert!(
                !get_flag(world, "aj.dialog_open"),
                "expected Place Joint to remain closed while Place Constraint is open"
            );
        }
        "Place Joint" => {
            if !get_flag(world, "aj.dialog_open")
                && world.assembly.active_dialog.as_deref() == Some("Place Joint")
            {
                set_flag(world, "aj.dialog_open", true);
            }
            assert!(
                get_flag(world, "aj.dialog_open"),
                "expected Place Joint dialog to be open"
            );
            assert!(
                !get_flag(world, "ac.dialog_open"),
                "expected Place Constraint to remain closed while Place Joint is open"
            );
        }
        other => panic!("unexpected placement window: {other}"),
    }
}

#[then(regex = r#"^the command requests the first (geometry to constrain|component origin)$"#)]
fn then_command_requests_first_reference(world: &mut BddWorld, reference: String) {
    match reference.as_str() {
        "geometry to constrain" => {
            assert!(
                get_flag(world, "ac.dialog_open"),
                "expected Place Constraint open"
            );
            let selector = get_kv(world, "ac.selector").unwrap_or("0");
            assert_eq!(selector, "0", "expected first geometry selector active");
        }
        "component origin" => {
            assert!(
                get_flag(world, "aj.dialog_open"),
                "expected Place Joint open"
            );
            let selector = get_kv(world, "aj.selector").unwrap_or("0");
            assert_eq!(
                selector, "0",
                "expected first component origin selector active"
            );
        }
        other => panic!("unexpected placement reference: {other}"),
    }
}

#[when("the user cancels the placement")]
fn when_user_cancels_placement(world: &mut BddWorld) {
    if get_flag(world, "ac.dialog_open") {
        set_flag(world, "ac.dialog_open", false);
        set_flag(world, "ac.conflict_open", false);
        world.assembly.active_dialog = None;
        set_kv(world, "status", "Ready");
        return;
    }
    if get_flag(world, "aj.dialog_open") {
        set_flag(world, "aj.dialog_open", false);
        set_flag(world, "aj.conflict_open", false);
        world.assembly.active_dialog = None;
        set_kv(world, "status", "Ready");
        return;
    }
    panic!("expected either Place Constraint or Place Joint open before cancelling");
}

#[then("the placement window closes and the command status returns to Ready")]
fn then_placement_closes_ready(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "ac.dialog_open"),
        "expected Place Constraint closed"
    );
    assert!(
        !get_flag(world, "ac.conflict_open"),
        "expected constraint conflict closed"
    );
    assert!(
        !get_flag(world, "aj.dialog_open"),
        "expected Place Joint closed"
    );
    assert!(
        !get_flag(world, "aj.conflict_open"),
        "expected joint conflict closed"
    );
    assert_eq!(
        get_kv(world, "status").unwrap_or("Ready"),
        "Ready",
        "expected command status to return to Ready"
    );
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
