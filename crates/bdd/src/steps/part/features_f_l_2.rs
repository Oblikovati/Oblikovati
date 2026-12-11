// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_f_l_2`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the top-face circular sketch is visible")]
#[given("the user opens Hole with center-point creation enabled")]
#[when("the user clicks near the upper circular sketch")]
#[then("Positions shows one position and OK is enabled")]
#[when("the user chooses the other Direction icon")]
#[then("the red preview changes sides")]
#[when("the user restores the first direction and clear Extend Start")]
#[then("the red preview is reduced on one side of the sketch plane")]
#[when("the user checks Extend Start again")]
#[then("the larger preview returns")]
#[when("the user cancels the command")]
#[then("the Hole property window closes")]
#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a planar circular end face visible"
)]
#[when("the user starts Hole and select the first Hole type")]
#[when("the user clicks a point on the end face")]
#[then("a hole preview appears and OK is enabled")]
#[then("the face has a visible opening and Hole1 appears in the browser")]
#[given("Hole1 is a simple 3 mm through hole at the center of the planar circular end face")]
#[given("Hole1 is a simple 4 mm through hole at the center of the planar circular end face")]
#[when("the user edits Hole1 and change its diameter from 3 mm to 4 mm")]
#[when("the user presses Enter and reopen the feature")]
#[then("the diameter is 4 mm")]
#[when("the user chooses To Surface and select the XY origin plane")]
#[then("the selector shows one surface and OK is enabled")]
#[when("the user accepts and reopen the feature")]
#[when("the user accepts and reopen Hole1")]
#[then("To Surface and the selected surface remain shown")]
#[given("the user reopens Hole1, sets its diameter to 4 mm, accepts it and reopens it for editing")]
#[when("the user selects the stepped seat with both diameters set to 4 mm")]
#[then("validation indicators appear and OK is disabled")]
#[when("the user changes the seat diameter to 6 mm")]
#[then("a stepped preview appears and OK is enabled")]
#[when("the user accepts the edit")]
#[then("the opening shows a recessed seat")]
#[given("the user edits Hole1 to a 4 mm diameter with a 6 mm stepped seat and accepts the edit")]
#[when("the user edits it and select the fourth Seat icon")]
#[then("the diagram shows a 6 mm seat with a 90-degree angle")]
#[then("the opening shows a conical seat")]
#[given("the user reopens Hole1 for editing")]
#[when("the user selects the second Hole type and choose Loose fit and size #4")]
fn features_f_l_step_9(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:9");
}

#[then("the displayed hole and seat dimensions change")]
#[then("size #4 and Loose fit remain selected")]
#[when("the user selects the third Hole type and ISO Metric profile")]
#[when("the user enables Full Depth and select the left direction icon")]
#[then("the ISO profile, Full Depth and left direction remain selected")]
#[given("the user edits Hole1 to use an ISO Metric thread and a 6 mm, 90-degree conical seat")]
#[given("the user accepts and reopens Hole1 for editing")]
#[when("the user selects the fourth Hole type")]
#[when("the user selects no seat")]
#[then("the 1/16â27 NPT designation remains displayed")]
#[given(
    "the user reopens Hole1, sets an 8 mm distance termination, accepts it and reopens it for editing"
)]
#[when("the user selects the third Seat icon and enable Extend Start")]
#[then("the third Seat icon remains selected")]
#[then("Extend Start remains checked")]
#[given(
    "the user reopens Hole1, sets an 8 mm distance termination and selects an angled drill point"
)]
#[when("the user selects the flat Drill Point icon")]
#[then("the diagram shows a flat end without a point angle")]
#[given("a Part document with a visible solid is open")]
#[given("no saved floating dialog position overrides the default placement")]
#[when("the user starts Hole")]
#[then(
    "the Hole Properties panel opens at 280px width anchored upper-left at 14px viewport inset clear of the ViewCube, Navigation Bar, and XYZ Triad"
)]
#[then(
    "face/position selection renders as a Teal selection pill alongside 1px-bordered 40/60 numeric inputs with consistent unit precision"
)]
#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+)"
)]
#[given("the Boss_round catalog item is available in command search")]
#[when("it is selected")]
#[then("Insert iFeature opens and prompts for a planar face")]
#[when("the 40 by 30 mm planar end face is selected")]
#[then("Sketch Plane receives a green indicator and a preview appears.")]
#[given(
    "the user opens Boss_round and selects the 40 by 30 mm planar end face as its sketch plane"
)]
#[given("Boss_round is positioned on the 40 by 30 mm planar end face of that part")]
#[then("Size displays Height, Diameter, Draft, Top_radius and Bottom_radius")]
#[when("Next is clicked again")]
#[then("Precise Pos. offers whether to activate sketch edit after placement.")]
#[given(
    "Height is 0.500 in, Diameter is 1.000 in, Draft is 5 degrees, Top_radius is 0.063 in and Bottom_radius is 0.125 in"
)]
#[given(
    "Boss_round is positioned on the 40 by 30 mm planar end face of that part and Size is open"
)]
#[when(
    "Height is entered as 2 mm, Diameter as 5 mm, Top_radius as 0.3 mm and Bottom_radius as 0.5 mm"
)]
#[when("Refresh is clicked")]
#[then(
    "the MCAD Software reports âThe Boss_round feature file encountered errors during updateâ"
)]
#[when("OK is clicked and the wizard is canceled")]
#[then("the wizard closes.")]
fn features_f_l_step_10(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:10");
}

#[given("Create iMate is displayed")]
#[when("the visible side face is selected")]
#[then("OK and Apply become available")]
#[then("an iMates folder containing iMate:1 appears in the model browser.")]
#[given("the user creates iMate:1 by selecting a planar side face in Create iMate and accepting")]
#[when("its edit dialog is opened and its offset is changed to 2 mm and accepted")]
#[then("reopening the edit dialog displays 2 mm.")]
#[given("Create iMate is open with a planar side face selected")]
#[when("the dialog is expanded")]
#[then("Name, Limits and Matching List controls are displayed")]
#[then("selecting Matching List displays an empty list with add and ordering controls.")]
#[given("Edit iMate is open")]
#[when("Motion is selected")]
#[then("the dialog displays motion type icons, a Ratio field and Solution icons.")]
#[given("the user edits iMate:1 to offset 2 mm, accepts and reopens it")]
#[when("Maximum and Minimum are checked")]
#[then("their fields become enabled and each displays 2.000 mm.")]
#[given("the user opens Edit iMate and its empty Matching List")]
#[when("the add button is clicked and CaptureMate is typed and committed")]
#[then("CaptureMate appears in the list.")]
#[given("Edit iMate is open on Assembly")]
#[when("the second type is selected")]
#[then("an Angle field appears")]
#[when("the third or fourth type is selected")]
#[then("the Solution icons change and the dialog requests a selection.")]
#[given("iMate:1 is open for editing")]
#[when("CaptureMate is added to Matching List and Suppress is checked and accepted")]
#[then("iMate:1 is grayed in the browser")]
#[then("reopening shows Suppress checked and CaptureMate in the list")]
#[when("Suppress is cleared and accepted")]
#[then("the browser entry returns to its normal appearance.")]
#[given(
    "the user opens Edit iMate, enables limits, adds CaptureMate to Matching List and selects an alternate type"
)]
#[when("Cancel is clicked and the iMate is reopened")]
#[then("the original type is selected, the limits are unchecked and the matching list is empty.")]
#[then("the MCAD Software opens an Import file picker with a file type filter.")]
#[when("the user clicks Open")]
#[then(
    "its geometry appears in the part and a named entry appears under 3rd Party in the browser."
)]
#[when("the user clicks Options")]
#[then(
    "STL Import Options displays the import units, template units, bounding box, translation report and color controls."
)]
#[given("the user opens STL Import Options and enables Color")]
fn features_f_l_step_11(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:11");
}

#[when("the user clears Color")]
#[then("the RGB selector is disabled.")]
#[given("the user reopens Import, selects that STL and opens its options")]
#[when("the user cancels the options and cancels the picker")]
#[then("the MCAD Software returns to the part containing the earlier import.")]
#[given("STL Import Options is open")]
#[when("the user opens Import Units")]
#[then("the list offers Template Units, inch, foot, centimeter, millimeter, meter and micron.")]
#[when("the user clicks Open and chooses Convert Model")]
#[then("the import panel exposes object filters and Part Options with a Surfaces choice.")]
#[given("the user opens the file and selects Convert Model")]
#[given("the destination part initially has one solid body")]
#[when("the user opens Select and clicks Load Model")]
#[then("the tree shows Solid1 and the viewport shows a preview")]
#[then("Solid1:1 appears in the browser and the part shows two solid bodies.")]
#[given("the destination part has two solid bodies")]
#[when("the user clicks Open and chooses Reference Model")]
#[then(
    "the part browser shows a named reference entry and the solid body count increases from two to three."
)]
#[given("the imported reference entry is present in the browser")]
#[given("the imported reference remains linked")]
#[when("the user right-clicks the entry")]
#[when("the user reopens the reference entry context menu")]
#[then("its context menu offers Edit Import, Suppress Link and Break Link.")]
#[when("the user chooses Edit Import from its context menu")]
#[then("the Import panel reopens for that file and displays its reference options")]
#[then("the panel closes and the reference entry remains in the browser.")]
#[when("the user chooses Suppress Link from its browser context menu")]
#[then("a crossed-link indicator appears and the geometry remains visible")]
#[then("it offers Unsuppress Link and disables Edit Import")]
#[when("the user chooses Unsuppress Link")]
#[then("the crossed-link indicator disappears.")]
#[given("a native reusable-feature file named Pocket_rectangular_2_fillets is available")]
#[when("Insert iFeature is selected from the 3D Model search result")]
#[then("an Open dialog filters for reusable-feature files")]
#[when("Pocket_rectangular_2_fillets is selected")]
#[then("its filename and preview are displayed.")]
#[given("the user opens Insert iFeature and selects that file")]
#[when("a planar face is selected at Position")]
#[then("the Sketch Plane indicator turns green and a preview appears")]
#[when("Next is clicked")]
fn features_f_l_step_12(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:12");
}

#[then("the file's size parameters are displayed.")]
#[given(
    "the user opens Insert iFeature, selects that file and its placement face, and advances to the Size page"
)]
#[then("Precise Pos. offers immediate sketch edit or no sketch edit after placement.")]
#[given("Pocket_rectangular_2_fillets is positioned on its planar face")]
#[given(
    "Length is 1.500 in, Width is 0.750 in, Depth is 0.500 in, Radius_corner is 0.250 in, Draft is 5 degrees and Radius_pocket is 0.063 in"
)]
#[given("Do not Activate Sketch Edit is selected")]
#[when("Finish is clicked")]
#[then("the MCAD Software reports âFailed to place iFeatureâ")]
#[then("the error closes.")]
#[given("the two circular sections and straight sketch between their centers are visible")]
#[given("two circular sections on parallel planes and a straight sketch between their centers")]
#[when("both circular profiles are selected in Loft and Center Line mode is chosen")]
#[then("the dialog requests a center-line sketch and OK is disabled")]
#[when("the Center Line selector is activated and Sketch3 is shown as the selected center line")]
#[then("a solid preview appears and OK is enabled")]
#[then("Loft1 and Solid Bodies(1) appear in the browser")]
#[given("a surface Loft made from two circular sections")]
#[when("LoftSrf1 is opened for editing and the alternate first-section condition is selected")]
#[then("its weight changes from zero to one")]
#[when("the first-section weight is replaced with 2 and OK is clicked")]
#[when("LoftSrf1 is reopened on the Conditions tab")]
#[when("the feature is reopened on Conditions")]
#[then("the alternate condition and weight 2.000 ul are shown for Sketch1")]
#[given(
    "the user edits LoftSrf1, selects the alternate first-section condition, sets its weight to 2 and accepts"
)]
#[given("LoftSrf1 has the alternate first-section condition and weight 2")]
#[when("its first-section angle is changed from 90 to 45 degrees and OK is clicked")]
#[then("the resulting surface is visibly reshaped")]
#[then("Sketch1 shows 45.00 degrees and weight 2.000 ul")]
#[given("the user creates a solid Loft1 by selecting both circular sketches as sections")]
#[given("a solid Loft1 made from Sketch1 and Sketch2")]
#[when("Loft1 is double-clicked in the browser")]
#[when("Loft1 is reopened")]
#[then("its Loft dialog displays both sections and a preview")]
#[when("Closed Loop and Merge Tangent Faces are checked and Cancel is clicked")]
#[then("Loft1 remains visible")]
#[then("both options are unchecked")]
#[given("Loft1 is open for editing in its default Rails mode")]
#[when("the second path mode is selected")]
#[then("the dialog requests a Center Line sketch and OK is disabled")]
#[when("the third path mode is selected")]
fn features_f_l_step_13(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:13");
}

#[then("the dialog requests a Center Line and offers Placed Sections")]
#[when("the first mode is selected again")]
#[then("the Rails list and solid preview return")]
#[given("a new empty Standard (mm) part")]
#[given("two visible circular sketches on separate parallel planes")]
#[given("two circular sketches on separate parallel planes in a new part")]
#[given("an editable loft has two circular sections and a selected center line")]
#[given("an existing loft has a placed intermediate section")]
#[given("the existing two-circle loft has a straight center line and a placed section")]
#[given("the user creates Loft1 from the two circular profiles and the 20 mm center line")]
#[given("Loft1 is reopened for editing with its two sections and center line selected")]
#[when("the user selects placed-sections mode and clicks the center line near its midpoint")]
#[then("a Point1 entry and the Section Dimensions dialog appear")]
#[then("the preview shows an intermediate section with position and area annotations")]
#[when("the user accepts the section dimensions and the Loft dialog")]
#[then("Loft1 remains in the browser and a solid is visible")]
#[given(
    "the user edits Loft1, selects placed-sections mode, adds an intermediate section near the center-line midpoint and accepts it with alternate section size 1"
)]
#[when("the user edits Loft1 and double-clicks the intermediate point in the preview")]
#[then("Section Dimensions opens with the saved section settings")]
#[when("the user changes the alternate section size from 1 to 2 and accepts it")]
#[then("the displayed section area doubles and the loft preview bulges")]
#[when("the user accepts and reopens the loft and section dimensions")]
#[then("the section size remains 2")]
#[when("the user sets the section position distance to 5 mm on the 20 mm center line")]
#[then("the section moves and its position annotation reads 0.250000")]
#[given("Loft1 is reopened for editing")]
#[when("the user enables Closed Loop and accepts the edit")]
#[then("the MCAD Software reports that the loft feature edit failed")]
#[when("the user cancels the failure dialog")]
#[then("the previously accepted solid is visible again")]
#[given("the part contains no visible sketches or solid bodies")]
#[when("Loft is clicked")]
#[then("a tip says Loft requires a body or at least two visible sketches")]
#[then("the tip closes")]
#[given("Loft is open and Sketch1 contains a visible circle and center point")]
#[when("the center point and then the circle edge are clicked")]
#[then("the Sections list contains Point Sketch1 and Sketch1 as separate entries")]
#[given("both circular sketches on separate parallel planes are visible")]
#[given("the two circular sketches on separate parallel planes are visible")]
#[when("their circular edges are selected in a fresh Loft dialog")]
fn features_f_l_step_14(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:14");
}

#[then("the Sections list contains both sketches and a tapered solid preview appears")]
#[when("OK is clicked with the default settings")]
#[then("Loft1 appears in the browser and the part contains one solid body")]
#[given(
    "Loft is open with the two circular sections selected and the Transition tab has Automatic Mapping selected"
)]
#[given("the Loft Transition tab has Automatic Mapping selected")]
#[when("Automatic Mapping is cleared")]
#[when("Automatic Mapping is selected again")]
#[then("the Point Set list offers Click to add")]
#[then("that entry is no longer shown")]
#[when("Loft is opened and surface output is selected")]
#[when("both circular edges are selected as sections")]
#[then("a tapered surface preview appears and OK is enabled")]
#[then("LoftSrf1 and Surface Bodies(1) appear in the browser")]
#[given(
    "the user creates LoftSrf1 with surface output by selecting both circular sketches as sections"
)]
#[given("LoftSrf1 is open on Transition with Automatic Mapping enabled")]
#[then("sets 1 and map-point rows for Sketch1 and Sketch2 are displayed")]
#[when("Click to add is selected")]
#[then("sets 2 appears with starred map-point rows and OK is disabled")]
#[when("the incomplete edit is cancelled")]
#[then("the existing surface Loft remains visible")]
fn features_f_l_step_15(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_f_l:15");
}

#[given(
    regex = r#"^(the user leaves Sketch1 visible|the user makes the profile and path sketches visible|the user creates a 2\.5 mm radius circle on the base face centered at \(-20, -12\.5\) mm and makes the origin Y axis selectable|the user leaves the cylindrical solid visible|the user leaves the block visible|the user leaves both bodies visible|the user makes the open-line sketch visible|the user makes Chamfer1 and an origin axis selectable|the user makes Chamfer1 and an origin axis selectable as a direction|the user extrudes the profile 20 mm and inserts `fixtures/cad/decal/decal-pattern\.png` in the second sketch|the user creates and accepts Shell1 with 2 mm thickness and its top face removed|the user creates and accepts a one-face Split1 using the crossing line|the user makes Chamfer1 and the two-point sketch visible)$"#
)]
#[given(
    regex = r#"^the part contains (a finished closed rectangular sketch|a visible profile sketch and a visible path sketch|a finished profile sketch with a selectable axis|a solid with an eligible face|a solid with a planar placement face|a solid with eligible edges|a solid with a cylindrical face|two intersecting solid bodies|a solid with a selectable face|one solid body and visible mark geometry|a patterned feature candidate and a selectable axis|a patterned feature candidate and a selectable direction|a solid and a visible image sketch|an accepted shell feature|an accepted face split|a patterned feature candidate and a sketch containing points)$"#
)]
#[when(
    regex = r#"^the user (starts (?:Extrude|Revolve|Sweep|Coil|Unwrap|Slot|Fillet|Chamfer|Thread|Combine|Thicken/Offset|Delete Face|Mark|Finish|Circular Pattern|Rectangular Pattern|Decal|Sketch Driven Pattern)|edits the Shell feature from the model browser|edits the Split feature from the model browser)$"#
)]
#[then(regex = r#"^the first group is (Input Geometry|Selection Sets|Behavior)$"#)]
#[then(
    regex = r#"^the (Properties panel|task dialog) opens anchored near the upper-left corner of the active viewport$"#
)]
#[when(
    regex = r#"^the user dismisses the pending change using (Cancel|the toolbar's dismissal control|Escape)$"#
)]
#[given(expr = "the user imports `{word}` into the part")]
#[when(
    regex = r#"^the user chooses Edit Feature on (Extrusion1|Revolution1) in the model browser$"#
)]
#[then(
    regex = r#"^the Properties panel identifies (Extrusion1|Revolution1) followed by Sketch1 in its breadcrumb$"#
)]
#[then(
    regex = r#"^the stored input selections and (distance and taper|angle and direction) are shown$"#
)]
#[given(
    regex = r#"^(Extrude|Revolve) Properties is open with a valid preview and Advanced Properties expanded$"#
)]
#[when(regex = r#"^the user replaces (Distance A|Angle A) with 0$"#)]
#[given(
    regex = r#"^a fresh copy of `fixtures/cad/revolve/revolve-profile\.opd` is open and (Extrude|Revolve) Properties is active$"#
)]
#[given(
    regex = r#"^a fresh copy of `fixtures/cad/(revolve/revolve-profile|docking-visible-solid-current|sweep/circle-straight-path|body-properties-start|fillet-circular-edge-candidate|combine/two-bodies|emboss/open-profile|chamfer-first-candidate|decal/sloped-profile-candidate|bend-part/block-crossing-line|sketch-driven-pattern/chamfer-two-points-unique-candidate|blank-metric-part)\.opd` is open$"#
)]
#[given(
    expr = "a disposable copy of the native fixture {string} is open in the 3D Model environment"
)]
#[given(expr = "the user opens Import and selects {string} in the picker")]
#[given(expr = "the user imports {string} into the part")]
#[given(expr = "the user imports {string} using Reference Model")]
fn features_f_l_step_16(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_f_l:16");
}

#[given(
    regex = r#"^a (Properties panel|task dialog|in-canvas toolbar|work geometry input|Freeform task dialog) is open for (creating a new feature|editing a feature|editing a selection|choosing a reference|creating a new form) with a pending change$"#
)]
#[given(regex = r#"^the user creates and accepts (Extrusion1|Revolution1) from Sketch1 (.+)$"#)]
#[given(
    regex = r#"^(Extrude|Revolve) Properties has a valid editable (Distance A|Angle A) and its required geometry$"#
)]
fn features_f_l_step_17(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_part_live(world, "features_f_l:17");
}
