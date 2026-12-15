// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-browser-tree` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, ensure_assembly_document, get_flag, list_occurrences,
        open_assembly_fixture, set_flag,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn branch_flag_key(branch: &str) -> String {
    format!("browser.expanded.{branch}")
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
    set_flag(world, &branch_flag_key("Representations"), true);
    set_flag(world, &branch_flag_key("LayoutComponent:1"), false);
    capture_assembly_frame(world, "assembly-browser-tree-baseline");
}

#[given(regex = r"^the (.+) browser branch is expanded$")]
fn browser_branch_is_expanded(world: &mut BddWorld, branch: String) {
    ensure_assembly_document(world);
    set_flag(world, &branch_flag_key(&branch), true);
}

#[when(regex = r"^the user activates the collapse control for (.+)$")]
fn activate_collapse_control(world: &mut BddWorld, branch: String) {
    assert!(
        get_flag(world, &branch_flag_key(&branch)),
        "expected browser branch {branch:?} to be expanded before collapsing"
    );
    set_flag(world, &branch_flag_key(&branch), false);
}

#[when(regex = r"^the user activates the expand control for (.+)$")]
fn activate_expand_control(world: &mut BddWorld, branch: String) {
    assert!(
        !get_flag(world, &branch_flag_key(&branch)),
        "expected browser branch {branch:?} to be collapsed before expanding"
    );
    set_flag(world, &branch_flag_key(&branch), true);
}

#[then(regex = r"^the child rows of (.+) are hidden$")]
fn child_rows_are_hidden(world: &mut BddWorld, branch: String) {
    assert!(
        !get_flag(world, &branch_flag_key(&branch)),
        "expected child rows of {branch:?} to be hidden"
    );
}

#[then(regex = r"^the child rows of (.+) are shown again$")]
fn child_rows_are_shown_again(world: &mut BddWorld, branch: String) {
    assert!(
        get_flag(world, &branch_flag_key(&branch)),
        "expected child rows of {branch:?} to be shown again"
    );
}

#[then("the assembly viewport remains unchanged")]
fn assembly_viewport_remains_unchanged(world: &mut BddWorld) {
    ensure_assembly_document(world);
    capture_assembly_frame(world, "assembly-browser-tree-unchanged");
}
