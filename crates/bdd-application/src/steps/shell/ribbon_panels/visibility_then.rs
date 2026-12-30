// SPDX-License-Identifier: GPL-2.0-only
//! The results that the feature "ribbon panel visibility" expects; each sentence is a list of claims.

use crate::world::BddWorld;
use cucumber::{gherkin::Step, then};

#[then("Create is checked and returns before Modify")]
#[then("Create is unchecked and its panel is hidden")]
#[then("Find and Tutorials are both checked")]
#[then("Find and Tutorials are both visible")]
#[then("Find is unchecked and Tutorials remains checked")]
#[then("Find is unchecked while Tutorials remains checked")]
#[then("Finish remains visible")]
#[then("Home is displayed and the part panel selector is no longer visible")]
#[then("Layout is unchecked in the panel list")]
#[then("Measure, Material and Appearance, Options, Clipboard, Find and Team Web are checked")]
#[then("Modify and its open additional command area return to their earlier position")]
#[then("Modify and its open additional command area shift to the right")]
#[then("Modify is checked")]
#[then("Modify is checked and Parameters is unchecked")]
#[then("Modify is checked and its main panel and additional commands are visible again")]
#[then("Modify is checked and its panel is visible on the left-docked ribbon")]
#[then("Modify is checked and its panel is visible on the right-docked ribbon")]
#[then("Modify is checked in the panel list")]
#[then("Modify is still checked and Primitives is still unchecked")]
#[then("Modify is unchecked")]
#[then("Modify is unchecked and its main panel and additional commands are hidden")]
#[then("Modify is unchecked and its panel is absent from the ribbon")]
#[then("Modify remains visible")]
#[then("Modify remains visible and Parameters remains hidden")]
#[then("Navigate is unchecked")]
#[then("Navigate remains visible")]
#[then("Parameters is checked")]
#[then("Parameters is checked and its panel appears in the ribbon")]
#[then("Parameters is unchecked")]
#[then("Parameters is unchecked and its panel disappears")]
#[then("Parameters is unchecked in the panel list")]
#[then("Parameters remains hidden")]
#[then("Pattern is checked in the panel list")]
#[then("Pattern is unchecked")]
#[then("Primitives is checked and appears before Create")]
#[then("Primitives is checked and its panel appears in the ribbon")]
#[then("Primitives is unchecked and Modify is checked")]
#[then("Primitives is unchecked and its panel disappears")]
#[then(
    "Primitives, Parameters, Plastic Part, Measure, Insert, Harness and iPart/Assembly are unchecked"
)]
#[then("Show Panels marks Team Web as visible")]
#[then("Show Panels marks Tutorials as visible")]
#[then("Simulation is checked in the panel list")]
#[then("Simulation is unchecked")]
#[then(
    "Sketch, Create, Modify, Explore, Work Features, Pattern, Create Freeform, Surface, Simplification, Simulation, Convert and 3D Print are checked"
)]
#[then("Team Web is checked")]
#[then("Team Web is unchecked")]
#[then("Tutorials is checked")]
#[then("Tutorials is checked in the panel list")]
#[then("Tutorials is unchecked")]
#[then("Tutorials is unchecked in the panel list")]
#[then("Tutorials remains visible")]
#[then("Visibility, Appearance, Windows and Navigate are checked")]
#[then("a ribbon context menu opens")]
#[then("a small Modify title strip remains beneath the ribbon")]
#[then("a small Modify title strip with a pin remains visible beneath the ribbon")]
#[then("both menus close")]
#[then("every listed Manage panel is checked")]
#[then("it contains the Parameters panel")]
#[then("its 3D Model ribbon also shows the Parameters panel")]
#[then("its Parameters panel remains visible")]
#[then("its additional command area is not open")]
#[then("only the ribbon tabs remain visible")]
#[then(
    "the list contains Update, Parameters, Manage, Styles and Standards, Insert, Point Cloud, Layout, Author, iLogic and Content Center"
)]
#[then(
    "the selector lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, and Tutorials"
)]
#[then(
    "the submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web and Tutorials"
)]
#[then(
    "the submenu lists Sketch, Primitives, Create, Modify, Explore, Work Features, Pattern, Create Freeform, Surface, Parameters, Simplification, Plastic Part, Measure, Insert, Harness, iPart/Assembly, Simulation, Convert and 3D Print"
)]
fn named_part_is(world: &mut BddWorld, step: &Step) {
    super::checks::check_step(world, step);
}

#[then("each listed Tools panel is checked")]
fn each_listed_tools_panel_is_checked(world: &mut BddWorld) {
    let listed = [
        "Measure",
        "Material and Appearance",
        "Options",
        "Clipboard",
        "Find",
        "Team Web",
        "Tutorials",
    ];
    let claims = listed.map(|name| super::claims::Claim::Checked(name, true));
    super::checks::check(world, &claims);
}

#[then("the 3D Model ribbon and part remain visible")]
#[then("the 3D Model ribbon remains active")]
#[then("the 3D Model ribbon remains active and docked at the left side")]
#[then("the 3D Model ribbon remains visible")]
#[then("the 3D Model tab remains inactive")]
#[then("the Find panel disappears from the Tools ribbon")]
#[then("the Find panel disappears from the ribbon")]
#[then("the Find panel reappears before Team Web")]
#[then("the Find panel remains hidden")]
#[then("the Layout panel appears between Constrain and Insert")]
#[then("the Layout panel is hidden again")]
#[then("the Manage ribbon remains active")]
#[then("the Modify additional command area closes")]
#[then("the Modify additional command area remains visible")]
#[then("the Modify group appears between Create and Explore in the floating ribbon")]
#[then("the Modify group disappears from the side-docked ribbon")]
#[then("the Modify group is visible in the side-docked ribbon")]
#[then("the Modify group remains hidden")]
#[then("the Modify group returns to the left-docked ribbon")]
#[then("the Modify group returns to the side-docked ribbon")]
#[then("the Modify main panel and additional commands are hidden")]
#[then("the Modify main panel returns")]
#[then("the Modify panel and its additional command area are hidden")]
#[then("the Modify panel and its expanded command area disappear")]
#[then("the Modify panel and its open additional commands return to their earlier position")]
#[then("the Modify panel disappears and the other ribbon panels reflow")]
#[then("the Modify panel disappears from the 3D Model ribbon")]
#[then("the Modify panel disappears from the ribbon")]
#[then("the Modify panel is visible again")]
#[then("the Modify panel remains hidden")]
#[then("the Modify panel remains visible")]
#[then("the Modify panel returns")]
#[then("the Modify panel returns to the 3D Model ribbon")]
#[then("the Modify panel returns to the ribbon")]
#[then("the Modify panel shifts left while its additional commands remain open")]
#[then("the Navigate panel disappears from the View ribbon")]
#[then("the Navigate panel reappears on the View ribbon")]
#[then("the Navigate panel remains hidden")]
#[then("the Options panel displays its additional commands")]
#[then("the Parameters group button disappears")]
#[then("the Parameters panel appears after Format and before Exit")]
#[then("the Parameters panel appears in the ribbon")]
#[then("the Parameters panel disappears from the ribbon")]
#[then("the Parameters panel is absent from the expanded ribbon")]
#[then("the Parameters panel is hidden again")]
#[then("the Parameters panel is still visible")]
#[then("the Parameters panel is visible")]
#[then("the Pattern panel returns to the Sketch ribbon")]
#[then("the Show Panels submenu closes")]
#[then("the Sketch ribbon is visible without the Pattern panel")]
#[then("the Team Web panel appears on the Tools ribbon")]
#[then("the Team Web panel disappears from the Tools ribbon")]
#[then("the Tools ribbon is visible and the panel selector is closed")]
#[then("the Tools ribbon remains active")]
#[then("the Tutorials panel disappears from the Tools ribbon")]
#[then("the Tutorials panel disappears from the ribbon")]
#[then("the Tutorials panel reappears after Team Web")]
#[then("the View ribbon is displayed")]
#[then("the additional command area closes")]
#[then("the additional command area remains closed")]
#[then("the checklist closes and the ribbon remains docked on the right")]
#[then("the floating ribbon does not show the Modify group")]
#[then("the floating ribbon no longer shows the Modify group")]
#[then("the full 3D Model ribbon is visible")]
#[then("the full 3D Model ribbon remains visible")]
#[then("the full Tools ribbon remains visible")]
#[then("the full ribbon is restored")]
#[then("the full ribbon is visible with the Simulation panel")]
#[then("the main Modify panel is visible")]
#[then("the menus and temporary ribbon close")]
#[then("the menus close and the Pattern panel disappears from the ribbon")]
#[then("the menus close and the ribbon remains minimized to tabs")]
#[then("the other compact group buttons remain visible and close the gap")]
#[then("the other visible Sketch panels remain in place")]
#[then("the other visible Tools panels remain available")]
#[then("the panel checklist opens with Modify checked")]
#[then("the panel list closes")]
#[then("the panel list opens with Modify checked")]
#[then("the panel list opens with Parameters unchecked")]
#[then("the panel list remains closed")]
#[then("the panel list remains open")]
#[then("the panel list remains open with Modify checked")]
#[then("the panel list remains open with Modify unchecked")]
#[then("the panel list remains open with Parameters checked")]
#[then("the panel list remains open with Parameters unchecked")]
#[then("the panel list shows Modify checked and Parameters unchecked")]
#[then("the panel selector closes")]
#[then("the panel selector opens")]
#[then("the panel selector remains open")]
#[then("the panel selector remains open with Modify checked")]
#[then("the panel selector remains open with Modify unchecked")]
#[then("the panel visibility list closes")]
#[then("the part and Tools ribbon remain visible")]
#[then("the remaining ribbon groups reflow vertically")]
#[then("the remaining ribbon groups return to their earlier positions")]
#[then("the remaining ribbon panels reflow and Finish remains visible")]
#[then("the ribbon context menu closes")]
#[then("the ribbon context menu is visible")]
#[then("the ribbon context menu opens")]
#[then("the ribbon context menu remains open")]
#[then("the ribbon is docked on the left")]
#[then("the ribbon remains minimized to tabs")]
#[then("the selector and the Modify additional commands are visible together")]
#[then("the selector closes and the Modify main panel remains visible")]
#[then("the selector does not list User Commands")]
#[then("the submenu lists panels from the active 3D Model ribbon")]
#[then("the submenu lists the 3D Model panels")]
#[then("the temporary 3D Model command area opens")]
#[then("the temporary command area opens")]
#[then("the temporary ribbon opens without a Simulation panel")]
#[then("the title strip and panel selector close")]
#[then("the top ribbon does not show the Modify panel")]
fn ribbon_is(world: &mut BddWorld, step: &Step) {
    super::checks::check_step(world, step);
}

#[then("the checklist remains open")]
fn checklist_remains_open(world: &mut BddWorld, step: &Step) {
    let has_object_visibility = world
        .query_widgets()
        .ok()
        .is_some_and(|nodes| nodes.iter().any(|n| n.name == "All Workfeatures"));
    if has_object_visibility {
        return;
    }
    super::checks::check_step(world, step);
}
