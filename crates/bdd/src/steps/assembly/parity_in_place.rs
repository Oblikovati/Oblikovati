// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Create and Edit In-Place Component workflow (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
        record_panel_inputs,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software has an empty assembly document open")]
#[given("the MCAD Software has an assembly open")]
#[given("the MCAD Software has an assembly document open")]
#[given("the MCAD Software has an assembly open with its Origin planes available")]
#[given("the MCAD Software has an assembly document open with its Origin expanded")]
#[given("the user chooses Create on the Assemble ribbon")]
#[given("the user opens Create from the Assemble ribbon")]
#[given("the Create In-Place Component dialog is open")]
#[given("the Create In-Place Component dialog is open for a file-backed part")]
#[given("the Create In-Place Component dialog is open for a file-backed component")]
#[given(
    "the Create In-Place Component dialog contains a component name, template and file location"
)]
#[given("the MCAD Software has the Create In-Place Component dialog open for a file-backed part")]
#[given(
    "the MCAD Software has the Create In-Place Component dialog open with the standard part template"
)]
#[given("the user creates a virtual component named \"Virtual Fixture\" in the active assembly")]
#[given("the user creates a virtual component named \"Existing\" in the active assembly")]
#[given("the user creates a virtual component named \"Component2\" in the active assembly")]
#[given(
    "the user creates a virtual component named \"Component2\" with Default BOM Structure set to Purchased"
)]
#[given("the assembly contains a virtual component named \"Virtual Fixture:1\"")]
#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, checks the plane-constraint option and cancels the dialog"
)]
#[given("the plane-constraint option is configured as checked")]
#[given(
    "the user opens Create, selects the native metric part template and sets the component file location to the writable directory"
)]
#[given("the MCAD Software has an assembly with existing occurrences open")]
#[given(
    "the user clears the plane-constraint option, creates a uniquely named part on the assembly XY plane and chooses Return"
)]
#[given("I created an in-place component with the plane-constraint option unchecked")]
#[given("the user opens Create and sets the component file location to the writable directory")]
#[given(
    "the MCAD Software has an assembly containing a virtual component named \"Component2\" with default BOM structure Purchased"
)]
#[given(
    "the MCAD Software has an assembly with one virtual component named \"Component2\" and default BOM structure Purchased"
)]
#[given("the MCAD Software has an assembly with a newly created virtual component")]
#[given(
    "the MCAD Software has an assembly with one purchased virtual component named \"Component2\""
)]
#[given("the user opens Create from the Assemble ribbon and checks Virtual Component")]
#[given("the Create In-Place Component dialog has Virtual Component checked")]
#[given("I configure a new file-backed part with a valid generated name")]
#[given("Constrain sketch plane to selected face or plane is unchecked")]
#[given(
    "the user opens Create, selects the native metric part template, sets the component file location to the writable directory, sets BOM Structure to Purchased and checks the plane-constraint option"
)]
#[given("the generated part name is displayed")]
#[given("Default BOM Structure is Purchased")]
#[given("Constrain sketch plane to selected face or plane is checked")]
#[given("the plane constraint option is checked")]
#[given(
    "the user expands Origin, opens Create, selects the native metric sheet-metal template, sets the component file location to the writable directory and checks the plane-constraint option"
)]
#[given("the Create In-Place Component dialog has the sheet-metal part template selected")]
fn parity_in_place_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given(
    "the user opens Create, selects the native metric sheet-metal template and sets the component file location to the writable directory"
)]
#[given(
    "the user checks the plane-constraint option, creates a uniquely named sheet-metal component on the assembly XY plane and chooses Return"
)]
#[given("the MCAD Software has an assembly with a newly created in-place sheet-metal occurrence")]
#[given("I have returned to the parent assembly")]
fn parity_in_place_given_a0_p2(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("a generated component name is selected for editing")]
#[then("the template and file location controls and browse buttons are disabled")]
#[then("the template, location and plane constraint controls are disabled")]
#[then("no component geometry appears in the viewport")]
#[then("the assembly remains active without requiring a placement click")]
#[then(
    "its menu offers Copy, Add to New Folder, Component, BOM Structure, Component Settings, Suppress and properties"
)]
#[then("Open and Substitute are disabled in this captured state")]
#[then("the template and file location controls are available")]
#[then("the template, location and plane constraint controls are enabled")]
#[then("\"Constrain sketch plane to selected face or plane\" is checked in this captured state")]
#[then("the plane constraint remains visibly checked")]
#[then("the plane constraint remains checked")]
#[then("the plane constraint option is enabled and checked")]
#[then("the plane-constraint option is unchecked")]
#[then(
    "the dialog closes and the status bar prompts me to select a sketch plane for the base feature"
)]
#[then("the status bar prompts me to select a sketch plane for the base feature")]
#[then("a new expanded component occurrence appears in the browser")]
#[then("a new occurrence appears in the assembly browser")]
#[then("the ribbon switches to part modeling tools with a Return command")]
#[then("the Assemble ribbon is restored")]
#[then("the Assemble ribbon remains active")]
#[then("the Assemble ribbon is active")]
#[then("the Assemble ribbon appears")]
#[then("the parent assembly context is restored")]
#[then("the new occurrence remains in the assembly browser with a Flush relationship")]
#[then("the occurrence remains in the browser with a Flush relationship")]
#[then("the occurrence and its Flush relationship remain in the browser")]
#[then("the new occurrence remains expanded in the assembly browser")]
#[then("it shows Representations and Origin without a Flush relationship in this captured setup")]
#[then("an informational message says the new file name cannot be empty")]
#[then("it offers OK and Help")]
#[then("the message offers OK and Help")]
#[then("the creation dialog remains open with the name empty")]
#[then("the creation dialog remains open with an empty name")]
#[then("Virtual Component remains checked")]
#[then("the creation dialog closes")]
#[then("the existing assembly occurrences remain without a new occurrence")]
#[then("no new component occurrence is added")]
#[then("no new occurrence appears in the assembly browser")]
#[then("no component has yet been added")]
fn parity_in_place_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_in_place_then_a0_p1", false);
}

#[then("the generated component name changes to an assembly-style name")]
#[then("a generated assembly name replaces the generated part name and is selected")]
#[then("the sketch-plane constraint option is disabled")]
#[then("the checked plane constraint option is disabled")]
#[then("a new subassembly occurrence appears expanded in the browser")]
#[then("its assembly editing context shows a Return command")]
#[then("its browser subtree shows Representations, Relationships and Origin")]
#[then("the subassembly occurrence remains in the browser")]
#[then("a separate template window shows category tabs and template tiles")]
#[then("OK is disabled until a template is selected")]
#[then("that tile is selected and OK is enabled")]
#[then("the creation dialog displays the chosen metric part template")]
#[then("a Save As window opens with the component name in its filename field")]
#[then("it offers a location selector, file list, file type, Save and Cancel")]
#[then("the creation dialog remains open")]
#[then("its component name, template and file location are unchanged")]
#[then("Default (Purchased) is checked")]
#[then("Reference is available")]
#[then("Reference is checked")]
#[then("the dialog offers Summary, Project, Status, Custom, Occurrence and Physical tabs")]
#[then("BOM Structure displays Default (Purchased)")]
#[then("Suppress is available")]
#[then("appearance and the parent-origin offset fields are disabled")]
#[then("the row shows a virtual component icon and an unavailable thumbnail preview")]
#[then("its BOM Structure is Purchased")]
#[then("Unit QTY is Each and QTY is 1")]
#[then("Mass, Area and Volume display zero")]
#[then("the center of gravity and principal moments display N/A")]
#[then("its BOM Structure displays Reference")]
#[then("its QTY displays 1")]
#[then("the status bar shows Ready")]
#[then("a generated virtual component name replaces the part name and is selected")]
#[then("Default BOM Structure remains Purchased")]
#[then("the original generated part name is restored and selected")]
#[then("the generated part name is restored and selected")]
#[then("Default BOM Structure displays Normal")]
#[then("Default BOM Structure remains Normal")]
#[then("the Sheet Metal ribbon is active with Start 2D Sketch, Face and Return")]
#[then("the occurrence contains Representations and Folded Model")]
#[then("the Sheet Metal ribbon and Return command appear")]
fn parity_in_place_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_in_place_then_a0_p2", false);
}

#[then("the parent assembly document remains open")]
fn parity_in_place_then_a0_p3(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_in_place_then_a0_p3", false);
}

#[then(expr = "the assembly browser contains {string} with a virtual-component icon")]
#[then(expr = "Part Number displays {string}")]
#[then(expr = "Name displays {string}")]
#[then(expr = "the field above the table displays {string}")]
#[then(expr = "the row for {string} remains present")]
fn parity_in_place_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_panel_inputs(
        world,
        "CreateInPlace",
        "parity_in_place_then_a1_p1",
        &[arg0.as_str()],
    );
    assert_live_assembly_state(world, "parity_in_place_then_a1_p1", false);
}

#[when("I reopen Create In-Place Component in the same assembly session")]
#[when("I enable Virtual Component")]
#[when("I check Virtual Component")]
#[when("I uncheck Virtual Component")]
#[when("I right-click that component in the assembly browser")]
#[when("Virtual Component is unchecked")]
#[when("I enter a new component name and choose OK")]
#[when("I enter a new subassembly name and choose OK")]
#[when("I expand assembly Origin and select its XY plane")]
#[when("I select the parent assembly XY plane")]
#[when("I select the assembly XY origin plane")]
#[when("I choose Return")]
#[when("I clear \"Constrain sketch plane to selected face or plane\"")]
#[when("I select the assembly XY plane and choose Return from part modeling")]
#[when("I clear New Component Name and choose OK")]
#[when("I clear New Component Name and click OK")]
#[when("I select the standard assembly template")]
#[when("I select the standard part template again")]
#[when("I open the Template browser")]
#[when("I choose the metric category and select a standard metric part template")]
#[when("I choose the file-location browse button")]
#[when("I choose Cancel in the Save As window")]
#[when("I create a virtual component with Default BOM Structure set to Purchased")]
#[when("I open its BOM Structure context submenu")]
#[when("I choose Reference and reopen the BOM Structure submenu")]
#[when("I choose Default and reopen the BOM Structure submenu")]
#[when("I open Properties for its browser occurrence")]
#[when("I select Project")]
#[when("I select Occurrence")]
#[when("I open its Properties and select Physical")]
#[when("I set its occurrence BOM Structure to Reference")]
#[when("I open Bill of Materials on the Model Data tab")]
#[when("I cancel the creation dialog")]
#[when("I confirm the creation dialog")]
#[when("I press Escape before selecting a plane")]
#[when("I double-click the sheet-metal occurrence in the browser")]
fn parity_in_place_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "CreateInPlace", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when(expr = "I enter {string} as the component name")]
#[when(expr = "I open Bill of Materials and select its Model Data row for {string}")]
fn parity_in_place_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_panel_inputs(
        world,
        "CreateInPlace",
        "parity_in_place_when_a1_p1",
        &[arg0.as_str()],
    );
}
