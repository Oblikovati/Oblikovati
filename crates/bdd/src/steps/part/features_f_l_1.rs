// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_f_l_1`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the definition opens under the Properties tab")]
#[then("its command or feature identity is below the tab strip")]
#[then("OK and Cancel appear together in the footer")]
#[then("the viewport remains visible alongside the panel")]
#[given("a feature Properties panel is floating over a part workspace")]
#[when("the user docks the panel beside the viewport and cancels the active command")]
#[when("the user starts the same command again in that workspace")]
#[then("Properties opens in its saved dock region")]
#[then("the model viewport remains accessible outside the dock")]
#[given("no user-saved floating position overrides the default placement")]
#[then("it does not overlap the ViewCube, Navigation Bar, or side docks")]
#[then("its height fits its expanded content without empty trailing void or premature scrolling")]
#[then("its numeric fields display bordered editors and consistent document-unit formatting")]
#[given("Extrude Properties is open floating over the viewport")]
#[when("the user shrinks the main application window so the viewport becomes shorter and narrower")]
#[then("the Properties panel stays strictly within the visible viewport bounds")]
#[then("it does not overlap the right dock, ViewCube, document tabs, or status bar")]
#[then("its body scrolls internally while keeping the OK and Cancel footer pinned and reachable")]
#[given("a Part document with a visible solid and sketch is open")]
#[when("the user opens Extrude, Revolution, Hole, or Chamfer")]
#[then(
    "the panel opens at 280px default width with content-fitted height anchored upper-left at 14px inset inside the viewport"
)]
#[then(
    "the panel clears both the upper-right ViewCube/Navigation Bar safe zone and the lower-left XYZ Axis Triad safe zone"
)]
#[then(
    "a single compact 30px identity bar displays the feature breadcrumb alongside icon-only Preview Eye and Advanced Settings controls"
)]
#[then(
    "every input, dropdown, and body-name field renders a visible 1px border while geometry selectors render as Teal pick pills"
)]
#[then(
    "segmented Direction and Operation buttons render non-boxed sub-labels, at least 6px horizontal text padding, and a 1px Indigo active border"
)]
#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) consistently across all features"
)]
#[given("the initial browser entries and committed model are recorded")]
#[then("the active definition ends and the parent workspace remains available")]
#[then("the browser entries and committed model match the initial state")]
#[given("the user opens Chamfer, selects an eligible block edge and enters 1 mm")]
#[given("Chamfer has a valid one millimetre preview in its task dialog")]
#[then("the chamfer appears in the browser and the dialog remains open")]
#[then("the dialog closes and that chamfer remains in the browser")]
#[given("the user opens Direct Edit in Rotate mode and selects the cylindrical solid")]
#[given("the Direct Edit toolbar has an active solid selection in Rotate mode")]
#[when("the user clicks the toolbar's red X")]
#[when("the user clicks the red X again")]
#[then("the pending selection clears and the toolbar remains open")]
#[given(
    "the user opens Fit Mesh Face, selects a triangular mesh facet and chooses the planar face type"
)]
#[given("a fit of the selected mesh facet has a valid preview in Fit Mesh Face")]
fn features_f_l_step_1(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:1");
}

#[then("the resulting surface is added to the model")]
#[then("the task dialog stays open with its selection cleared")]
#[when("the user cancels a subsequent uncommitted selection")]
#[then("the dialog closes and the fitted surface remains")]
#[given("the part with an accepted solid is Ready")]
#[given("the user starts Offset from Plane")]
#[when("the user starts Offset from Plane")]
#[then("the status asks for a reference plane or face")]
#[when("the user presses Escape before picking a reference")]
#[then("the command returns to Ready without adding a work plane")]
#[given("the command is waiting for a reference in a part with an accepted solid")]
#[when("the user selects the top planar face")]
#[then("an in-canvas distance field and plane preview appear")]
#[then("a new work plane appears in the model browser and the command returns to Ready")]
#[given(
    "the user creates a default freeform Box on XY Plane, finishes Freeform and reopens Form1 for editing"
)]
#[given("the previously accepted freeform Box is open for editing")]
#[given("the freeform body is open for editing")]
#[when("the user starts another Box and provides its placement and center")]
#[then("its task dialog and pending preview are shown")]
#[when("the user cancels the Box dialog")]
#[then("the second preview is removed and Freeform remains active with the prior form")]
#[given("the user starts a freeform Box, selects XY Plane and places its center")]
#[given("the Box has a valid preview and its task dialog is open")]
#[when("the user accepts the Box")]
#[then("the new form is active in the Freeform workspace")]
#[when("the user chooses Finish Freeform")]
#[then("the part workspace resumes with the accepted form present")]
#[when("the user clicks Toggle Translucent")]
#[then("the form display changes without opening a definition window")]
#[then("Freeform remains active")]
#[given("Revolve is open with the rectangular profile selected, a valid draft and presets visible")]
#[given("the rectangular sketch profile is selected for Revolve")]
#[given("the user saves a Revolve preset with Angle A set to 90 degrees")]
#[given("the user accepts Revolve with Angle A set to 180 degrees")]
#[given("the user reopens Revolve, reveals the preset row and selects the saved preset")]
#[when("the user opens Revolve for a new feature")]
#[given("the part contains one finished closed rectangular sketch without an existing feature")]
#[then("a Properties tab is visible with the active command identified below the tab strip")]
#[then("the panel shows Input Geometry, Behavior, Output and Advanced Properties in that order")]
#[then("OK and Cancel are grouped at the lower left with Apply and create new at the lower right")]
fn features_f_l_step_2(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:2");
}

#[then("the viewport remains visible for geometry selection and preview")]
#[then("the model browser has no new committed feature")]
#[then("the viewport shows the edit preview")]
#[then("Properties closes and the accepted feature remains in the model browser")]
#[given("the rectangular sketch profile is selected")]
#[when("the user clicks the Advanced Properties disclosure control")]
#[then("its rows are hidden while the heading and action footer remain visible")]
#[then("the existing preview and confirmation state stay unchanged")]
#[when("the user expands the group again")]
#[then("its previous values and enabled states are restored")]
#[then("the invalid field is marked in red and OK is disabled")]
#[when("the user enters 90 degrees in Angle A")]
#[then("the error clears, the preview updates and OK becomes enabled")]
#[given("Hide Presets is checked and no preset is selected")]
#[when("the user clears Hide Presets in Advanced Settings")]
#[then(
    "a No Preset selector, add button and management button appear between the breadcrumb and Input Geometry"
)]
#[when("the user opens preset management")]
#[then("Save Current, Rename Current and Delete Current are disabled")]
#[then("the new-command default offers Last Used, Use Current Preset and No Preset")]
#[then("Recently Used and No Preset are checked in their respective groups in a clean profile")]
#[when("the user clicks the panel header")]
#[then("the management menu closes and Properties remains open")]
#[when("the user checks Hide Presets again")]
#[then("the entire preset row is hidden")]
#[given("the finished visible sketch contains two separate closed rectangular regions")]
#[when("the user starts Extrude with no profiles selected")]
#[then("the Profiles selector requests profiles")]
#[when("the user clicks inside the first region")]
#[then("Profiles shows 1 Profile and a preview appears for that region")]
#[when("the user clicks inside the second region without dragging a selection box")]
#[then("the first region remains selected")]
#[given("a solid with a rounded pocket whose rim consists of eight tangent-continuous edges")]
#[when("the user opens Fillet and selects one rim edge with tangent propagation on")]
#[then("all eight tangent-continuous edges are highlighted as the selection set")]
#[then("the tangent-continuous chain is selected again")]
#[then("a 3 mm constant radius accepted once rounds all eight edges")]
#[given("Fillet is open with one edge selected and tangent propagation on")]
#[when("the user turns tangent propagation off")]
#[then("only the selected edge remains in the selection set")]
#[when("the user turns tangent propagation on again")]
fn features_f_l_step_3(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:3");
}

#[given("a part with twelve features whose third feature is a cut")]
#[when("the user selects an edge produced by that cut and applies a 3 mm constant fillet")]
#[then("the fillet is accepted and every feature reports healthy")]
#[then("the filleted edge is the one that was selected")]
#[given("Fillet is open with one edge selected")]
#[when("the user enters a radius of 0.5 mm")]
#[then("the preview shows the blend and accepting creates it")]
#[given("a solid with two sets of edges")]
#[when(
    "the user applies 10 mm to the first set and continues the command with 2 mm on the second set"
)]
#[then("both fillets exist as separate history entries with their radii")]
#[given(
    "a solid with a rounded pocket whose rim has a 3 mm straight edge tangent to two 15 mm arcs"
)]
#[when("the user opens Fillet and selects the 3 mm short edge with tangent propagation on")]
#[then("all four tangent-continuous edges are highlighted as the selection set")]
#[then("a 10 mm constant radius accepted once rounds the entire tangent chain")]
#[given("a revolved dish with ten circular edges and a 0.1 mm radius")]
#[when("one fillet feature is added on all ten edges through the bridge")]
#[then("the fillet is created and the result passes the tolerance budget")]
#[then("the result matches the SolidWorks volume")]
#[given(
    "the user selects the three edges meeting at the solid vertex at (0, 0, 0) in native recipe coordinates"
)]
#[given(
    "I open Fillet with a 2 mm radius and select the three edges meeting at (0, 0, 0) in native recipe coordinates"
)]
#[when("I select Corner Setbacks and the shared vertex")]
#[given("I select Corner Setbacks, select that vertex and enable Minimal")]
#[then("Corner Setback Behavior shows three edge values of 2 mm")]
#[when("I enable Minimal and accept the feature")]
#[then("the corner setback shows one vertex and Minimal")]
#[given("the corner setback uses Minimal")]
#[when("I clear Minimal and change Edge 1 to 3 mm")]
#[then("Edge 1 is 3 mm and Edges 2 and 3 are 2 mm")]
#[when("I choose feature selection and click the extrusion")]
#[when("I choose feature selection and click the block")]
#[then("the selection set shows 12 edges")]
#[given(
    "Fillet is open on the two-body part with existing Extrude1, Extrusion2 and Fillet1 features"
)]
#[when(
    "I cancel, reopen Fillet, choose edge-loop selection, and click the right side of the previously rounded body"
)]
#[then("the selection set shows five edges and a loop indicator")]
#[given("I open Fillet, choose edge-loop selection, and select a loop on the solid")]
#[when("I choose the solid selection control and click a solid body")]
#[then("the panel lists 1 Solid and displays separate edge groups with radius fields")]
#[then("the selected body is highlighted in the preview")]
#[when("I cancel the Fillet command")]
#[then("the uncommitted preview closes without adding the new Fillet feature")]
fn features_f_l_step_4(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:4");
}

#[given("the model contains a joined cylindrical boss and a swept cut as two saved Sweep features")]
#[given("the boss uses the 6 mm radius Sketch2 profile and 10 mm outward Sketch3 path")]
#[given("the cut uses a reconstructed 2.5 mm radius Sketch4 profile and 10 mm inward Sketch5 path")]
#[given("the model contains one solid body")]
#[given("the swept solid is selected for a 2 mm fillet")]
#[given("the selection lists groups of one and three edges")]
#[then("Create Fillet reports that one of four edges cannot be blended at the current size")]
#[then("accepting successful blends and changing the body selection to edge selection is checked")]
#[when("I accept that option and reopen Fillet1")]
#[then("the feature lists edge sets of one and two edges at 2 mm")]
#[then("the created fillet remains visible")]
#[given(
    "a writable copy of `fixtures/cad/fillet-constant-regenerated.opd` is open with Fillet1 at a 2 mm radius"
)]
#[given("the user opens Fillet on its rectangular solid")]
#[given("I open Fillet on its rectangular solid")]
#[given("the user opens Fillet with a 2 mm radius")]
#[when("I select the edge")]
#[then("the panel shows one edge and a 2 mm radius preview")]
#[then("Fillet1 appears in the model browser")]
#[given("the user opens Fillet and selects an edge of its rectangular solid")]
#[when("I expand Advanced Properties")]
#[then("Roll Along Sharp Edges is unchecked")]
#[then("Rolling Ball Where Possible and Preserve All Features are checked")]
#[then("Automatic Edge Chain is disabled")]
#[when("I edit Fillet1 and change the radius to 1 mm")]
#[when("I accept and reopen the feature")]
#[then("the radius field shows 1 mm")]
#[given("Fillet1 is open for editing")]
#[when("I choose the variable-radius palette icon")]
#[then("a Variable Radius Fillets edge selection row appears")]
#[then("Smooth Radius Transition is checked")]
#[given("Smooth Radius Transition is checked")]
#[when("I choose the corner setback palette icon")]
#[then("the panel displays Corner Setbacks")]
#[then("the status bar reports no vertex available")]
#[given("I open Fillet, choose Variable Radius Fillets and select a circular end edge")]
#[given("I open Fillet, choose variable-radius mode and select a circular end edge")]
#[given("the initial position 0.0 has a radius of 2 mm")]
#[when("I add a position and set the 0.5 radius to 1 mm")]
#[given("I set radius 2 mm at position 0.0 and radius 1 mm at position 0.5")]
#[then("the edge summary shows a range from 1 to 2 mm")]
fn features_f_l_step_5(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:5");
}

#[when("I accept and reopen the fillet")]
#[given("I accept the fillet and reopen it for editing")]
#[then("the position rows show 0.0 with 2 mm and 0.5 with 1 mm")]
#[when("I clear Smooth Radius Transition and accept the edit")]
#[when("I reopen the fillet")]
#[when("I reopen Fillet1")]
#[then("Smooth Radius Transition is unchecked")]
#[then("the two radius positions remain present")]
#[when("I open the edge continuity menu")]
#[then("Tangent and Smooth G2 are offered")]
#[when("I select Smooth G2, accept, and reopen the feature")]
#[then("Smooth G2 is highlighted in the continuity menu")]
#[when("I enter zero as the radius")]
#[then("error indicators appear and OK is disabled")]
#[when("I cancel and reopen the feature")]
#[then("the previously accepted radius is restored")]
#[given("Finish is open without included geometry")]
#[then("the displayed area is zero and OK is disabled.")]
#[when("the user selects the 40 by 25 mm top planar face")]
#[then("Include shows 1 Entity, the area is 1000 mm^2, and OK is enabled.")]
#[given("the user opens Finish, selects the top planar face and activates the second type")]
#[when("the user chooses Zn12/Cn/T2 from Process")]
#[then("Appearance shows Turquoise and Thickness shows 12 micron.")]
#[then("the face preview updates.")]
#[given("the user opens Finish and selects the top planar face")]
#[when("the user chooses the third type")]
#[then("the properties include Hardness and Depth.")]
#[when("the user chooses the fifth type")]
#[then("the defaults show Prime/Paint RAL 3018, Red, and 50 micron.")]
#[given("the fifth type is selected and Export all Finish Parameters is enabled")]
#[then("the properties close and the face appears red.")]
#[then("expanding Finishes in the browser shows Finish1.")]
#[given(
    "the user creates Finish1 on an exposed cylindrical-body face using Prime/Paint RAL 3018, Red, 50 micron, with Export all Finish Parameters enabled"
)]
#[given("the user suppresses the cylindrical body's extrusion while leaving the block visible")]
#[given("Finish1 has a warning because its original included geometry is unavailable")]
#[when("I open Finish1 for editing")]
#[then(
    "the panel shows Prime/Paint RAL 3018, Red, 50 micron, and Export all Finish Parameters checked"
)]
#[then("Include is empty and OK is disabled in this later model state")]
#[when("I select a visible entity")]
#[then("Include shows 1 Entity, an area is displayed, and OK is enabled")]
fn features_f_l_step_6(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:6");
}

#[when("I activate Exclude and click the visible face")]
#[then("Exclude remains at Select Faces")]
#[given(
    "the user sets Brush Size to 25, Tolerance to 0.048400 mm and selects the sphere-shaped face type"
)]
#[when("I cancel and reopen Fit Mesh Face in the same session")]
#[then("the dialog displays 25, 0.048400 mm and the sphere-shaped face type.")]
#[given("OK and Apply are enabled")]
#[when("I replace Brush Size with 0")]
#[then("0 is displayed in red and OK and Apply are disabled")]
#[then("the existing preview remains visible.")]
#[when("I replace Tolerance with 0")]
#[then("OK and Apply are disabled and the planar preview remains visible.")]
#[given("the user enters zero Tolerance and confirmation is disabled")]
#[when("I replace it with 0.01 mm")]
#[then("the dialog closes and Surface1 appears in the model browser.")]
#[given(
    "the user opens Fit Mesh Face, selects a triangular facet, chooses the planar type and accepts it with tolerance 0.01 mm"
)]
#[when("I right-click Surface1 and choose Repeat Fit Mesh Face")]
#[then(
    "the Fit Mesh Face dialog opens with no facet selected and the retained tolerance of 0.01 mm."
)]
#[given("the user selects a visible triangular facet and its preview is shown")]
#[when("I choose the rightmost Face Type icon and click Apply")]
#[then("the preview becomes a visible surface, the selection clears, and the dialog stays open")]
#[given(
    "the user creates a planar fit at tolerance 0.048400 mm, accepts it and reopens Fit Mesh Face"
)]
#[given("0.048400 mm appears in the tolerance menu")]
#[when("I choose that value")]
#[then("the Tolerance field displays 0.048400 mm.")]
#[given("the user focuses the Tolerance field without selecting a triangular facet")]
#[when("I activate Mesh Facets and click the triangle")]
#[then("the triangle is highlighted.")]
#[given("the user selects a triangular facet using the ring-shaped icon")]
#[when("I choose the planar icon")]
#[then("the selection remains and a rectangular preview appears")]
#[then("the dialog closes without applying the preview.")]
#[when("I choose Redefine from Surface1 context menu")]
#[then("a Properties panel presents a Bodies selector and checked Delete Original")]
#[then("OK is disabled before a body is selected")]
#[then("the panel closes.")]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/blank-metric-part.opd\" is open and has no mesh bodies"
)]
#[when("the lower Surface panel command is clicked")]
#[then("the tip closes.")]
#[when("I open Fit Mesh Face and click a visible mesh facet")]
#[then("the MCAD Software highlights the facet, displays a fit preview, and enables OK and Apply.")]
fn features_f_l_step_7(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:7");
}

#[given("Fit Mesh Face is open")]
#[given("the user selects a triangular mesh facet")]
#[when("I choose the planar face type and click Apply")]
#[then("a surface body is added, the selection clears, and the dialog remains open.")]
#[given("the user selects a triangular mesh facet and chooses the planar face type")]
#[given("the user applies the planar fit and selects another mesh facet")]
#[then("the dialog closes and the applied surface remains in the part.")]
#[then("the dialog closes and the applied surface remains visible.")]
#[given(
    "`fixtures/cad/import/stage-tetrahedron-native.py` stages a disposable native part and its mesh source in a new directory"
)]
#[given("the staged copy of `fixtures/cad/import/tetrahedron-import-mm-candidate.opd` is open")]
#[given("the user sets Brush Size to 6 and Tolerance to 0.0010 mm")]
#[when("I click approximately 65 percent along the Brush Size slider track from its left end")]
#[when("I click approximately 62 percent along the Tolerance slider track from its left end")]
#[then(
    "their displayed values increase from 6 to 25 and from 0.0010 mm to 0.048400 mm respectively."
)]
#[given("Brush Size is set to 25, Tolerance to 0.048400 mm and the planar face type is selected")]
#[when("I click the visible triangular facet twice")]
#[then("the facet is highlighted, a rectangular preview appears, and OK and Apply are enabled.")]
#[when("the user reopens Hole1 and expands Input Geometry")]
#[when("the user reopens it and expands Input Geometry")]
#[then("the Positions selector shows one position")]
#[then("the menu shows sort-order and new-hole-default choices")]
#[when("the user dismisses the menu and cancels the edit")]
#[when("the user dismisses the menu and cancels Hole creation")]
#[then("the existing solid remains visible")]
#[given(
    "a disposable copy of `fixtures/cad/body-properties-start.opd` is open in an isolated application profile"
)]
#[given("the user opens Hole creation and Preset Settings")]
#[when("the user opens Hole creation and Preset Settings again")]
#[when("the user selects No Preset under New Hole Default and reopens Preset Settings")]
#[then("No Preset is checked")]
#[when("the user selects Last Used under New Hole Default and reopens Preset Settings")]
#[then("Last Used is checked")]
#[then("Last Used remains checked")]
#[then("Last Used is checked as the new-hole default")]
#[given(
    "a writable copy of `fixtures/cad/hole/hole1-through-unique-candidate.opd` is open in a disposable application profile"
)]
#[given("Hole1 has one position")]
#[given("the user reopens Hole1, chooses Last Used in Preset Settings, and cancels the edit")]
#[then("no named preset is selected")]
#[then("Sort Order offers Recently Used, Date Created, Alphanumeric and Last Modified")]
#[then("New Hole Default offers Last Used, Use Current Preset and No Preset")]
#[then("Use Current Preset is disabled")]
fn features_f_l_step_8(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:8");
}
