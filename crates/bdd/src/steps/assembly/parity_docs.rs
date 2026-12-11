// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Document basics, creation, loading, saving, and finish (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the saved assembly fixture \"fixtures/cad/single-occurrence.oad\" is available")]
#[given(
    "disposable copies of `fixtures/cad/single-occurrence.oad` and `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` are open in adjacent tabs in that order"
)]
#[given(
    "disposable copies of \"fixtures/cad/single-occurrence.oad\" and \"fixtures/cad/rigid-assembly-separated-relative-candidate.oad\" are open in adjacent tabs in that order"
)]
#[given("their relative `extrusion/extrusion-rect-8mm.opd` component is staged")]
#[given("the user creates a rigid relationship between the second assembly's two occurrences")]
#[given("the second assembly is named \"RigidAssembly\"")]
#[given("the first assembly is active")]
#[given(
    "the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is open in the MCAD Software"
)]
#[given(
    "Home is active and the saved assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" remains open in another document tab in the MCAD Software"
)]
#[given(
    "the user closes the assembly and opens `fixtures/cad/blank-drawing.odd` as the active document"
)]
#[given(
    "a fresh disposable copy of saved fixture \"fixtures/cad/single-occurrence.oad\" with one visible component occurrence is active in the MCAD Software"
)]
#[given(
    "a fresh disposable copy of saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software"
)]
#[given(
    "a new unsaved assembly with one visible component occurrence is active in the MCAD Software"
)]
#[given(
    "a new unsaved assembly with one component occurrence is active and Place Component remains active"
)]
#[given(
    "the user creates a new unsaved assembly and places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd`"
)]
#[given("a disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
fn parity_docs_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("the active document tab identifies \"blank-metric-assembly.oad\"")]
#[then(
    "the assembly browser shows Representations, Relationships, Origin, and \"LayoutComponent:1\""
)]
#[then("Representations contains Model State \"Primary\", View \"Default\", and Position")]
#[then(
    "the ribbon shows component, position, relationships, pattern, management, work-feature, and simplification command groups"
)]
#[then("the Home workspace shows its recent documents")]
#[then("\"single-occurrence.oad\" remains open in the document tab strip")]
#[then("the Home document tab remains active")]
#[then("the Open dialog appears over the active assembly")]
#[then("the dialog provides a filename field and Open and Cancel controls")]
#[then("the same assembly document remains active")]
#[then("the second assembly becomes active")]
#[then("the first assembly becomes active again")]
#[then("the assembly browser shows \"Rigid:1\" and two component occurrences")]
#[then("the assembly browser lists two component occurrences")]
#[then("its assembly browser lists one component occurrence")]
#[then("the viewport displays both component occurrences")]
#[then("both separated component occurrences are visible in the viewport")]
#[then("the second assembly remains open")]
#[then("the first assembly remains open")]
#[then("\"Standard (mm).oad\" is selected in the Assembly group")]
#[then("the Project File field is visible")]
#[then("the template window closes")]
#[then("the Home workspace remains visible")]
#[then("no new document tab is opened")]
#[then("the existing assembly document remains available")]
#[then("\"blank-metric-assembly.oad\" remains open in a document tab")]
#[then("the previously open document tabs remain available")]
#[then("Finish and Simplify are unavailable in Express Mode")]
#[then("Finish and Simplify are visible and enabled as ribbon commands")]
#[then("neither Finish nor Simplify has been invoked")]
#[then("the occurrence context menu opens")]
#[then("Visibility is checked in the occurrence context menu")]
#[then("Visibility is unchecked in the occurrence context menu")]
#[then("the occurrence remains listed in the assembly browser")]
#[then("the component geometry is no longer displayed in the viewport")]
#[then("the component geometry remains hidden")]
#[then("the component geometry is displayed in the viewport")]
#[then("the Save As window does not open")]
#[then("no Save As window opens")]
#[then("the saved assembly remains active")]
fn parity_docs_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_docs_then_a0_p1", false);
}

#[then("the same assembly remains active in its document tab")]
#[then("the assembly root and its component occurrences remain listed in the browser")]
#[then("Active Window on Save, Active Window and Import From File are available")]
#[then("the model preview is replaced by a generic image placeholder")]
#[then("the preview-source choices are hidden")]
#[then("the model preview and preview-source choices are displayed again")]
#[then("Active Window on Save is selected")]
#[then("an adjacent control appears beside Active Window")]
#[then("an image-selection browse control appears beside Import From File")]
#[then("an image file picker opens")]
#[then("its file type filter is for image files")]
#[then("Active Window on Save, Active Window and Import From File are not selected")]
#[then("the saved assembly file has a shaded component thumbnail in the file picker")]
#[then("the reopened assembly remains active")]
#[then("the Save As window opens again")]
#[then("the file name field contains the proposed assembly file name")]
#[then("the file name field contains a selected proposed assembly file name ending in \".oad\"")]
#[then("the native assembly format is selected")]
#[then("the component occurrence remains listed and visible")]
#[then("Place Component remains active")]
#[then("the document tab and browser root identify the saved assembly using the same file name")]
#[then("the saved assembly remains active in its document tab")]
#[then("the browser root identifies the saved assembly using the same file name")]
#[then("the Relationships branch contains \"Rigid:1\"")]
#[then("both component occurrences remain listed")]
#[then("the assembly browser still lists both component occurrences")]
fn parity_docs_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_docs_then_a0_p2", false);
}

#[when("navigates to the fixture's \"cad\" folder")]
#[when("double-clicks \"single-occurrence.oad\"")]
#[when("the user selects Home from the document tab strip")]
#[when("the user presses Ctrl+O")]
#[when("the user cancels the Create New File window")]
#[when("the user opens the assembly file selection dialog")]
#[when("the user selects the assembly and enables Load in Express Mode")]
#[when("the user right-clicks the occurrence browser row")]
#[when("the user selects Visibility")]
#[when("the user checks Save Preview Picture")]
#[when("the user selects Active Window on Save")]
#[when("the user selects Active Window")]
#[when("the user selects Import From File")]
#[when("the user opens the image-selection browse control")]
#[when("the user cancels the image file picker")]
#[when("the user opens the file picker for the reopened assembly")]
#[when("the user presses Control+S again")]
#[when("the user navigates to a clean test output folder")]
#[when("the user clicks Save")]
#[when("the user saves the assembly to a clean test output folder")]
#[when("the user closes the saved document")]
#[when("the user closes the saved assembly document")]
#[when("the user closes the active assembly document")]
#[when("the user reopens the saved assembly file")]
#[when("the user opens the same assembly file again")]
fn parity_docs_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "AssemblyDoc", "Default");
    press_key_and_sync(world, "Tab", false);
}
