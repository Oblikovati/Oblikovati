// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Constraint Set and shared relationship workflows (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
        record_panel_inputs,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Place Constraint is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set")]
#[given("the Place Constraint window is open on Constraint Set with preview enabled")]
#[given("Place Constraint is open on Constraint Set with Suppress unchecked")]
#[given("the user creates a visible assembly coordinate system at the assembly origin")]
#[given(
    "the user creates a coordinate system at the staged component's local origin, rotated 90 degrees about local Z, and saves the component"
)]
#[given(
    "the user opens the staged assembly and creates an assembly coordinate system at its origin"
)]
#[given(
    "the assembly coordinate system and the movable second occurrence's coordinate system are visible"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the movable second occurrence's coordinate system"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system"
)]
#[given("its three generated Flush relationships have zero offset")]
#[given(
    "the movable `LayoutComponent:2` is the first occurrence and the grounded `LayoutComponent:1` is the second occurrence"
)]
#[given("both occurrence coordinate systems are visible")]
#[given(
    "the first occurrence has three existing Flush relationships to the assembly coordinate system"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system and sets its first Flush to 5 mm"
)]
#[given(
    "the user creates a suppressed Constraint Set between the two occurrence coordinate systems and restores its third Flush relationship"
)]
#[given("the two occurrences are already related by three Flush relationships")]
#[given("each occurrence coordinate system is available in the browser")]
#[given(
    "a disposable native assembly reproduces the captured Transitional constraint conflict between two occurrences"
)]
#[given("confirming the constraint has opened the solver conflict warning")]
#[given("Place Constraint has the captured references selected")]
fn parity_rel_common_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured (origin axes|symmetry planes) conflict state$"#
)]
fn parity_rel_common_given_a1_p1(world: &mut BddWorld, arg0: String) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    record_panel_inputs(
        world,
        "PlaceConstraint",
        "parity_rel_common_given_a1_p1",
        &[arg0.as_str()],
    );
}

#[then("the coordinate system is highlighted")]
#[then("OK and Apply remain disabled until another reference is selected")]
#[then("OK and Apply are disabled until another pair is selected")]
#[then("the occurrence moves and rotates in the viewport preview")]
#[then("the placement window closes and the assembly returns to Ready")]
#[then("three new Flush relationship entries appear beneath the occurrence")]
#[then(
    "Edit Constraint opens on the Assembly tab with the Flush solution selected and zero offset"
)]
#[then("it opens in the Assembly constraint editor with Flush selected and zero offset")]
#[then("that relationship's browser entry displays 5 mm")]
#[then("the first entry still displays its 5 mm offset")]
#[then("the two other generated Flush entries remain visible")]
#[then("the second entry remains in the browser with a muted icon")]
#[then("the first and third Flush entries remain visible")]
#[then("the second entry's context menu shows Suppress checked")]
#[then("the assembly returns to Ready without a solver warning")]
#[then("the second entry's context menu shows Suppress unchecked")]
#[then("the preview control becomes unavailable")]
#[then("the dialog closes and three additional Flush entries appear beneath the first occurrence")]
#[then("the visible arrangement of the occurrences changes")]
#[then("Suppress is unchecked for the first and second new entries")]
#[then("Suppress is checked for the third new entry")]
#[then("the visible occurrences move into overlapping alignment")]
#[then("the third entry's context menu shows Suppress unchecked")]
#[then("the other two new Flush entries remain visible")]
#[then("three additional Flush relationships appear beneath the first occurrence")]
#[then("the placement window remains open on Constraint Set")]
#[then("the three relationships created by Apply remain in the browser")]
#[then("the Relationship Conflict Analysis window opens")]
#[then("its tree groups connected components and their relationships")]
#[then("the solve result shows a red failure mark")]
#[then("Suppress broken relationships is selected and Delete broken relationships is available")]
#[then("Display only conflicting relationships is initially unchecked")]
#[then(
    "the tree displays the conflicting Transitional relationship under both connected component paths"
)]
#[then("the Transitional browser entry remains marked with a warning")]
#[then("the original edge is highlighted and the occurrence is back in its previous pose")]
fn parity_rel_common_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_rel_common_then_a0_p1", false);
}

#[when("the user clicks the coordinate system triad at its origin in the viewport")]
#[when("the user selects the assembly coordinate system at its viewport triad")]
#[when("the user selects the occurrence coordinate system at its viewport triad")]
#[when("the user confirms with OK")]
#[when("the user opens the first new Flush entry for editing")]
#[when("the user opens the first generated Flush relationship for editing")]
#[when("the user opens the second generated Flush relationship for editing")]
#[when("changes Offset to 5 mm and confirms")]
#[when("the user opens the second generated Flush for editing, checks Suppress and confirms")]
#[when("the user chooses Suppress in that context menu again")]
#[when("the user checks Suppress before selecting references")]
#[when("the user selects the first occurrence coordinate system in the viewport")]
#[when("selects the second occurrence coordinate system in the browser")]
#[when("the user opens each new Flush entry context menu in turn")]
#[when("the user chooses Suppress on the third entry to restore it")]
#[when("the user selects the first and second occurrence coordinate systems from the browser")]
#[when(
    "the user opens Edit Constraint and selects the movable occurrence's different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm as the reference vector"
)]
fn parity_rel_common_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "PlaceConstraint", "Default");
    press_key_and_sync(world, "Tab", false);
}
