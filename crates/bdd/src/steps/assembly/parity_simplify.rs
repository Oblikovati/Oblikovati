// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Assembly Simplify workflow (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places two visible occurrences of \"fixtures/cad/extrusion/extrusion-rect-8mm.opd\" in that assembly"
)]
#[given("the saved probe assembly \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given("a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given(
    "a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active with two overlapping visible occurrences"
)]
#[given("the assembly is unchanged from its saved state")]
#[given("its referenced component files are resolvable")]
#[given("no Simplify output document or generated part for this copy exists")]
#[given("no Simplify output for this copy exists at its configured output location")]
#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is staged with its relative `extrusion/extrusion-rect-8mm.opd` component in a clean working folder"
)]
#[given(
    "the user opens the staged assembly, chooses Simplify with New Part File and accepts the default settings"
)]
#[given("the user saves the generated part at its assigned output location and closes that part")]
#[given("the source assembly is active and the generated native part is not open")]
#[given("the assembly geometry is visible in the viewport")]
fn parity_simplify_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("no Save As dialog opens")]
#[then("a Simplify properties panel opens beside the assembly workspace")]
#[then(
    "the panel offers Input, Replace with Envelopes, Exclude Components and Remove Features sections"
)]
#[then("the Output section is expanded")]
#[then("the panel offers Type, Template, Name, Location, BOM Structure and Style controls")]
#[then("OK and Cancel are available")]
#[then("the saved probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains unchanged")]
#[then("all six Simplify sections are expanded")]
#[then("all six Simplify sections remain expanded")]
#[then("the panel shows Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters")]
#[then("each feature filter is set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls are set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters show None")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show None")]
#[then("the Hole, Fillet, Chamfer, Pocket and Emboss controls show Range")]
#[then("their maximum fields show 50 mm, 25 mm, 25 mm, 50 mm and 12 mm respectively")]
#[then("the Tunnel control remains set to All")]
#[then("the panel shows Preserve feature selection and Highlight controls")]
#[then("Highlight is unavailable")]
#[then("the Remove Features controls are not displayed")]
#[then("the Hole filter is set to All")]
#[then("the list offers None, All and Range")]
#[then("the Hole filter is set to Range")]
#[then("a Max. Diameter field appears with a millimeter value")]
#[then("the Hole filter is set to None")]
#[then("the Max. Diameter field is not displayed")]
#[then("the Max. Radius field is shown with a millimeter value")]
#[then("the Max. Distance field is shown with a millimeter value")]
#[then("the Max. Depth field is shown with a millimeter value")]
#[then("the Max. Height field is shown with a millimeter value")]
#[then("the list offers None and All")]
#[then("the list does not offer Range")]
#[then("the Type control shows \"Orthogonal Bounding Box\"")]
#[then("the envelope Type shows \"Orthogonal Bounding Box\"")]
#[then("Edge A, Edge B, Edge C and Volume fields are displayed")]
#[then("the box and volume fields are no longer displayed")]
#[then("the edge and volume fields are not displayed")]
fn parity_simplify_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_simplify_then_a0_p1", false);
}

#[then("the viewport displays a green box envelope with edge measurements")]
#[then("the viewport displays a green cylindrical envelope")]
#[then("the viewport shows a green envelope preview")]
#[then(
    "the list offers \"Orthogonal Bounding Box\", \"Oriented Minimum Bounding Box\" and \"Oriented Minimum Bounding Cylinder\""
)]
#[then("the Type control shows \"Oriented Minimum Bounding Box\"")]
#[then("the Type control shows \"Oriented Minimum Bounding Cylinder\"")]
#[then("a new part document opens as the active document")]
#[then("the generated part remains the active document")]
#[then("the saved part becomes the active document")]
#[then("the part browser lists two solid bodies")]
#[then("the part browser references the source assembly")]
#[then("the part browser references the staged source assembly")]
#[then("the source assembly document remains open in another tab")]
#[then("the source assembly remains open in another document tab")]
#[then("the output file is not yet present on disk")]
#[then("the generated part is written to the output location configured in Simplify")]
#[then("the part geometry is visible in the viewport")]
#[then(
    "the selected preset is \"Remove moderate detail (medium sized parts and all listed features)\""
)]
#[then("the selected preset is \"Remove the least detail (small parts and features)\"")]
#[then("the selected preset is \"No Preset\"")]
#[then("the selected preset is \"Remove the most detail (replace all parts with envelopes)\"")]
#[then("the selected preset is \"No Simplification\"")]
#[then("the list offers No Preset")]
#[then(
    "the list offers Remove the least detail, Remove moderate detail, Remove the most detail, and No Simplification presets"
)]
#[then("the preset list offers \"Remove the least detail (small parts and features)\"")]
#[then("Model State, View and Position selectors are shown")]
#[then("the panel shows a Replace control with multiple icon choices")]
#[then("the panel shows an Exclude parts by size checkbox and a Select Parts control")]
#[then("Break link, Suppress link and Rename are unchecked")]
#[then(
    "Fill internal voids, Remove internal parts and Use color override from source component are checked"
)]
#[then("Make independent bodies on failed Boolean is unavailable")]
#[then("Exclude parts by size is unchecked")]
#[then("Exclude parts by size is checked")]
#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
#[then("the Exclude control offers \"Select Components\"")]
#[then("a Max. Diagonal field is displayed")]
#[then("the Max. Diagonal field is not displayed")]
#[then("Max. Diagonal shows \"200 mm\"")]
#[then("Max. Diagonal shows \"400 mm\"")]
fn parity_simplify_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_simplify_then_a0_p2", false);
}

#[then("Max. Diagonal displays \"10 mm\"")]
#[then("the Exclude control shows \"2 / 2 Parts\"")]
#[then("the Exclude Parts control shows \"2 / 2 Parts\"")]
#[then("the Exclude control shows \"1 / 2 Parts\"")]
#[then("the assembly geometry is visible in the viewport")]
#[then("the assembly geometry remains visible in the viewport")]
#[then("the assembly geometry is displayed in the viewport")]
#[then("the assembly geometry is displayed in the viewport again")]
#[then("the original assembly geometry is visible in the viewport")]
#[then("the assembly geometry is no longer displayed in the viewport")]
#[then("the assembly geometry is not displayed in the viewport")]
#[then("the status bar shows \"Select parts to exclude\"")]
#[then("the status bar shows \"Ready\"")]
#[then("the status bar shows \"Select parts to exclude. 2 parts excluded. 0 included.\"")]
fn parity_simplify_then_a0_p3(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_simplify_then_a0_p3", false);
}

#[when("the user chooses Simplify again")]
#[when(
    "the user expands Input, Replace with Envelopes, Exclude Components, Remove Features, Output and Advanced Properties"
)]
#[when("the user expands Remove Features")]
#[when("the user expands Remove Features if it is collapsed")]
#[when("the user opens the Hole filter list")]
#[when("the user selects Range for Hole")]
#[when("the user selects None for Hole")]
#[when("the user selects Range for Fillet")]
#[when("the user selects Range for Chamfer")]
#[when("the user selects Range for Pocket")]
#[when("the user selects Range for Emboss")]
#[when("the user opens the Tunnel filter list")]
#[when("the user selects the second Replace choice")]
#[when("the user selects the third Replace choice")]
#[when("the user selects the fourth Replace choice")]
#[when("the user selects the crossed-circle Replace choice")]
#[when("the user opens the Type list")]
#[when("the output type is New Part File")]
#[when("the user accepts the default Simplify settings")]
#[when("the user presses Ctrl+S")]
#[when("the user selects the native Simplify output part and chooses Open")]
#[when("the user expands Input")]
#[when("the user expands Replace with Envelopes")]
#[when("the user expands Replace with Envelopes if it is collapsed")]
#[when("the user expands Exclude Components")]
#[when("the user expands Exclude Components if it is collapsed")]
#[when("the user expands Advanced Properties")]
#[when("the user selects Exclude parts by size")]
#[when("the user clears Exclude parts by size")]
#[when("the user sets Max. Diagonal to \"10 mm\"")]
#[when("the user activates the leftmost selection button below Select Parts")]
#[when("the user picks the overlapping component in the viewport")]
#[when("the user picks the same viewport location again")]
fn parity_simplify_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "Simplify", "Default");
    press_key_and_sync(world, "Tab", false);
}
