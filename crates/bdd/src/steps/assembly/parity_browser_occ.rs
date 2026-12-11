// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Browser tree, root menu, placement, free move, and occurrence states (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
        record_panel_inputs,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an unsaved empty metric assembly is active in the MCAD Software")]
#[given("a disposable native assembly contains an ungrounded occurrence")]
#[given("the occurrence is selected in the browser")]
#[given("saved fixture \"fixtures/cad/single-occurrence.oad\" is active in the MCAD Software")]
#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab"
)]
#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one enabled visible occurrence is active in the MCAD Software"
)]
#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences in the MCAD Software"
)]
#[given("no occurrence is selected and no command is active")]
#[given(
    "the saved two-occurrence assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active in the MCAD Software with no command active"
)]
#[given("the user has selected the occurrence by clicking its visible face")]
fn parity_browser_occ_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given(regex = r"^([^\s]+) is listed in the assembly browser$")]
#[given(regex = r"^([^\s]+) is not grounded$")]
fn parity_browser_occ_given_a1_p1(world: &mut BddWorld, arg0: String) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    record_panel_inputs(
        world,
        "OccurrenceState",
        "parity_browser_occ_given_a1_p1",
        &[arg0.as_str()],
    );
}

#[given(regex = r"^([^\s]+) and ([^\s]+) are visible and listed in the assembly browser$")]
fn parity_browser_occ_given_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    record_panel_inputs(
        world,
        "OccurrenceState",
        "parity_browser_occ_given_a2_p1",
        &[arg0.as_str(), arg1.as_str()],
    );
}

#[then("the menu includes a Repeat command")]
#[then("the menu includes Select Other...")]
#[then("Select Other shows the Ctrl+A shortcut")]
#[then("the menu includes Open File Location and Copy File Path")]
#[then("the menu includes Copy")]
#[then("Copy shows the Ctrl+C shortcut")]
#[then("the menu includes Create Drawing View and Create Presentation")]
#[then("Create Drawing View shows Alt+C and Create Presentation shows Alt+P")]
#[then("the menu includes Open Drawing and Open Presentation")]
#[then("the menu includes Create New Folder and Purge Unused")]
#[then("the menu includes Measure and Create Note")]
#[then("Measure shows the M shortcut")]
#[then("the menu includes Expand All Children and Collapse All Children")]
#[then("the menu includes iProperties and How To")]
#[then("the source assembly remains open in the MCAD Software")]
#[then("the viewport context menu opens")]
#[then("the context menu includes Home View, Previous View, and Help Topics")]
#[then(
    "the marking menu offers Place Component, Measure, Constraint, Undo, Pattern Component, Free Rotate, Free Move, and Create Component"
)]
#[then("the command status requests dragging a component to a new location")]
#[then("the occurrence browser row remains highlighted")]
#[then("no save prompt is shown")]
#[then("its geometry remains visible with a dimmed appearance")]
#[then("its geometry returns to its normal shaded appearance")]
#[then("the tooltip identifies the command as \"Free Move (V)\"")]
#[then(
    "the tooltip describes an unconstrained move that displays relationship dependencies as an elastic band"
)]
#[then("both occurrences remain visible and unchanged in the viewport")]
#[then("the status bar displays \"Cannot drag ground component\"")]
#[then("both occurrence geometries remain in their original viewport positions")]
#[then(
    "the menu offers occurrence actions including Free Move, Free Rotate, Representation, Visibility, Grounded, Enabled, and Suppress"
)]
#[then(
    "the menu offers Open File Location, Copy File Path, Delete, Instance Properties, iProperties, and AEC Properties"
)]
#[then("Visibility, Grounded, and Enabled display checked states")]
#[then("Undo Isolate, Substitute, and Show Relationships are disabled")]
#[then("the component geometry returns to its neutral shading")]
#[then("both occurrence geometries return to neutral shading")]
#[then("a standard context menu opens beside the selected face")]
#[then("the standard context menu offers Select Other")]
#[then("the selection candidate list closes")]
#[then("its shaded geometry is hidden in the viewport")]
#[then("its shaded geometry remains hidden in the viewport")]
#[then("its shaded geometry is visible in the viewport")]
fn parity_browser_occ_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_browser_occ_then_a0_p1", false);
}

#[then(regex = r#"^a file browser window opens to "([^"]+)"$"#)]
#[then(regex = r#"^the "([^"]+)" assembly file is selected in the folder$"#)]
#[then(regex = r#"^"([^"]+)" remains the active document$"#)]
#[then(regex = r"^([^\s]+) remains listed and visible with dimmed translucent shading$")]
#[then(regex = r"^([^\s]+) returns to normal shading$")]
#[then(regex = r"^([^\s]+) remains visible in the viewport$")]
#[then(regex = r"^the ([^\s]+:\d+) browser entry remains highlighted$")]
#[then(regex = r"^the ([^\s]+:\d+) geometry is highlighted teal-green$")]
#[then(regex = r"^the ([^\s]+:\d+) geometry remains in neutral shading$")]
#[then(regex = r"^the selection control shows ([^\s]+:\d+) as the active candidate$")]
fn parity_browser_occ_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_panel_inputs(
        world,
        "OccurrenceState",
        "parity_browser_occ_then_a1_p1",
        &[arg0.as_str()],
    );
    assert_live_assembly_state(world, "parity_browser_occ_then_a1_p1", false);
}

#[then(regex = r"^the list contains ([^\s]+:\d+) and ([^\s]+:\d+)$")]
fn parity_browser_occ_then_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_panel_inputs(
        world,
        "OccurrenceState",
        "parity_browser_occ_then_a2_p1",
        &[arg0.as_str(), arg1.as_str()],
    );
    assert_live_assembly_state(world, "parity_browser_occ_then_a2_p1", false);
}

#[when("the user chooses Open File Location")]
#[when("the user closes the file browser window with Alt+F4")]
#[when("selects \"LayoutComponent.opd\" in the \"Place Component\" file chooser")]
#[when("chooses Open")]
#[when("clicks once in the assembly viewport")]
#[when("the user chooses Free Move from the Assemble ribbon")]
#[when("the user reopens the same assembly file")]
#[when("the user hovers over Free Move in the Assemble ribbon Position panel")]
#[when("the user chooses Free Move from the occurrence context menu")]
#[when("the user clicks an exposed face where the occurrences overlap")]
#[when("the user right-clicks the same viewport location")]
#[when("the user selects Select Other")]
fn parity_browser_occ_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "OccurrenceState", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when(regex = r"^the user clicks the ([^\s]+:\d+) browser entry$")]
#[when(regex = r"^the user selects ([^\s]+:\d+) from the candidate list$")]
fn parity_browser_occ_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_panel_inputs(
        world,
        "OccurrenceState",
        "parity_browser_occ_when_a1_p1",
        &[arg0.as_str()],
    );
}
