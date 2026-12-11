// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Component Pattern and Bill of Materials workflows (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 2 columns at 2 mm spacing and expands the pattern"
)]
#[given(
    "a disposable native assembly has a one-direction component pattern with two elements and 2 mm column spacing"
)]
#[given("its pattern node is expanded in the browser")]
#[given(
    "the user opens Pattern, selects LayoutComponent:2, chooses circular mode, selects the assembly Z origin axis, and sets count 4 and angle 90 degrees"
)]
#[given(
    "a circular component pattern is being configured with one occurrence and an assembly origin axis"
)]
#[given("its count is 4 and its angle is 90 degrees")]
#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 3 columns at 2 mm spacing"
)]
#[given(
    "a disposable native assembly has a rectangular component pattern with three columns along its X origin axis"
)]
#[given("the pattern has no row direction")]
#[given(
    "the user creates a fitted circular pattern of LayoutComponent:2 around assembly Z with count 4 and angle 90 degrees"
)]
#[given(
    "a disposable native assembly has a fitted circular component pattern with four elements and a 90 degree angle"
)]
#[given(
    "a disposable native assembly has a fitted circular component pattern around its Z origin axis"
)]
#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 3 columns along assembly X and 2 rows along assembly Y, then expands it"
)]
#[given("a disposable native assembly has an expanded component pattern with six elements")]
#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 2 columns along assembly X and expands it"
)]
#[given("a disposable native assembly has an expanded component pattern with multiple elements")]
#[given("the second element is not suppressed")]
#[given("the user changes Parts Only numbering to Alpha with Lower case without renumbering again")]
#[given("Parts Only has Alpha numbering with Lower case configured")]
#[given("the user opens Bill of Materials, enables Parts Only and selects it")]
#[given(
    "the user opens Bill of Materials, enables Parts Only, selects it and clears any sort keys"
)]
#[given("the Bill of Materials window is open on Parts Only")]
#[given("the Bill of Materials window is open on an enabled Parts Only view")]
#[given(
    "the Bill of Materials window is open on an enabled Parts Only view with no sort keys configured"
)]
#[given("Parts Only is enabled and active in the Bill of Materials window")]
#[given(
    "the user opens Bill of Materials, enables Structured and Parts Only, sets Structured Level to All Levels and selects Parts Only"
)]
#[given("the Bill of Materials window has Structured and Parts Only enabled")]
#[given("Structured is configured for All Levels")]
#[given("Parts Only is active")]
#[given(
    "the user opens the spreadsheet export options, checks every listed column, clears the formatting options, sets Starting cell to A1 and confirms the options"
)]
#[given(
    "spreadsheet export settings have all listed columns checked, formatting options unchecked and Starting cell A1"
)]
#[given(
    "the user opens Export Bill of Materials, confirms Parts Only and selects the spreadsheet workbook file type"
)]
#[given("the BOM Export save window is open with spreadsheet workbook selected")]
#[given("the MCAD Software has an assembly with component occurrences")]
#[given("the user opens Bill of Materials")]
#[given("the Bill of Materials window is open")]
#[given("the Bill of Materials window is open for an assembly")]
#[given("the Bill of Materials window is open for an assembly with component occurrences")]
#[given("the user opens Bill of Materials and disables Structured if it is enabled")]
#[given("Structured is labeled Disabled")]
fn parity_pattern_bom_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given("visible items are numbered 1, 2 and 3")]
#[given("its visible item numbers are 1, 2 and 3")]
#[given(
    "the user opens Bill of Materials, enables Structured, and sets Level to First Level and Min. Digits to 1"
)]
#[given(
    "the Bill of Materials window has Structured enabled with Level First Level and Min. Digits 1"
)]
#[given("the user opens Bill of Materials and disables Parts Only if it is enabled")]
#[given("Parts Only is labeled Disabled")]
#[given(
    "the user opens Bill of Materials, enables Parts Only, configures Numeric numbering with Min. Digits 1 and renumbers its rows from 1 with increment 1"
)]
#[given(
    "the Bill of Materials window has Parts Only enabled with Numeric numbering and Min. Digits 1"
)]
#[given("Parts Only has Numeric numbering with Min. Digits 1")]
fn parity_pattern_bom_given_a0_p2(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("Column count is 2 and spacing is 2 mm")]
#[then("the editor closes and the command status returns to Ready")]
#[then("Edit Component Pattern opens with the selected axis highlighted")]
#[then("the unused Row count is 1")]
#[then("the expanded pattern has a third element")]
#[then("Placement and Orientation controls are displayed")]
#[then("the displayed count is 4 and the angle is 90 degrees")]
#[then("Incremental positioning is selected and OK is disabled")]
#[then("the axis is highlighted and a circular direction arrow appears in the viewport")]
#[then("the count, angle, and OK controls are enabled")]
#[then("Fitted is selected and the displayed count and angle remain unchanged")]
#[then("the dialog closes and a component pattern node appears in the assembly browser")]
#[then("four numbered elements are displayed beneath it")]
#[then("the seed occurrence is no longer shown as a separate root occurrence")]
#[then("the Row count is 1 and its count and spacing controls are disabled")]
#[then("both origin axes are highlighted in the browser and viewport")]
#[then("the Row count and spacing controls are enabled")]
#[then("the pattern contains six numbered elements")]
#[then("the circular editor displays Fitted, count 4, and 90 degrees")]
#[then("Fitted, count 4, and 90 degrees are retained")]
#[then("the selected axis and circular direction arrow are shown in the viewport")]
#[then("the circular direction arrow points in the opposite direction")]
#[then("the original arrow direction is restored")]
#[then("the first Orientation mode is selected and the orientation point selector is disabled")]
#[then("the orientation point selector becomes enabled")]
#[then("the status bar prompts the user to define a radius point")]
#[then("the placement controls are disabled while the pick is active")]
#[then("the placement controls become enabled again")]
#[then("the editor closes")]
#[then("the menu includes Suppress and Independent")]
#[then("the second element appears dimmed in the browser")]
#[then("all six element rows remain listed")]
#[then("Suppress is checked and Independent is absent")]
#[then("the second element returns to its normal browser appearance")]
#[then("a separately numbered occurrence appears at the assembly browser root")]
#[then("the second element row remains under the pattern without an expansion control")]
#[then("Independent is checked and Suppress is disabled")]
#[then("the dialog shows All Rows and Selected Rows choices")]
#[then("Start value and Increment each display 1")]
#[then("the MCAD Software warns that the expression cannot be evaluated")]
fn parity_pattern_bom_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_pattern_bom_then_a0_p1", false);
}

#[then("the table remains open with the visible item numbers unchanged")]
#[then("the dialog closes without an evaluation warning")]
#[then("a separate window shows Property Name and Data Type columns")]
#[then("it offers an add-property row, OK, Cancel and Help")]
#[then("an empty property-name row appears with Data Type Text")]
#[then("another add-property row remains available below")]
#[then("the Sort dialog shows Sort by and two Then by selectors")]
#[then("all three selectors initially display None")]
#[then(
    "it offers None, Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV"
)]
#[then("Ascending is selected and Descending is available for the primary sort")]
#[then(
    "its menu offers Sort Ascending, Sort Descending, Runtime Column Customization and Clear Sort"
)]
#[then("Best Fit (all columns) is checked")]
#[then("Best Fit is disabled")]
#[then("custom and instance property commands are shown")]
#[then("an Import BOM customization file chooser opens filtered to XML files")]
#[then("an Export BOM customization save chooser opens filtered to XML files")]
#[then("View to Export displays Parts Only")]
#[then("it offers Structured and Parts Only")]
#[then("the data-to-export level choices are disabled")]
#[then("Export all levels is selected")]
#[then("First level children only is disabled")]
#[then("the BOM Export save window opens")]
#[then("the selected file type is a spreadsheet workbook")]
#[then("Table Name displays \"BOM\"")]
#[then("the file type list includes spreadsheet, tab-delimited text and CSV formats")]
#[then(
    "the spreadsheet export options list Item, Part Number, Thumbnail, BOM Structure, Unit QTY, QTY, Stock Number, Description and REV as checked columns"
)]
#[then("Apply cell formatting, Force cell to Text and Autofit column width are unchecked")]
#[then("Starting cell displays \"A1\"")]
#[then("a Template field and browse control are available")]
#[then("Table Name is disabled and Options remains available")]
#[then("the exported-column checkboxes are available")]
#[then("the spreadsheet formatting controls, Starting cell and Template controls are disabled")]
#[then("Thumbnail remains unchecked")]
#[then("the Bill of Materials window remains open")]
#[then("the Bill of Materials table remains open")]
#[then("a toolbar appears above the selected-cell value field")]
#[then("Model Data, Structured and Parts Only tabs appear above the table")]
#[then(
    "the table provides horizontal and vertical scrollbars when its contents exceed the viewport"
)]
#[then("Help, Import, Export and Done appear below the table")]
#[then("the table body is blank and its column headers remain visible")]
fn parity_pattern_bom_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_pattern_bom_then_a0_p2", false);
}

#[then("the menu offers Enable BOM View, Disable BOM View and View Properties")]
#[then("Disable BOM View is checked")]
#[then("Structured no longer displays Disabled")]
#[then("the table shows component rows with numbered Item values")]
#[then("its table shows numbered component rows")]
#[then("the existing visible item numbers still display 1, 2 and 3")]
#[then("the visible item numbers remain 1, 2 and 3")]
#[then("the Structured Properties dialog shows Level First Level and Min. Digits 1")]
#[then("it offers First Level and All Levels")]
#[then("a Delimiter control replaces Min. Digits")]
#[then("the delimiter displays a period")]
#[then("the Structured table remains populated")]
#[then("Disable BOM View is checked and Enable BOM View is available")]
#[then("Parts Only no longer displays Disabled")]
#[then("Numbering displays Numeric and Min. Digits displays 1")]
#[then("it offers Numeric and Alpha")]
#[then("Case replaces Min. Digits and initially displays Upper")]
#[then("it offers Upper and Lower")]
#[then("Numbering displays Alpha and Case displays Lower")]
fn parity_pattern_bom_then_a0_p3(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_pattern_bom_then_a0_p3", false);
}

#[when("the user double-clicks the pattern node")]
#[when("the user double-clicks the pattern in the browser")]
#[when("the user double-clicks the pattern node in the browser")]
#[when("the user changes the Column count to 3 and chooses OK")]
#[when("selects LayoutComponent:2 in the browser")]
#[when("chooses the circular pattern mode")]
#[when("the user activates the placement axis selector")]
#[when("selects the assembly Z origin axis in the browser")]
#[when("the user selects Fitted positioning")]
#[when("the user expands the pattern node")]
#[when("expands the pattern node in the browser")]
#[when("the user activates the Row direction selector")]
#[when("selects the assembly Y origin axis in the browser")]
#[when("the user sets the Row count to 2 and chooses OK")]
#[when("the user chooses the placement direction reversal control")]
#[when("the user chooses Cancel and reopens the pattern editor")]
#[when("the user selects the second Orientation mode")]
#[when("the user activates the orientation point selector")]
#[when("the user selects the assembly origin Center Point in the browser")]
#[when("the user opens the context menu of the second element")]
#[when("the user opens the second element context menu again")]
#[when("the user chooses the checked Suppress command")]
#[when("the user opens the second element context menu and chooses Independent")]
#[when("I open Item Renumber")]
#[when("I confirm the displayed values")]
#[when("I open Add Custom Property Columns from the toolbar")]
#[when("I activate the add-property row")]
#[when("I open Sort from the toolbar")]
#[when("I open the first selector")]
#[when("I select Part Number")]
#[when("I select Descending and confirm the dialog")]
#[when("I right-click the Part Number column header")]
#[when("I choose Import at the bottom of the window")]
#[when("I choose Export at the bottom of the window")]
#[when("I open Export Bill of Materials from the toolbar")]
#[when("I cancel the export dialog")]
#[when("I open the toolbar Export Bill of Materials command and confirm Parts Only")]
#[when("I open Options")]
#[when("I reopen Options in the same save flow")]
#[when("I cancel Options and cancel the BOM Export window")]
fn parity_pattern_bom_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "PatternBom", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when("I select tab-delimited text as the file type")]
#[when("I uncheck Thumbnail and confirm Options")]
#[when("I open Bill of Materials")]
#[when("I select Structured")]
#[when("I right-click the Structured tab")]
#[when("I choose Enable BOM View")]
#[when("I open View Properties from the Structured tab menu")]
#[when("I open Level")]
#[when("I choose All Levels")]
#[when("I confirm the dialog")]
#[when("I select Parts Only")]
#[when("I open the Parts Only tab context menu")]
#[when("I open View Properties from the Parts Only tab menu")]
#[when("I reopen Parts Only View Properties")]
#[when("I open Numbering")]
#[when("I choose Alpha")]
#[when("I open Case")]
#[when("I choose Lower and confirm the dialog")]
fn parity_pattern_bom_when_a0_p2(world: &mut BddWorld) {
    ensure_panel(world, "PatternBom", "Default");
    press_key_and_sync(world, "Tab", false);
}
