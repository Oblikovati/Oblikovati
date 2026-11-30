// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-relationship-placement`.
use super::assembly_constraint_dialog::{
    PLACE_CONSTRAINT_TITLE, ac_state, dispatch_constraint, stage_and_open_rigid_separated,
};
use super::assembly_joint_dialog::{aj_state, dispatch_joint};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiAssemblyJointAction, GuiJointMode,
};

const PLACE_JOINT_TITLE: &str = "Place Joint";

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative `extrusion/extrusion-rect-8mm.opd` component staged"
)]
fn given_rigid_separated_staged(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(
        browser.occurrences.len(),
        2,
        "expected two component occurrences in rigid-assembly-separated-relative-candidate.oad"
    );
    assert!(
        browser.occurrences[0].grounded && !browser.occurrences[1].grounded,
        "expected first occurrence grounded and second occurrence movable"
    );
}

#[then(regex = r#"^the (Place Constraint|Place Joint) opens$"#)]
fn then_placement_window_opens(world: &mut ApplicationWorld, window: String) {
    match window.as_str() {
        "Place Constraint" => {
            let dialog = ac_state(world)
                .dialog
                .expect("expected Place Constraint dialog to be open");
            assert_eq!(dialog.mode, GuiAssemblyConstraintMode::Place);
            assert!(
                diagnostics::window_geometry(PLACE_CONSTRAINT_TITLE).is_some(),
                "expected Place Constraint native window to be rendered"
            );
            assert!(
                aj_state(world).dialog.is_none(),
                "expected Place Joint to remain closed while Place Constraint is open"
            );
        }
        "Place Joint" => {
            let dialog = aj_state(world)
                .dialog
                .expect("expected Place Joint dialog to be open");
            assert_eq!(dialog.mode, GuiJointMode::Place);
            assert!(
                diagnostics::window_geometry(PLACE_JOINT_TITLE).is_some(),
                "expected Place Joint native window to be rendered"
            );
            assert!(
                ac_state(world).dialog.is_none(),
                "expected Place Constraint to remain closed while Place Joint is open"
            );
        }
        other => panic!("unexpected placement window: {other}"),
    }
}

#[then(regex = r#"^the command requests the first (geometry to constrain|component origin)$"#)]
fn then_command_requests_first_reference(world: &mut ApplicationWorld, reference: String) {
    let status_bar: String = world
        .window_text("##status-bar")
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    match reference.as_str() {
        "geometry to constrain" => {
            let dialog = ac_state(world)
                .dialog
                .expect("expected Place Constraint dialog open");
            assert_eq!(dialog.active_selector, 0);
            let prompt = dialog.status_prompt.to_ascii_lowercase();
            assert!(
                prompt.contains("first geometry"),
                "expected constraint prompt for first geometry, got: {}",
                dialog.status_prompt
            );
            assert!(
                status_bar.contains("firstgeometry"),
                "expected status bar to request first geometry, got: {status_bar}"
            );
        }
        "component origin" => {
            let dialog = aj_state(world)
                .dialog
                .expect("expected Place Joint dialog open");
            assert_eq!(dialog.active_selector, 0);
            let prompt = dialog.status_prompt.to_ascii_lowercase();
            assert!(
                prompt.contains("origin") && prompt.contains("first"),
                "expected joint prompt for first component origin, got: {}",
                dialog.status_prompt
            );
            assert!(
                status_bar.contains("origin") && status_bar.contains("first"),
                "expected status bar to request first component origin, got: {status_bar}"
            );
        }
        other => panic!("unexpected placement reference: {other}"),
    }
}

#[when("the user cancels the placement")]
fn when_user_cancels_placement(world: &mut ApplicationWorld) {
    if ac_state(world).dialog.is_some() {
        dispatch_constraint(world, GuiAssemblyConstraintAction::Close);
    } else if aj_state(world).dialog.is_some() {
        dispatch_joint(world, GuiAssemblyJointAction::Close);
    } else {
        panic!("expected either Place Constraint or Place Joint to be open before cancelling");
    }
}

#[then("the placement window closes and the command status returns to Ready")]
fn then_placement_closes_ready(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    assert!(ac.dialog.is_none(), "expected Place Constraint closed");
    assert!(ac.conflict.is_none(), "expected constraint conflict closed");
    let aj = aj_state(world);
    assert!(aj.dialog.is_none(), "expected Place Joint closed");
    assert!(aj.conflict.is_none(), "expected joint conflict closed");
    assert!(
        diagnostics::window_geometry(PLACE_CONSTRAINT_TITLE).is_none(),
        "expected Place Constraint native window to be closed"
    );
    assert!(
        diagnostics::window_geometry(PLACE_JOINT_TITLE).is_none(),
        "expected Place Joint native window to be closed"
    );
    let status_bar = world.window_text("##status-bar");
    assert!(
        status_bar.contains("Ready"),
        "expected command status to return to Ready, got: {status_bar}"
    );
}

#[then("both existing component occurrences remain visible")]
fn then_both_occurrences_remain_visible(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(
        browser.occurrences.len(),
        2,
        "expected both component occurrences to remain in the assembly"
    );
    for occ in &browser.occurrences {
        assert!(
            !occ.hidden && !occ.suppressed,
            "expected occurrence {} to remain visible and unsuppressed",
            occ.name
        );
    }
    let capture = capture_framebuffer(&mut world.app().window.native);
    assert!(
        observe_orientation_solid(&capture).is_some(),
        "expected visible shaded component occurrences in the assembly viewport"
    );
}
