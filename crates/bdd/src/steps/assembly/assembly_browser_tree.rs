// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-browser-tree` (#4302).

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, double_click_widget_live,
        ensure_assembly_document, list_occurrences, open_assembly_fixture, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn branch_child_label(branch: &str) -> &'static str {
    match branch.trim() {
        "Representations" => "Model State",
        "Origin" => "XY Plane",
        "Relationships" => "Rigid",
        _ => "Model State: [Primary]",
    }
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
    capture_assembly_frame(world, "assembly-browser-tree-baseline");
}

#[given(regex = r"^the (.+) browser branch is expanded$")]
fn browser_branch_is_expanded(world: &mut BddWorld, branch: String) {
    ensure_assembly_document(world);
    wait_for_widget(world, &branch);
    wait_for_widget(world, branch_child_label(&branch));
}

#[when(regex = r"^the user activates the collapse control for (.+)$")]
fn activate_collapse_control(world: &mut BddWorld, branch: String) {
    wait_for_widget(world, branch_child_label(&branch));
    double_click_widget_live(world, &branch);
}

#[when(regex = r"^the user activates the expand control for (.+)$")]
fn activate_expand_control(world: &mut BddWorld, branch: String) {
    assert_widget_absent(world, branch_child_label(&branch));
    double_click_widget_live(world, &branch);
}

#[then(regex = r"^the child rows of (.+) are hidden$")]
fn child_rows_are_hidden(world: &mut BddWorld, branch: String) {
    assert_widget_absent(world, branch_child_label(&branch));
}

#[then(regex = r"^the child rows of (.+) are shown again$")]
fn child_rows_are_shown_again(world: &mut BddWorld, branch: String) {
    wait_for_widget(world, branch_child_label(&branch));
}

#[then("the assembly viewport remains unchanged")]
fn assembly_viewport_remains_unchanged(world: &mut BddWorld) {
    ensure_assembly_document(world);
    capture_assembly_frame(world, "assembly-browser-tree-unchanged");
}
