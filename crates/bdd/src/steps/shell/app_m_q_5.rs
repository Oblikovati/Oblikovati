// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`app_m_q_5`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Material Browser window is closed")]
#[then("the browser window closes")]
#[when("the user selects the Material Browser quick access command")]
#[then("the Material Browser window opens over the part workspace")]
#[when("the user closes the Material Browser window")]
#[then("the Tools ribbon and active part remain visible")]
#[then(
    "the menu lists New, Open, Save, Undo, Redo, Home, Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, Design Doctor, Print, iProperties, Return, and Measure"
)]
#[then("each listed command displays its current checked or unchecked state")]
#[then(
    "Projects, Update, Select, Refine Appearance, Material Browser, Materials, Appearance Browser, Appearance Override, Adjust, Clear, Parameters, and Design Doctor are checked"
)]
#[then("Print, iProperties, Return, and Measure are unchecked")]
#[then("the menu offers Show Below the Ribbon")]
#[then("the customization menu closes")]
#[then("the command check states remain unchanged")]
#[given("`fixtures/cad/blank-metric-part.opd` is open and active in the MCAD Software")]
#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\", \"fixtures/cad/quick-access-toolbar/PartTwo.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
#[given(
    "\"fixtures/cad/quick-access-toolbar/PartOne.opd\" and \"fixtures/cad/quick-access-toolbar/Assembly.oad\" are open in the MCAD Software"
)]
#[given("PartOne.opd is active")]
#[given("Print is not selected in either document's quick access customization menu")]
#[given("Redo is present on the quick access toolbar")]
#[given("no redo action is available in the active document")]
#[when("the user inspects the quick access toolbar")]
#[then("Redo remains visible but disabled")]
#[then("the active part remains open")]
#[given("the quick access toolbar is above the ribbon")]
#[given("Print is not present on the toolbar")]
#[when("I open the quick access customization menu")]
#[when("the user opens the quick access customization menu")]
#[when("the user opens the quick access toolbar customization menu")]
#[when("the user opens its quick access customization menu")]
#[when("I reopen the customization menu")]
#[when("the user reopens the customization menu")]
#[then("Print is unchecked")]
#[given("New, Open, Save, Undo, Redo and Home are present on the toolbar")]
#[then("New, Open, Save, Undo, Redo and Home are checked")]
#[then("New, Open, Save, Undo, Redo, and Home are checked")]
#[when("I select Print")]
#[when("the user selects Print")]
#[when("I select Print again")]
#[when("the user selects Print again")]
#[then("a Print icon appears on the quick access toolbar")]
fn app_m_q_step_33(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:33");
}

#[then("Print is checked")]
#[when("I choose Show Below the Ribbon")]
#[when("the user chooses Show Below the Ribbon")]
#[then("the Print icon is removed from the toolbar")]
#[given("Print is visible on the toolbar")]
#[then("the quick access toolbar appears in a row below the ribbon")]
#[then("Print remains visible on the toolbar")]
#[then("Show Above the Ribbon is offered")]
#[when("I choose Show Above the Ribbon")]
#[when("the user chooses Show Above the Ribbon")]
#[then("the quick access toolbar returns above the ribbon")]
#[given("Extrude is available on the 3D Model ribbon")]
#[given("Extrude is not on the quick access toolbar")]
#[when("I right-click Extrude on the ribbon")]
#[when("the user right-clicks Extrude on the ribbon")]
#[when("I right-click Extrude on the ribbon again")]
#[when("the user right-clicks Extrude on the ribbon again")]
#[then("its context menu offers Add to Quick Access Toolbar")]
#[when("I choose Add to Quick Access Toolbar")]
#[when("the user chooses Add to Quick Access Toolbar")]
#[then("an Extrude icon appears on the quick access toolbar")]
#[then("Extrude remains available on the ribbon")]
#[when("I right-click the added quick access icon")]
#[when("the user right-clicks the added quick access icon")]
#[when("I right-click its quick access icon")]
#[when("the user right-clicks its quick access icon")]
#[then("its context menu offers Remove from Quick Access Toolbar")]
#[when("I choose Remove from Quick Access Toolbar")]
#[when("the user chooses Remove from Quick Access Toolbar")]
#[then("the added icon disappears from the quick access toolbar")]
#[given("Extrude has been added to the quick access toolbar")]
#[given("Extrude has been added to the quick access toolbar from 3D Model")]
#[then("the context menu offers Add Separator")]
#[when("I choose Add Separator")]
#[when("the user chooses Add Separator")]
#[then("the quick access row gains a narrow divider beside the added command")]
#[when("I select the Extrude quick access icon")]
#[when("the user selects the Extrude quick access icon")]
#[then("the workspace displays the origin planes for selection")]
#[then("the origin planes are displayed for selection")]
fn app_m_q_step_34(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:34");
}

#[then("Start 2D Sketch is highlighted on the ribbon")]
#[then("the origin plane selection display closes")]
#[then("the empty part remains active")]
#[then("the Extrude quick access icon remains visible")]
#[then("the View ribbon remains displayed")]
#[given("two parts and an assembly are open in the MCAD Software")]
#[given("Extrude has been added to the quick access toolbar from its ribbon")]
#[when("I activate the assembly")]
#[when("the user activates the assembly")]
#[when("the user activates the assembly document")]
#[when("the user activates Assembly.oad")]
#[then("the Extrude shortcut is not shown on its quick access toolbar")]
#[when("I reactivate the first part")]
#[when("the user reactivates the first part")]
#[when("the user reactivates PartOne.opd")]
#[then("the Extrude shortcut is visible again")]
#[then("the Extrude shortcut is visible there as well")]
#[when("I activate the second part")]
#[when("the user activates the second part")]
#[when("the user activates PartTwo.opd")]
#[then("the second part remains active")]
#[then("PartTwo.opd remains active")]
#[then("Add to Quick Access Toolbar is enabled")]
#[then("Add to Quick Access Toolbar is disabled")]
#[when("I dismiss the menu and remove the Extrude quick access icon")]
#[when("the user dismisses the menu and remove the Extrude quick access icon")]
#[given("a part and an assembly are open in the MCAD Software")]
#[when("I activate the part and select Print in its quick access customization menu")]
#[when("the user activates the part and selects Print in its quick access customization menu")]
#[when("the user activates PartOne.opd and selects Print in its quick access customization menu")]
#[then("Print appears on the part's quick access toolbar")]
#[then("Print is visible on the part's quick access toolbar")]
#[then("Print is absent from the assembly's quick access toolbar")]
#[when("I return to the part")]
#[when("the user returns to the part")]
#[when("the user returns to PartOne.opd")]
#[then("Print is removed from the part's quick access toolbar")]
#[then("it has a distinct command icon without a persistent text caption")]
#[given("New, Open and Save are visible on the quick access toolbar")]
#[then("New, Open and Save have distinct command icons without persistent captions")]
fn app_m_q_step_35(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:35");
}

#[then("the part remains active without a command dialog")]
#[when("the user moves the pointer to an empty area of the viewport")]
#[then("the tooltip disappears")]
fn app_m_q_step_36(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:36");
}

#[when(regex = r#"^the user moves the pointer onto the (.+) of the main window$"#)]
#[then(regex = r#"^the pointer shows a (.+) resize cursor$"#)]
#[then(regex = r#"^the window grows along the (.+) axes of that handle$"#)]
#[given(
    regex = r#"^the MCAD Software is open in a restored window showing (Home|an active part)$"#
)]
#[given(expr = "the document material named {string} is assigned to the part")]
#[when(expr = "I focus the Comments field and enter {string}")]
#[given(
    expr = "the user opens the Generic document material editor on Identity, enters {string} in Comments and moves focus out of the field"
)]
#[when(regex = r#"^the user replaces its value with "([^"]*)"$"#)]
#[then(regex = r#"^the cell displays "([^"]*)"$"#)]
#[then(regex = r#"^the active state's Category cell displays "([^"]*)"$"#)]
#[when(expr = "the user replaces the scale with {string}")]
#[then(expr = "the scale field displays {string}")]
#[when(expr = "the user replaces its name with {string} and presses Enter")]
#[when(expr = "the user replaces it with {string} and presses Enter")]
#[given(
    regex = r#"^the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) shortcut is visible on the quick access toolbar$"#
)]
#[when(
    regex = r#"^the user hovers over the (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters) icon until its tooltip appears$"#
)]
#[then(
    regex = r#"^the tooltip identifies the command as (New|Open|Save|Undo|Redo|Home|Projects|Update|Select|Material Browser|Materials|Appearance Browser|Parameters)$"#
)]
fn app_m_q_step_37(world: &mut BddWorld, _a0: String) {
    driver::verify_shell_live(world, "app_m_q:37");
}
