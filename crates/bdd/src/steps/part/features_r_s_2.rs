// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_r_s_2`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user double-clicks Ruled Surface1 in the model browser")]
#[when("the user reopens Ruled Surface1")]
#[then("the edit dialog shows the third mode, Edge1, a 20 mm distance, and a 0 degree angle.")]
#[given("Ruled Surface1 is open for editing")]
#[given("Ruled Surface1 is open for editing with its existing edge and vector")]
#[given("Ruled Surface1 is open for editing with its existing edge, vector and 20 mm distance")]
#[when("the user changes Angle to 15 degrees and clicks OK")]
#[then("the dialog shows Angle 15 degrees and Distance 20 mm.")]
#[when("the user enters 0 or -1 as Distance")]
#[then("the value is red and OK is disabled")]
#[when("the user replaces it with 1")]
#[then("OK is enabled.")]
#[when("the user enters 180 in Angle and leave the field")]
#[then("Angle displays 180 and OK remains enabled.")]
#[given("the user creates and finishes a default freeform Box as Form1")]
#[given(
    "the user creates and finishes a separate freeform Sphere of radius 60 mm centered at the origin"
)]
#[given(
    "the user creates and finishes a separate uncapped freeform Cylinder of radius 50 mm and height 50 mm on XY Plane centered at the origin"
)]
#[given("the open cylindrical Form3 surface and the spherical solid are selectable")]
#[given("Sculpt is open with no selections")]
#[when("the user selects the Form3 surface and an existing solid")]
#[then("Form3 appears in Side Selection and OK becomes available")]
#[given("the user opens Sculpt, selects Form3 and expands the dialog")]
#[when("the user opens its side selector")]
#[then("three icon choices are displayed")]
#[given("the user opens Sculpt and selects Form3 and the spherical solid")]
#[when(
    "the user selects the second operation icon and chooses the first surface-side option for Form3"
)]
#[then("Sculpt1 appears in the browser and Form3 is greyed")]
#[then("the selected sphere and surface are no longer visible in the canvas")]
#[given(
    "the user creates Sculpt1 from Form3 and the spherical solid using the second operation and first surface-side option"
)]
#[when("the user double-clicks Sculpt1 and expands Side Selection")]
#[then("Form3 is listed.")]
#[when("the user clears and reselects the preview checkbox")]
#[then("the red preview curves disappear and reappear.")]
#[when("the user selects the third operation icon")]
#[then("the Solid selector is disabled in the configuration.")]
#[when("the user edits it, selects the third operation, and cancels")]
#[then("reopening shows the second operation and Form3 again.")]
#[given("the user accepts a fixed constraint and a 100 N force on the top planar face")]
#[given("the user accepts a 1 N force on the opposite bottom planar face")]
#[when("the user starts Generate Shape and the updated run finishes")]
fn features_r_s_step_9(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:9");
}

#[then("a Shape Generator result appears in the browser and on the model")]
#[then("the viewport reports the original mass, new mass and mass reduction.")]
#[given("the user runs Generate Shape and a result is displayed")]
#[when("the user opens Promote Shape and accepts Current Part File")]
#[then(
    "the MCAD Software returns to the model and reports that the shape was added to the part browser."
)]
#[when("the user opens Report and selects Custom")]
#[then("Properties and Studies tabs show selectable report content")]
#[then("the Format list offers HTML, RTF, PDF and Word Document.")]
#[given(
    "the user opens Report to its Format tab and selects Web Page single file with dynamic content enabled"
)]
#[when("the user selects PDF")]
#[then("the dynamic content option is disabled.")]
#[when("the user opens Promote Shape and selects STL File")]
#[then("a filename field and browse button appear")]
#[then("it closes without exporting.")]
#[given("a clean disposable output directory is available")]
#[when("the user opens Report, selects that directory and accepts the Complete report")]
#[then("the MCAD Software closes the dialog and creates an HTML report in that directory.")]
#[when("the user selects STL File in Promote Shape, supplies a path in that directory and accepts")]
#[then("the MCAD Software reports successful promotion and creates an STL file at that path.")]
#[when("the user opens Pressure, selects the top face and enters 1 MPa")]
#[then("pressure arrows are displayed and OK is enabled")]
#[when("the user expands the dialog and clicks OK")]
#[then("Pressure:1 appears under Loads")]
#[when("the user reopens Pressure:1")]
#[then("edits Pressure shows the selected face and 1.000 MPa.")]
#[when("the user opens Frictionless Constraint and selects the side face")]
#[then("the face is highlighted and OK is enabled")]
#[then("Frictionless Constraint:1 appears under Constraints.")]
#[when(
    "the user opens Pin Constraint, selects the visible cylindrical hole face and expands the dialog"
)]
#[then("radial and axial direction are checked and tangential direction is unchecked")]
#[when("the user checks tangential direction and clicks OK")]
#[then("Pin Constraint:1 appears under Constraints.")]
#[when("the user opens Gravity and selects the straight edge")]
#[then("a direction arrow appears and OK is enabled")]
#[when("the user reverses the direction and enables Use Vector Components")]
#[then("the arrow reverses and the component fields become available")]
#[then("Gravity appears under Loads.")]
#[when("the user opens Moment, selects the side face and selects the straight edge for direction")]
#[when("the user enters 10 N mm")]
#[then("a circular arrow is visible and OK is enabled")]
fn features_r_s_step_10(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:10");
}

#[then("Moment:1 appears under Loads.")]
#[when("the user opens Bearing Load, selects the visible cylindrical hole face and enters 10 N")]
#[then("an arrow appears and OK is enabled")]
#[then("Bearing Load:1 appears under Loads.")]
#[when("the user collapses and re-expand the details")]
#[then("the warning is hidden and shown again.")]
#[when("the user clicks Shape Generator and acknowledge the introductory dialog")]
#[then("the Analysis ribbon and Shape Generator study browser appear.")]
#[given("Shape Generator Settings is open")]
#[when("the user selects Target Mass")]
#[then("its mass field is enabled and the percentage reduction field is inactive.")]
#[given("Shape Generator Settings shows Minimum Member Size unchecked and 0 mm")]
#[when("the user enables Minimum Member Size")]
#[then("0 mm is shown in red and OK is disabled.")]
#[given("the part contains two solid bodies")]
#[given("the study is open and reports two solid bodies")]
#[when("the user selects Generate Shape")]
#[when("the user clicks Generate Shape")]
#[when("the user opens Generate Shape")]
#[then(
    "runs is disabled and a warning says a part with a single body is required for this analysis type."
)]
#[then("runs is disabled and the warning says a single-body part is required")]
#[given("the study is open and Preserve Region is open")]
#[when("the user selects a solid face and chooses Cylinder instead of Box")]
#[then(
    "a cylindrical region preview appears and the expanded options show radius, length, center point, glyph and name."
)]
#[given("the study is open and a preserved region preview for a solid face is displayed")]
#[when("the user cancels it and clicks Finish Analysis")]
#[then("the preview disappears and the MCAD Software returns to the 3D Model environment.")]
#[given("the study has one solid body and no loads or constraints")]
#[given("the single-body study is open without loads or constraints")]
#[then("runs is disabled and the dialog reports that no load and no constraint are defined.")]
#[when("the user selects a face for a fixed constraint and accepts it")]
#[when("the user selects a face for a force, enters 100 N and accepts it")]
#[then("the study browser shows Constraints and Loads and the force arrow is displayed.")]
#[given("the user accepts a fixed constraint on the top planar face")]
#[given("the user accepts a 100 N force on that same face")]
#[then("the dialog says the study is ready and enables Run")]
#[then(
    "it warns that loads are applied to geometrical entities with fixed constraints and suggests a different constraint type."
)]
#[given("the single-body Shape Generator study is open")]
#[given("the single-body study is open")]
#[when(
    "the user opens Symmetry Plane, clicks Center of bounding box and enables the second Active Planes button"
)]
fn features_r_s_step_11(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:11");
}

#[then("two shaded plane glyphs are visible in the preview")]
#[then("the expanded dialog shows Display Glyph checked and the name Symmetry Plane:1.")]
#[given("the study is open and the symmetry plane preview is displayed")]
#[when("the user clicks OK and expands Symmetry Planes in the study browser")]
#[then("Symmetry Plane:1 appears in the browser and the plane glyphs remain visible.")]
#[when("the user clicks Mesh View and mesh computation completes")]
#[then("the model displays a triangular mesh")]
#[when("the user clicks Mesh View again")]
#[then("the mesh display is hidden.")]
#[when("the user opens Mesh Settings")]
#[then(
    "it displays average and minimum element size, grading factor and maximum turn angle fields"
)]
#[then("cancels closes the dialog without applying an edit.")]
#[given("Generate Shape reports readiness with a warning")]
#[when("the user clicks Run and processing finishes")]
#[then("the dialog reports that results were not obtained")]
#[then("a warning states that non-zero strain energy is required for design optimization.")]
#[given("Force:1 appears under Loads")]
#[when("the user double-clicks it, expands Edit Force and enables Use Vector Components")]
#[then("the component fields become available alongside glyph, scale and name controls")]
#[then("cancels closes the edit dialog.")]
#[when("the user selects a different planar face for a new force, enters 1 N and accepts it")]
#[then("Force:2 appears alongside Force:1 under Loads.")]
#[given("the solid block has a top face")]
#[when("the user opens Shell, selects the top face to remove, and accepts the 1 mm preview")]
#[then("the MCAD Software creates Shell1 and shows an open cavity")]
#[when("the user reopens Shell1 and changes Thickness to 2 mm")]
#[then("the preview shows thicker walls and a smaller opening")]
#[then("accepting the edit updates the shell")]
#[given("the user creates Shell1 by removing the top face with 2 mm thickness")]
#[given("Shell1 is open for editing")]
#[when(
    "the user selects the third direction, adds an override set, selects a side face, and enters 1 mm"
)]
#[when("the user accepts and reopens the feature")]
#[then("the third direction is selected and the override set lists 1 Face at 1 mm")]
#[then("the base thickness remains 2 mm")]
#[given("Shell is open with Allow Approximation enabled in its advanced properties")]
#[when("the user opens Type")]
#[then("Never too thin, Never too thick, and Mean are offered")]
#[when("the user chooses Never too thin and selects Specified tolerance")]
#[then("a percentage field appears with 10.0 percent displayed")]
#[when("the user clears Allow Approximation")]
fn features_r_s_step_12(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:12");
}

#[then("the approximation type, tolerance, and percentage controls are disabled")]
#[given(
    "the user edits Shell1, selects the third direction, adds a 1 mm side-face override and accepts"
)]
#[given("Shell1 is reopened with thickness overrides and advanced properties visible")]
#[when("the user selects the second Shell Type")]
#[then("the preview changes and the panel shows the basic behavior controls")]
#[then("the previously accepted Shell1 remains")]
#[when("the user selects the second Shell Type and accepts the preview")]
#[then("the model updates and reopening Shell1 shows that type selected")]
#[given("the user edits Shell1, selects the second Shell Type and accepts")]
#[given("Shell1 is reopened with the alternate Shell type")]
#[when("the user replaces its thickness with zero")]
#[then("an error indicator appears beside Thickness and OK is disabled")]
#[then("the previous shell remains")]
#[given("the user opens Shell, sets Thickness to 1 mm and enables Allow Approximation")]
#[given("the first Shell Type and first Direction are selected")]
#[when("the upper planar face is selected for removal")]
#[then("removes shows 1 Face")]
#[when("the lower rounded face is clicked")]
#[then("removes shows 3 Faces")]
#[when("the user accepts and reopens Shell1")]
#[then("removes shows 3 Faces and Thickness shows 1 mm")]
#[then("the Shell property panel closes")]
#[given("the part is displayed in 3D Model")]
#[when("Simplify is clicked")]
#[then("the Properties panel displays presets and simplification controls.")]
#[given("Simplify is open with the moderate-detail preset active")]
#[when("No Simplification is selected")]
#[then("Exclude Bodies by size is unchecked")]
#[then("the displayed removal categories are set to None.")]
#[given("Simplify is open and the Hole removal menu is open")]
#[when("Range is selected")]
#[then("a Max. Diameter field appears.")]
#[given("Simplify is open with an envelope preview for the solid displayed")]
#[then("the panel closes and the preview is removed.")]
#[given("Simplify is open with size-based exclusion cleared")]
#[then("the properties panel closes and the part view returns.")]
#[given("the user confirms Simplify with size-based exclusion disabled, creating Simplify1")]
#[when("the user finds Simplify1 in the browser and double-clicks it")]
#[then("its properties reopen with size-based exclusion cleared")]
#[when("the user cancels editing")]
fn features_r_s_step_13(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:13");
}

#[then("the panel closes and Simplify1 remains in the browser.")]
#[given("Simplify1 is open for editing")]
#[when("the user selects Range for Hole, Fillet and Chamfer")]
#[then("the panel displays Max. Diameter, Max. Radius and Max. Distance respectively.")]
#[given("the user sets Hole, Fillet and Chamfer to All and accepts the edit")]
#[given("Simplify1 is reopened for editing")]
#[when("the user selects Range for each and cancels the edit")]
#[then("reopening Simplify1 displays All for those selectors.")]
#[when("the user chooses Range for Pocket and Emboss")]
#[then("Max. Depth and Max. Height fields appear respectively.")]
#[given("the user sets Tunnel to All and accepts the edit")]
#[when("the user chooses None from its selector")]
#[then("the Tunnel selector displays None")]
#[given("the user checks Fill internal voids and Remove internal bodies and accepts the edit")]
#[when("the user clears both options and clicks Cancel")]
#[when("the user reopens Simplify1")]
#[then("both options are checked.")]
#[given("the user reopens Simplify1 for editing")]
#[when("the user enables Exclude Bodies by size and enters 1000 mm as Max. Diagonal")]
#[then("Exclude displays 7 / 8 Bodies")]
#[when("the user replaces the value with 1 mm")]
#[then("Exclude displays 1 / 8 Bodies.")]
#[given("the user reopens Simplify1 for editing with Exclude showing Select Bodies")]
#[when("the user clicks the icon beside the selector")]
#[then("the selector changes to Include and displays 8 / 8 Bodies")]
#[when("the user clicks the icon again")]
#[then("the selector returns to Exclude and displays Select Bodies.")]
#[given(
    "Sketch9 has a 10 mm radius circle centered at (900, 30) mm and a centerline from (850, 0) to (950, 0) mm"
)]
#[given(
    "the user revolves the circle in Sketch9 through 360 degrees around its centerline as a new solid"
)]
#[given("the part contains seven original solids and the separate toroidal solid")]
#[given("the user creates Simplify1 with size-based exclusion disabled and reopens it for editing")]
#[given("the user reopens Simplify1 and selects the fourth Replace control")]
#[given("the fourth Replace control is selected")]
#[given("the user selects the cylindrical body for an Orthogonal Bounding Box envelope preview")]
#[given("the cylindrical body is selected with Orthogonal Bounding Box")]
#[given("the toroidal body is selected with Orthogonal Bounding Box")]
#[when("the user selects the cylindrical body")]
#[when("the user selects the visible toroidal body")]
#[then("Envelopes displays 1 Body and a bounding-box preview appears")]
#[when("the user chooses Oriented Minimum Bounding Cylinder")]
fn features_r_s_step_14(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:14");
}

#[then("the preview changes to a cylinder")]
#[then("the preview changes to a cylinder.")]
#[when("the user clicks the selector clear control")]
#[then("Envelopes displays Select Bodies and the envelope preview disappears.")]
#[when("the user confirms the edit")]
#[then("a box appears in place of the selected cylinder")]
#[then("a box appears in place of the torus")]
#[then("reopening Simplify1 shows 1 Body and Orthogonal Bounding Box.")]
#[then("Envelopes displays 1 Body and Orthogonal Bounding Box is selected")]
#[given("the Exclude selector is active")]
#[given("the user reopens Simplify1 with the Exclude selector active")]
#[given("the viewport exposes the cylindrical body centered at (200, 0) mm")]
#[when("the user clicks the visible toroidal body")]
#[when("the user clicks that cylindrical body")]
#[then("Exclude displays 1 / 8 Bodies and the torus is removed from the view")]
#[then("Exclude displays 1 / 8 Bodies and the selected cylinder is removed from the view")]
#[then("the torus is visible again.")]
#[then("the selected cylinder is visible again")]
#[given("its completed sketch contains two points on a plane coincident with the top face")]
#[when("the user opens Sketch Driven Pattern")]
#[then("the Sketch Point selector displays 2 Points")]
#[then("OK is unavailable until a feature is selected")]
#[given("the two-point sketch is selected in Sketch Driven Pattern")]
#[when("the user selects Emboss1")]
#[then("two additional occurrences are previewed at the sketch points")]
#[when("the user accepts the first orientation")]
#[then("Sketch Driven Pattern1 appears in the browser")]
#[then("two new raised circular occurrences are visible on the face")]
#[given("Sketch Driven Pattern is open with Emboss1 and both sketch points selected")]
#[when("the user chooses the second Orientation option")]
#[then("a Reference Face selector appears and OK is unavailable without a reference face")]
#[when("the user returns to the first orientation")]
#[then("the Reference Face selector disappears and the preview returns")]
#[given(
    "the user creates Sketch Driven Pattern1 using Emboss1, the two sketch points and the first orientation"
)]
#[given(
    "the user creates Sketch Driven Pattern1 from Emboss1 and the two points using the first orientation"
)]
#[when("the user edits it and selects the second orientation")]
#[when("the user selects the planar side face as the reference face")]
#[then("the selector shows 1 Face, a preview appears, and OK is enabled")]
#[then("the second orientation and 1 Face remain selected")]
#[given("Sketch Driven Pattern1 is open for editing with the two sketch points selected")]
fn features_r_s_step_15(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:15");
}

#[when("the user activates Base Point and selects the top corner vertex at (0, 0, 20) mm")]
#[then("Base Point shows 1 Point and the occurrence preview shifts")]
#[then("the properties panel closes and the part display updates")]
#[given(
    "the user edits Sketch Driven Pattern1, selects the second orientation and a planar side reference face, chooses the top corner at (0, 0, 20) mm as Base Point and accepts"
)]
#[given("Sketch Driven Pattern1 is reopened for editing")]
#[when("the user opens Creation Method")]
#[then("Optimized, Identical, and Adjust are offered")]
#[when("the user selects Optimized and accepts")]
#[then("the MCAD Software reports problems executing the edit")]
#[then("the expanded warning reports that one or more feature occurrences failed to execute")]
#[given("Sketch Driven Pattern1 is reopened for editing with Creation Method Identical")]
#[when("the user chooses Adjust and clicks OK")]
#[then("Creation Method shows Adjust")]
#[then("the two sketch points, base point and reference face remain displayed")]
#[given(
    "Sketch Driven Pattern1 is reopened for editing with its two points, Emboss1, base point, reference face and the solid selected"
)]
#[when("the user clears the Sketch Point selection")]
#[then("the Sketch Point selector is empty")]
#[then("the feature, base point, reference face, and solid selections remain displayed")]
#[given("the rectangular solid has a visible planar end face")]
#[when("the user starts Slot and sets its length to 4 mm and width to 2 mm")]
#[when("the user clicks the face to place a position")]
#[then("the panel shows one position and a cut preview")]
#[then("Slot1 appears in the browser and the cut is visible")]
#[given("the user starts Slot and enters a 6 mm width")]
#[when("the user changes the length to 4 mm")]
#[then("red validation indicators appear")]
#[when("the user changes the width to 2 mm")]
#[then("those indicators disappear")]
#[given(
    "the user creates Slot1 on the top face near its center with rounded ends, 4 mm length, 2 mm width and 8 mm distance depth"
)]
#[given("the user opens Slot1 for editing")]
#[given("rounded ends are selected")]
#[when("the user selects rectangular ends and enters a 45 degree rotation")]
#[when("the user selects distance termination")]
#[then("the preview is rectangular and rotated and the Depth field shows 8 mm")]
#[when("the user accepts and reopens Slot1")]
#[then("those settings remain selected")]
#[when("the user selects To Surface")]
#[then("OK is disabled until a surface is selected")]
#[when("the user selects the XY origin plane")]
#[then("the selected surface remains shown")]
fn features_r_s_step_16(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_r_s:16");
}
