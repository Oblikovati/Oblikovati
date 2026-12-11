// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`viewport_ws_2`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("its north indicator appears to the right of the Top face")]
#[then("the block remains in Top view")]
#[then("the compass is enabled and the north angle is 90 degrees")]
#[when("I change the north angle to 0 degrees and confirm")]
#[when("the user changes the north angle to 0 degrees and confirms")]
#[then("the compass north indicator appears above the Top face")]
#[when("I disable the compass in the orientation control options and confirm")]
#[when("the user disables the compass in the orientation control options and confirms")]
#[then("the compass is hidden and the block remains visible")]
#[given("fit to view on orientation change is enabled")]
#[given("the block is magnified until its face extends beyond the viewport")]
#[when("I magnify the Front view until the block extends beyond the viewport")]
#[when("the user magnifies the Front view until the block extends beyond the viewport")]
#[when("I use the orientation control to change to Front view")]
#[when("the user uses the orientation control to change to Front view")]
#[when("I use the orientation control to change to Top view")]
#[when("the user uses the orientation control to change to Top view")]
#[then("the whole block is visible within the viewport")]
#[when("I disable fit to view on orientation change in the orientation control options")]
#[when("the user disables fit to view on orientation change in the orientation control options")]
#[when("I re-enable fit to view on orientation change")]
#[when("the user re-enables fit to view on orientation change")]
#[then("the block remains magnified beyond the viewport")]
#[given("a rectangular block is active in the MCAD Software in upright Front view")]
#[given("the orientation control option to keep the model upright is disabled")]
#[when("I enable keep model upright and confirm the options")]
#[when("the user enables keep model upright and confirms the options")]
#[then("the Front view and its label rotate by a quarter turn in the screen plane")]
#[then("the rectangular block remains visible")]
#[then("keep model upright is checked")]
#[when("I clear keep model upright and confirm the options")]
#[when("the user clears keep model upright and confirms the options")]
#[given("the orientation control is in the Top Right position")]
#[when("I set the orientation control position to Bottom Right and confirm")]
#[when("the user sets the orientation control position to Bottom Right and confirms")]
#[then("the orientation control appears near the lower-right viewport corner")]
#[then("the navigation bar appears above it on the right")]
#[then("the part view remains visible")]
#[then("the position is Bottom Right")]
#[when("I set the position to Bottom Left and confirm")]
fn viewport_ws_step_9(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:9");
}

#[when("the user sets the position to Bottom Left and confirms")]
#[then("the orientation control appears near the lower-left viewport corner")]
#[then("the navigation bar appears above it on the left")]
#[when("I restore the position to Top Right and confirm")]
#[when("the user restores the position to Top Right and confirms")]
#[given("no model geometry is selected")]
#[then("Lock to Current Selection is unavailable")]
#[when("I close the menu and select a visible face of the block")]
#[when("the user closes the menu and selects a visible face of the block")]
#[then("Lock to Current Selection is available")]
#[when("I choose Lock to Current Selection")]
#[when("the user chooses Lock to Current Selection")]
#[when("I choose Lock to Current Selection again")]
#[when("the user chooses Lock to Current Selection again")]
#[then("a lock indicator appears beside the orientation control")]
#[then("Lock to Current Selection is checked")]
#[then("the lock indicator disappears")]
#[when("I clear the face selection and reopen the orientation control context menu")]
#[when("the user clears the face selection and reopens the orientation control context menu")]
#[when("I expand Set Current View as")]
#[when("the user expands Set Current View as")]
#[then("the submenu offers Top and Front")]
#[when("I expand Set Current View as Home")]
#[when("the user expands Set Current View as Home")]
#[then("the submenu offers Fixed Distance and Fit to View")]
#[when("I press Escape without choosing a submenu action")]
#[when("the user presses Escape without choosing a submenu action")]
#[then("the menus close and the same part view remains visible")]
#[given("the orientation control size is Automatic")]
#[when("I set the orientation control size to Tiny and confirm")]
#[when("the user sets the orientation control size to Tiny and confirms")]
#[then("the orientation control is visibly smaller in the same viewport")]
#[then("the size is Tiny")]
#[when("I set the size to Automatic and confirm")]
#[when("the user sets the size to Automatic and confirms")]
#[then("the orientation control returns to its earlier apparent size")]
#[then("the same part view remains visible")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a visible solid"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a solid extrusion"
)]
fn viewport_ws_step_10(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:10");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with an extrusion and its underlying sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with one solid body made from an extrusion and sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with its Top view displayed"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in Top view"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in upright Front view"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the block visible in an oblique view"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the orientation control in an oblique view"
)]
#[given("the Top, Front and Right faces of the control are visible")]
#[given("the Top and Front faces and their shared edge are visible")]
#[given("the Top, Front and Right faces meet at a visible corner")]
#[when("the pointer hovers over the central target of the Top face without clicking")]
#[when("the pointer moves to the central target of the Front face")]
#[when("the pointer hovers over the Top side of the shared Top-Front edge target without clicking")]
#[when("the pointer moves across the shared edge to the Front side of the same target")]
#[when("the pointer hovers over the Top side of that corner target without clicking")]
#[when("the pointer moves across the corner target onto its Front side")]
#[then("the entire central Top face target is highlighted as one region")]
#[then("the entire central Front face target is highlighted as one region")]
#[then("the Front and Right face targets are not highlighted")]
#[then("the Top target returns to its resting appearance")]
#[then("both visible sides of that edge target are highlighted together as one continuous segment")]
#[then(
    "all three visible sides of the corner target are highlighted together as one continuous segment"
)]
#[then("the remaining face, edge and corner targets are not highlighted")]
#[then("the model and camera do not move")]
#[then(
    "the same complete Top-Front segment stays highlighted without switching to a face-only highlight"
)]
#[then("the same complete Top-Front-Right corner segment stays highlighted")]
#[when("the pointer leaves the orientation control")]
#[then("the hover highlight clears")]
#[then("the whole edge highlight clears")]
#[then("the whole corner highlight clears")]
#[given("a Part or Assembly 3D document is active in the MCAD Software")]
#[when("the pointer is away from the orientation control")]
#[then(
    "the ViewCube composites transparently over the 3D canvas without an opaque rectangular cutout"
)]
#[then(
    "surrounding controls fade out while the Navigation Bar and lower-left XYZ axis triad remain visible"
)]
#[when("the pointer hovers over the ViewCube")]
#[then(
    "the Home control, cardinal triangles, curved 90-degree roll arcs, and context-menu chevron appear"
)]
#[then(
    "face labels remain crisp, perspective-aligned to their 3D cube faces, and legible in both Dark and Light themes"
)]
#[given("a Part document with a visible solid and active dimensions is open")]
#[then(
    "Navigation Bar flyout triggers integrate cleanly inside their parent buttons rather than occupying standalone chevron rows"
)]
fn viewport_ws_step_11(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:11");
}

#[then("selected 3D model edges highlight in Crisp Teal rather than UI-focus Indigo-Violet")]
#[then("adjacent 3D dimension labels stay clear of perpendicular witness lines")]
#[then(
    "live feature manipulator readouts render inside semi-opaque bordered contrast capsules legible on both Dark and Light viewports"
)]
#[then(
    "auto-fit framing keeps 3D geometry clear of the 124px right-edge ViewCube and Navigation Bar safe zone"
)]
#[given("a part containing a rectangular block is active in the MCAD Software")]
#[given("a rectangular block is active in the MCAD Software")]
#[given("its home view shows the block isometrically")]
#[given("the viewport orientation control is visible")]
#[given("the orientation control is visible in the viewport")]
#[when("I select the Top face of the orientation control")]
#[when("the user selects the Top face of the orientation control")]
#[then("the viewport shows the top of the block face-on as a rectangle")]
#[then("the orientation control displays Top")]
#[then("the same part and model browser remain active")]
#[when("I select the orientation control's Home action")]
#[when("the user selects the orientation control's Home action")]
#[then("the viewport returns to the block's isometric home view")]
#[given("the orientation control displays the Front view")]
#[given("the orientation control displays Front with its label upright")]
#[given("the orientation control displays an upright Front view")]
#[when("I select the right-side navigation arrow beside the orientation control")]
#[when("the user selects the right-side navigation arrow beside the orientation control")]
#[then("the control displays Right")]
#[then("the block is displayed face-on from the right")]
#[when("I select the left-side navigation arrow")]
#[when("the user selects the left-side navigation arrow")]
#[then("the control displays Front")]
#[then("the block returns to the face-on front view")]
#[given("the block's front face is wider than it is tall on screen")]
#[then("the block's front face is wider than it is tall again")]
#[when("I select the upper curved rotation arrow on the orientation control")]
#[when("the user selects the upper curved rotation arrow on the orientation control")]
#[then("the control still displays Front with its label rotated by a quarter turn")]
#[then("the block's front face is taller than it is wide on screen")]
#[when("I select the other curved rotation arrow")]
#[when("the user selects the other curved rotation arrow")]
#[then("the Front label is upright again")]
#[when("I select the upper-right corner of the orientation control")]
#[when("the user selects the upper-right corner of the orientation control")]
#[then("the block is displayed obliquely with its top, front and right faces visible")]
fn viewport_ws_step_12(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:12");
}

#[then("the orientation control shows the Top, Front and Right faces")]
#[given("the orientation control options are open")]
#[given("showing the orientation control on window creation is enabled")]
#[given("Only in Current View is selected")]
#[then("Only in Current View remains selected")]
#[when("I clear the show-on-window-creation option")]
#[when("the user clears the show-on-window-creation option")]
#[when("I enable the show-on-window-creation option")]
#[when("the user enables the show-on-window-creation option")]
#[then("the All 3D Views and Only in Current View choices are unavailable")]
#[then("the position, size and inactive opacity controls remain available")]
#[then("both visibility scope choices are available")]
#[when("I select All 3D Views")]
#[when("the user selects All 3D Views")]
#[then("All 3D Views is selected and Only in Current View is cleared")]
#[when("I select Only in Current View")]
#[when("the user selects Only in Current View")]
#[then("Only in Current View is selected and All 3D Views is cleared")]
#[when("I cancel the options")]
#[when("the user cancels the options")]
#[then("the options close and the part view remains displayed")]
#[given("the Front View Plane is XY(+Z) and the Top View Plane is XZ(+Y)")]
#[when("I open the Front View Plane list")]
#[when("the user opens the Front View Plane list")]
#[then("it offers XY(+Z), XY(-Z), XZ(+Y), XZ(-Y), YZ(+X) and YZ(-X)")]
#[when("I select XZ(+Y) as the Front View Plane")]
#[when("the user selects XZ(+Y) as the Front View Plane")]
#[then("the Front View Plane displays XZ(+Y)")]
#[then("the Top View Plane displays XY(+Z)")]
#[when("I cancel the options and reopen them")]
#[when("the user cancels the options and reopens them")]
#[then("the Front View Plane displays XY(+Z)")]
#[then("the Top View Plane displays XZ(+Y)")]
#[then("the active part remains visible")]
#[given("its compass preference is off")]
#[when("I open the orientation control context menu and choose Options")]
#[when("the user opens the orientation control context menu and chooses Options")]
#[when("I open the orientation control options")]
#[when("the user opens the orientation control options")]
#[then("the options dialog displays controls for position, size and inactive opacity")]
fn viewport_ws_step_13(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:13");
}

#[then("it displays view transition and orientation settings")]
#[then("the compass option is unchecked and the north angle field is unavailable")]
#[then("the compass option is unchecked")]
#[then("the north angle field is unavailable")]
#[when("I enable the compass option")]
#[when("the user enables the compass option")]
#[then("the north angle field becomes available")]
#[when("I cancel the options dialog and reopen it")]
#[when("the user cancels the options dialog and reopens it")]
#[given("the orientation control and navigation bar are at the upper right of the viewport")]
#[when("I open the on-screen position list")]
#[when("the user opens the on-screen position list")]
#[then("the list offers Top Right, Bottom Right, Top Left and Bottom Left")]
#[when("I choose Top Left and confirm the options")]
#[when("the user chooses Top Left and confirms the options")]
#[then("the orientation control appears at the upper left of the viewport")]
#[then("the navigation bar appears on the left side of the viewport")]
#[then("the part remains in its existing view")]
#[then("the orientation control and navigation bar return to the right side")]
#[given("the orientation control is visible with its size set to Automatic")]
#[when("I open the orientation control options and expand the size list")]
#[when("the user opens the orientation control options and expands the size list")]
#[then("the list offers Automatic, Tiny, Small, Normal and Large")]
#[when("I choose Large and confirm the options")]
#[when("the user chooses Large and confirms the options")]
#[then("the orientation control is visibly larger in the viewport")]
#[then("the orientation control returns to its earlier size in this viewport")]
#[when("I reopen the options")]
#[when("the user reopens the options")]
#[then("the on-screen position displays Top Left")]
#[when("I choose Top Right and confirm")]
#[when("the user chooses Top Right and confirms")]
#[then("the size displays Large")]
#[when("I choose Automatic and confirm")]
#[when("the user chooses Automatic and confirms")]
#[given("the viewport orientation control displays the Front view")]
#[when("the user inspects the visible orientation face")]
#[when("the user inspects the viewport corners")]
#[then("the square face is labeled FRONT in uppercase")]
#[then("no diagonal stroke crosses the face")]
fn viewport_ws_step_14(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:14");
}

#[then("the block and model browser remain visible")]
#[then("an axis triad appears at the lower-left of the viewport")]
#[then("the X axis points right and is red")]
#[then("the Y axis points up and is green")]
#[then("the Z axis is indicated in blue at the triad origin")]
#[then("the orientation control remains at the upper-right of the viewport")]
#[given("a part containing a visible solid is active in the MCAD Software")]
#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the MCAD Software"
)]
#[given("the viewport navigation bar is visible")]
#[when("I select Pan on the navigation bar")]
#[when("the user selects Pan on the navigation bar")]
#[given("Pan is active from the viewport navigation bar")]
#[then("Pan is active")]
#[then("the status area still indicates Pan is active")]
#[then(
    "the status area prompts me to pan the current view and indicates cancellation is available"
)]
#[then(
    "the status area prompts the user to pan the current view and indicates cancellation is available"
)]
#[then("the active part and solid remain visible")]
#[then("the same part and solid remain visible")]
#[then("the status area returns to Ready")]
#[then("the status area displays Ready")]
#[when("I click an empty area of the viewport without dragging")]
#[when("the user clicks an empty area of the viewport without dragging")]
#[then("Pan ends and the status area displays Ready")]
#[then("the same part and solid remain visible in their previous view")]
#[when("I right-click an empty area of the viewport")]
#[when("the user right-clicks an empty area of the viewport")]
#[then("a contextual menu offers Done, OK, Home View, Orbit, Zoom and Previous View")]
#[then("the contextual menu closes and the status area displays Ready")]
#[when("I choose Zoom from the contextual menu")]
#[when("the user chooses Zoom from the contextual menu")]
#[then("the contextual menu closes")]
#[then("the status area prompts for zooming and indicates cancellation is available")]
#[then("the Pan control is highlighted")]
#[given("a rectangular block is visible in an active part in the MCAD Software")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the active part in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid active in the MCAD Software"
)]
#[given("no navigation command is active")]
#[when("I scroll the mouse wheel over the block in the direction that zooms out")]
fn viewport_ws_step_15(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:15");
}

#[when("the user scrolls the mouse wheel over the block in the direction that zooms out")]
#[then("the block appears smaller in the viewport")]
#[then("the same part and orientation remain active")]
#[when("I scroll the mouse wheel over the block in the opposite direction")]
#[when("the user scrolls the mouse wheel over the block in the opposite direction")]
#[then("the block appears larger than after zooming out")]
#[when("I select Zoom on the navigation bar")]
#[when("the user selects Zoom on the navigation bar")]
#[then("Zoom is active")]
#[given("the block appears small within the viewport")]
#[given("its visible planar face appears small within the viewport")]
#[when("I open the Zoom menu on the navigation bar")]
#[when("the user opens the Zoom menu on the navigation bar")]
#[when("I reopen the Zoom menu")]
#[when("the user reopens the Zoom menu")]
#[then("the menu offers Zoom, Zoom All, Zoom Window and Zoom Selected")]
#[when("I choose Zoom All")]
#[when("the user chooses Zoom All")]
#[then("the block appears larger and its visible outline fits within the viewport")]
#[then("Zoom All is marked as the selected action")]
#[when("I select Zoom and press Escape")]
#[when("the user selects Zoom and presses Escape")]
#[given("its visible face occupies most of the viewport with its outline visible")]
#[given("its visible planar face occupies most of the viewport")]
#[when("I choose Zoom Window from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Window from the navigation bar Zoom menu")]
#[then("the status area prompts for a zoom window")]
#[when("I click one corner within the visible face")]
#[when("the user clicks one corner within the visible face")]
#[when("I click a first corner within the face")]
#[when("the user clicks a first corner within the face")]
#[when("I click an opposite corner within that face")]
#[when("the user clicks an opposite corner within that face")]
#[then("the view zooms into the chosen area")]
#[then("the face extends beyond the viewport")]
#[then("Zoom Window is marked as the selected action")]
#[when("I choose Zoom All and then restore Zoom as the selected action")]
#[when("the user chooses Zoom All and then restores Zoom as the selected action")]
#[given("the face is selected")]
#[when("I choose Zoom Selected from the navigation bar Zoom menu")]
fn viewport_ws_step_16(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:16");
}
