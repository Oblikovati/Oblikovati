// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-browser-tree` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_assembly_viewport_unchanged, assert_widget_absent, capture_assembly_frame,
        click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        record_assembly_viewport_baseline, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::{Duration, Instant};

const BRANCH_TIMEOUT: Duration = Duration::from_secs(3);
const BRANCH_POLL: Duration = Duration::from_millis(50);

fn representations_expanded(world: &BddWorld) -> bool {
    let Ok(reps) = world.find_widget("Representations") else {
        return false;
    };
    let Ok(rels) = world.find_widget("Relationships") else {
        return false;
    };
    let (Some([_, ry, _, rh]), Some([_, ly, _, _])) = (reps.bounds, rels.bounds) else {
        return false;
    };
    let row_height = i32::from(rh).max(12);
    i32::from(ly) - i32::from(ry) > (row_height * 3) / 2
}

fn wait_representations_state(world: &BddWorld, expanded: bool) {
    let deadline = Instant::now() + BRANCH_TIMEOUT;
    while Instant::now() < deadline {
        if representations_expanded(world) == expanded {
            return;
        }
        std::thread::sleep(BRANCH_POLL);
    }
    panic!("expected Representations expanded={expanded}");
}

fn click_branch_toggle(world: &mut BddWorld, branch: &str) {
    if branch.trim() == "Representations" {
        click_widget_live(world, "Representations");
        return;
    }
    let node = wait_for_widget(world, branch);
    let [x, y, _, h] = node
        .bounds
        .unwrap_or_else(|| panic!("expected bounds on branch {branch:?}"));
    world
        .click_at([x.saturating_add(4), y.saturating_add(h / 2)])
        .unwrap_or_else(|e| panic!("click disclosure arrow for {branch:?}: {e}"));
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software"
)]
fn suppression_two_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/suppression-two-occurrences.oad");
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == "LayoutComponent:1"),
        "expected LayoutComponent:1 occurrence in suppression-two-occurrences.oad, got {:?}",
        world.assembly.occurrence_names
    );
    record_assembly_viewport_baseline(world);
    capture_assembly_frame(world, "assembly-browser-tree-baseline");
}

#[given(regex = r"^the (.+) browser branch is expanded$")]
fn browser_branch_is_expanded(world: &mut BddWorld, branch: String) {
    ensure_assembly_document(world);
    wait_for_widget(world, &branch);
    if branch.trim() == "Representations" {
        if !representations_expanded(world) {
            click_branch_toggle(world, &branch);
        }
        wait_representations_state(world, true);
        return;
    }
    if world.find_widget("Model State: [Primary]").is_err() {
        click_branch_toggle(world, &branch);
    }
    wait_for_widget(world, "Model State: [Primary]");
}

#[when(regex = r"^the user activates the collapse control for (.+)$")]
fn activate_collapse_control(world: &mut BddWorld, branch: String) {
    if branch.trim() == "Representations" {
        wait_representations_state(world, true);
    } else {
        wait_for_widget(world, "Model State: [Primary]");
    }
    click_branch_toggle(world, &branch);
}

#[when(regex = r"^the user activates the expand control for (.+)$")]
fn activate_expand_control(world: &mut BddWorld, branch: String) {
    if branch.trim() == "Representations" {
        wait_representations_state(world, false);
    } else {
        assert_widget_absent(world, "Model State: [Primary]");
    }
    click_branch_toggle(world, &branch);
}

#[then(regex = r"^the child rows of (.+) are hidden$")]
fn child_rows_are_hidden(world: &mut BddWorld, branch: String) {
    if branch.trim() == "Representations" {
        wait_representations_state(world, false);
    } else {
        assert_widget_absent(world, "Model State: [Primary]");
    }
}

#[then(regex = r"^the child rows of (.+) are shown again$")]
fn child_rows_are_shown_again(world: &mut BddWorld, branch: String) {
    if branch.trim() == "Representations" {
        wait_representations_state(world, true);
    } else {
        wait_for_widget(world, "Model State: [Primary]");
    }
}

#[then("the assembly viewport remains unchanged")]
fn assembly_viewport_remains_unchanged(world: &mut BddWorld) {
    assert_assembly_viewport_unchanged(world);
    capture_assembly_frame(world, "assembly-browser-tree-unchanged");
}
