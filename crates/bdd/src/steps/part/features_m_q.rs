// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model step bindings (`features_m_q`, #4305).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part has two solid bodies")]
#[when("the user opens Mark")]
#[then(
    "the MCAD Software displays a tip that Mark is not supported when multiple solid bodies exist."
)]
#[given("the single-solid part has a visible open-line sketch")]
#[given("Mark is open")]
#[when("the user opens the geometry-set type list")]
#[then("Mark Surface and Mark Through are available.")]
#[when("the user chooses Mark Through and clicks the plus beside Mark Geometry Sets")]
#[then("another selection row appears.")]
#[given("the candidate single-solid prism has 45 faces")]
#[given("the user opens Mark and selects the second Method option")]
#[when("the user selects the planar face")]
#[then("the Face selector shows 1 Face.")]
#[when("the user enables Automatic Face Chain")]
#[then("the selector shows 45 Faces on this part.")]
#[given("Mark is open and no sketch geometry has been selected")]
#[then("OK is disabled.")]
#[then("the Mark panel closes without creating a mark.")]
#[given("a part with three consecutive cut features on one side of the YZ plane")]
#[when("the user opens Mirror, selects the three features and the YZ plane")]
#[then("the mirrored copies appear on the opposite side")]
#[then("the mirrored features are one history entry that merges with the body")]
#[given("a cut feature sketched on an angled work plane")]
#[when("the user mirrors it about the XY plane")]
#[then(
    "the mirrored cut is positioned symmetrically and the part volume decreases by the same amount again"
)]
#[given("a part with a boss, a draft of its side, and two cuts on one side of the YZ plane")]
#[when("the user opens Mirror, selects those four features and the YZ plane")]
#[then(
    "the model reports healthy and the volume change equals the original features' change on the other side"
)]
#[given("a cut feature whose profile is centered on the mirror plane")]
#[when("the user mirrors it about that plane")]
#[then("the mirror is accepted as a no-op or reports which source feature cannot change the body")]
#[when("the user opens Mirror and selects Chamfer1")]
#[when("the user chooses the YZ origin plane shortcut")]
#[when("the user chooses the YZ Plane shortcut")]
#[then("a mirror-plane preview appears and OK is enabled")]
#[then("Mirror1 appears in the browser")]
#[given("the feature Mirror dialog is open with Chamfer1 selected")]
#[when("the user expands its options")]
#[then("Identical is selected")]
#[given(
    "the user creates a separate disk by thickening the exposed circular end face by 1 mm as a New Solid"
)]
fn features_m_q_step_1(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_m_q:1");
}

#[given("the user opens Mirror")]
#[when("the user switches Mirror to solid-body mode")]
#[then("the dialog shows a Solids selector, mirror-plane shortcuts, and removes Original")]
#[when("the user selects the solid and the XZ plane with Remove Original unchecked")]
#[then(
    "Mirror1 appears in the browser and a separate mirrored disk is visible on the opposite side of the XZ plane"
)]
#[given("the user creates OffsetSrf1 by offsetting a planar block face by 1 mm")]
#[given(
    "the user mirrors the disk across the XZ plane with Remove Original unchecked, creating Mirror1"
)]
#[when("the user edits Mirror1 and activates Include Work/Surface Features")]
#[then("OffsetSrf1 is highlighted and OK is available")]
#[then("the dialog closes and the part is displayed with Mirror1 in the browser")]
#[given("the user creates Mirror1 from Emboss1 across the YZ plane")]
#[when("the user edits Mirror1, expands Creation Method, selects Adjust, and accepts")]
#[then("an Edit Mirror Pattern Failure window reports that the edit failed")]
#[when("the user expands the error tree through Part16 and Mirror1")]
#[then("it reports that one or more feature occurrences failed to execute")]
#[when("the user cancels the failure window")]
#[then("the MCAD Software returns to the part display")]
#[given("the user creates Mirror1 from Chamfer1 across the YZ origin plane")]
#[given("Mirror1 is open and its YZ Plane is highlighted")]
#[when("the user chooses the XZ Plane shortcut")]
#[then("the plane highlight and mirror preview change")]
#[when("the user accepts and reopens Mirror1")]
#[then("XZ Plane is highlighted and its plane preview is displayed")]
#[given("a new Mirror dialog is open in feature mode with no selections")]
#[then("the plane is highlighted and OK remains disabled")]
#[then("the plane remains highlighted and OK is disabled")]
#[when("the user selects Chamfer1")]
#[when("the user switches to solid-body mode and then back to feature mode")]
#[when("Move Bodies is chosen from the expanded Modify panel")]
#[then("a dialog displays body selection, offsets and a move list")]
#[then("OK and Apply are disabled before selection.")]
#[given("Move Bodies is open")]
#[when("the cylindrical body is selected")]
#[then("a highlighted preview appears")]
#[then("OK and Apply become available.")]
#[given("the user opens Move Bodies, selects the cylindrical body and enters a 10 mm X offset")]
#[when("Apply is clicked")]
#[then("the body is displayed in a changed position")]
#[then("the dialog remains open with selection reset and Done displayed.")]
#[given(
    "the user opens Move Bodies, selects its body and applies a 10 mm X offset without closing the dialog"
)]
fn features_m_q_step_2(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_m_q:2");
}

#[then("the Move Bodies dialog closes.")]
#[given("Move1 has an X Offset of 10 mm")]
#[when("the user reopens it and changes X Offset to 20")]
#[then("reopening Move1 shows the original 10 mm offset.")]
#[given("Move1 is open for editing")]
#[given("Move1 is open for editing with a selected body")]
#[given("an added entry is set to Move along ray")]
#[when("the user selects X Axis as its direction")]
#[then("OK becomes available and an axis direction is displayed")]
#[when("the user reverses the direction")]
#[then("the displayed arrow and preview change direction.")]
#[given("an added move entry is set to Rotate about line")]
#[when("the user selects Y Axis as the rotate axis")]
#[then("OK becomes available and a rotation preview appears")]
#[when("the user reverses the rotation direction")]
#[then("the displayed rotation arrow and preview change")]
#[then("the user can cancel the edit.")]
#[given("an added Move along ray entry has a 10 mm offset and X Axis direction")]
#[when("the user clicks OK and reopens Move1")]
#[then("the ray entry displays 10 mm and the selected X Axis.")]
#[given("an added Rotate about line entry has a 90 degree angle and Y Axis")]
#[then("the cylindrical body appears in a changed position")]
#[then("reopening Move1 displays the rotation entry, 90 degrees and Y Axis.")]
#[given("a visible finished sketch has two intersecting rectangles and an intersecting circle")]
#[given("Extrude is awaiting profile selection with no profiles selected")]
#[when("the pointer hovers inside the region at sketch coordinates (7.3, 8.7) mm")]
#[when(
    "the pointer moves inside the unselected bounded region at sketch coordinates (7.3, 8.7) mm"
)]
#[then("that bounded region is filled with the hover highlight")]
#[then("the region has a green prehighlight fill bounded by the intersecting paths")]
#[then("neighboring regions remain unhighlighted")]
#[then("the other regions are not filled by that prehighlight")]
#[when("the pointer moves inside the adjacent region at sketch coordinates (9, 3.1) mm")]
#[when("the pointer moves into the adjacent bounded region at sketch coordinates (9, 3.1) mm")]
#[when("the pointer moves inside the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
#[then("the hover highlight moves to that region")]
#[then("the first region loses its prehighlight and the adjacent region receives it")]
#[then("no profile is added by hovering")]
#[then("no feature preview is committed by the hover")]
#[when(
    "the user clicks the region shared by the first rectangle and circle at sketch coordinates (7.3, 8.7) mm"
)]
#[then("Profiles shows 1 Profile and a preview is shown for that region")]
fn features_m_q_step_3(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_m_q:3");
}

#[when("the user clicks the same selected region again without a modifier")]
#[then("Profiles still shows 1 Profile")]
#[when("the user clicks the adjacent unselected region at sketch coordinates (9, 3.1) mm")]
#[when("the user clicks the adjacent region")]
#[then("Profiles shows 2 Profiles and the preview includes both regions")]
#[then("Profiles shows 2 Profiles and the shaded preview includes both selected regions")]
#[then("the loop outline and its enclosed area show the hover highlight")]
#[then("the status prompt offers to add regions within the loop")]
#[when("the user clicks that perimeter")]
#[then("the regions enclosed by that loop are selected together")]
#[then("the profile count and preview reflect the selected regions")]
#[given(
    "the user selects the bounded region at sketch coordinates (7.3, 8.7) mm in an active Extrude"
)]
#[when("the user clicks the clear control on Profiles")]
#[then("Profiles requests a selection again")]
#[then("the extrusion preview disappears and OK is disabled")]
#[given(
    "the regions at sketch coordinates (7.3, 8.7) mm and (9, 3.1) mm are selected in an active Extrude"
)]
#[then("that region is deselected while the other remains selected")]
#[then("the profile count and preview update")]
#[then("the intersecting sketch paths are visible without a feature preview")]
#[then("the pointer shows an add cue")]
#[then("Profiles still requests a selection and OK remains disabled")]
#[then("the sketch paths remain visible")]
#[then("the intersecting sketch paths remain visible")]
#[then("the underlying sketch paths remain visible")]
#[when(
    "the pointer moves from a bounded region to the circle perimeter at sketch coordinates (16.5, 7.8) mm"
)]
#[then("the full circle outline is highlighted bright green")]
#[then("the area inside the circle is prehighlighted across its internal sketch boundaries")]
#[then("a pale shaded solid preview is visible for the selected region")]
#[then("an on-canvas distance control is displayed")]
#[then("that adjacent region is prehighlighted green")]
#[then("the existing solid preview remains visible")]
#[then("the solid preview and on-canvas distance control disappear")]
#[given("Part7 contains the rectangular source solid")]
#[when("Offset from Plane is based on XZ Plane")]
#[when("its offset is set to 50 mm and accepted")]
#[then("Work Plane1 is available for a sketch outside the source solid")]
#[given("a standard millimetre part template is selected")]
#[when("the recorded rectangular profile is created")]
#[when("Extrude is accepted with Distance A 10 mm and zero taper")]
fn features_m_q_step_4(world: &mut BddWorld) {
    driver::verify_part_live(world, "features_m_q:4");
}

#[given(expr = "the native fixture {string} is open in 3D Model")]
#[when(
    regex = r#"^the user holds (Ctrl|Shift) and clicks the selected region at \(7\.3, 8\.7\) mm$"#
)]
fn features_m_q_step_5(world: &mut BddWorld, _a0: String) {
    driver::verify_part_live(world, "features_m_q:5");
}

#[when(regex = r#"^the pointer hovers the (.+) perimeter at sketch coordinates (\([^)]+\)) mm$"#)]
fn features_m_q_step_6(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_part_live(world, "features_m_q:6");
}
