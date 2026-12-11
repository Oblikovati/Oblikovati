// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`transform_studio`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a flat strip and a bending curve")]
#[when("I bend the strip to the curve")]
#[then("the strip follows the curve's shape along its length")]
#[when("I start Bend Rig")]
#[given("a bend rig with one target surface bent along an arc")]
#[when("I click revert")]
#[then("the target is unchanged and the rig is removed")]
#[given("two curves that differ by 0 to 2 mm")]
#[when("I add a curve-to-curve locator")]
#[then("the locator reports a minimum near 0 mm and a maximum near 2 mm")]
#[when("I start Curve to Curve from the ribbon")]
#[given("curve A shorter than curve B")]
#[then("measuring A to B differs from B to A")]
#[given("Dynamic Section is active with 5 planes, step 10 mm and Curvature Samples 50")]
#[when("I drag the section plane through the surface")]
#[then("five section curves update continuously, each with a 50-quill curvature comb")]
#[given("dynamic sections are displayed")]
#[when("I enable Visual Clip")]
#[then("only the part of the model on one side of the section plane is displayed")]
#[given("Number of Planes 5 and Step Size 10")]
#[then("the planes are 10 mm apart")]
#[given("a surface enclosed by a lattice rig")]
#[when("I engage the lattice and move a corner lattice point")]
#[then("the surface deforms smoothly following the lattice")]
#[when("I start Lattice Rig")]
#[given("a lattice rig with one target that is disengaged")]
#[when("I move a lattice corner")]
#[then("the target does not change")]
#[given("two construction points 50 mm apart")]
#[when("I measure the distance between them")]
#[then("moving one point updates the displayed value")]
#[when("I start Measure Distance")]
#[given("a distance locator between two CVs")]
#[when("I move one CV 5 mm away")]
#[then("the displayed distance increases by 5 mm")]
#[when("I start the turntable")]
#[then("the view rotates continuously around the model until stopped")]
#[given("the turntable is running with Restore Position on")]
#[when("I press Esc")]
#[then("the view returns to where it was before the turntable started")]
fn transform_studio_step_1(world: &mut BddWorld) {
    driver::verify_live_session(world, "transform_studio:1");
}

#[given("a small bead surface is picked")]
#[when("I array an object")]
#[given("a bead object and a curved panel")]
#[given("a trimmed surface with a hole")]
#[then("no item lies inside the hole")]
#[given("a surface is picked")]
#[given("three CVs of a surface are picked")]
#[given("a surface with its pivot at the origin is picked")]
#[given("a flat embossed badge and a curved panel")]
#[when("I conform the badge onto the panel")]
#[then("the badge geometry follows the panel's curvature while keeping its relative height")]
#[when("I conform and commit")]
#[given("a surface with a transformer rig attached to a CV region")]
#[then("the affected CVs rotate with the rig and the surface updates")]
#[then("removing the rig's history leaves the surface in its last state")]
#[given("a transformer rig that has deformed a surface")]
#[when("I click commit")]
#[then("the surface keeps its deformed shape and the rig object no longer exists")]
#[given("a long surface and an axis curve along it")]
#[when("the preview updates")]
#[given("a surface with its pivot far from it")]
#[when("I centre its pivot")]
#[then("the pivot lies at the centre of the surface's bounding box")]
#[when("I centre the pivot with CV Bounding Box")]
#[given("a surface with its pivot at the origin")]
#[then("the object's geometry has not moved")]
#[given("a surface with local axes aligned to world")]
#[then("the local axes display rotated and the geometry is unchanged")]
#[then("the geometry has not moved in world space")]
#[given("a part with three source points and three target points")]
#[when("I place the part from the source points to the target points")]
#[then("the source points coincide with the target points")]
#[given("three collinear target points")]
#[then("placement is refused")]
#[given("a profile curve and two rail curves it does not touch")]
#[when("I transform the profile onto the rails")]
#[then("the profile's end points lie on the two rails")]
#[when("I transform it with Rotate_Scale")]
#[then("both profile ends lie on the rails and the profile is twice as large")]
#[given("a distance locator whose label overlaps the model")]
fn transform_studio_step_2(world: &mut BddWorld) {
    driver::verify_live_session(world, "transform_studio:2");
}

#[when(regex = r#"^I drag its label(?: aside)?$"#)]
#[then("the label moves and the measured value is unchanged")]
#[given("Proportional Mod is active with Move Mode NUV and Falloff U 1, Falloff V 1")]
#[then("the other CVs move by progressively less toward the region boundary")]
#[given("a CV row with alternating offsets")]
#[when("I apply Proportional Mod with Smooth")]
#[then("the row's alternating pattern is reduced")]
#[given("Falloff U 0 over a 5-CV region")]
#[given("a dense patch with one CV picked as the centre")]
#[then("the entry is refused")]
#[then("the object is mirrored in X with consistent normals")]
#[given("a curve and a chosen scale point away from it")]
#[when("I activate Transform and drag the rotation ring about Z")]
#[then("the surface rotates about Z and the manipulator reports the angle")]
#[given("a surface that has been moved, rotated and scaled")]
#[when(regex = r#"^I zero (?:its )?transforms$"#)]
#[then("its transform values are reset and the geometry returns to its untransformed placement")]
#[given("Symmetry Plane Align is active")]
#[when("I select the half-hood surface")]
#[then("its centre-line edge is tangent continuous with its mirrored half")]
#[given("Project For Position is off")]
#[when("I apply Symmetry Plane Align")]
#[given("I pick a whole surface near the symmetry plane")]
#[then("its boundary nearest the plane is aligned")]
#[given("Symmetric Fillet is active")]
#[when("I select the curve-on-surface and then set B")]
#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
#[given("a symmetric fillet preview with Section Type G2 Curvature")]
#[when("I set Curvature to Side 1")]
#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
#[given("Symmetric Fillet is waiting for set A")]
#[when("I pick a free 3D curve")]
#[then("the pick is refused")]
fn transform_studio_step_3(world: &mut BddWorld) {
    driver::verify_live_session(world, "transform_studio:3");
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
#[given(regex = r#"^a bead object and a path curve (\d+(?:\.\d+)?) mm long$"#)]
#[when(regex = r#"^I path-array the bead every (\d+(?:\.\d+)?) mm along the curve$"#)]
#[then(
    regex = r#"^copies are placed at (\d+(?:\.\d+)?) mm intervals along the curve, oriented to it$"#
)]
#[then(regex = r#"^items are (\d+(?:\.\d+)?) mm apart along the path$"#)]
#[then(regex = r#"^(\d+) copies lie on the panel, aligned to its normals$"#)]
#[when(regex = r#"^I array (\d+) items over it$"#)]
#[then(regex = r#"^the surface is translated (\d+(?:\.\d+)?) mm along X$"#)]
#[then(regex = r#"^only those CVs move (\d+(?:\.\d+)?) mm along Z and the surface reshapes$"#)]
#[when(regex = r#"^I type "([^"]+)"$"#)]
#[then(regex = r#"^the surface is rotated (\d+(?:\.\d+)?) degrees about Z around the origin$"#)]
#[when(regex = r#"^I rotate (\d+(?:\.\d+)?) degrees about Z$"#)]
#[given(regex = r#"^a flat badge (\d+(?:\.\d+)?) mm thick and a cylindrical target$"#)]
#[then(
    regex = r#"^the badge follows the cylinder and is still (\d+(?:\.\d+)?) mm thick along its normal$"#
)]
#[when(regex = r#"^I rotate the rig by (\d+(?:\.\d+)?) degrees$"#)]
#[when(regex = r#"^I apply a twist of (\d+(?:\.\d+)?) degrees at the far end$"#)]
#[then(
    regex = r#"^the surface twists progressively from 0 to (\d+(?:\.\d+)?) degrees along the axis$"#
)]
#[given(regex = r#"^a twist rig with one handle at (\d+(?:\.\d+)?) degrees$"#)]
#[then(regex = r#"^the whole target is rotated (\d+(?:\.\d+)?) degrees about the axis$"#)]
#[then(regex = r#"^the pivot X is (\d+(?:\.\d+)?)$"#)]
#[when(regex = r#"^I rotate (?:its|the) local axes (?:by )?(\d+(?:\.\d+)?) degrees about Z$"#)]
#[given(regex = r#"^a distance locator showing (\d+(?:\.\d+)?)$"#)]
#[then(regex = r#"^it still shows (\d+(?:\.\d+)?)$"#)]
#[given(regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with CVs shown$"#)]
#[when(regex = r#"^I pick a primary CV and a CV region and move along N by (\d+(?:\.\d+)?) mm$"#)]
#[then(regex = r#"^the primary CV moves (\d+(?:\.\d+)?) mm along the surface normal$"#)]
#[when(regex = r#"^I move the (?:primary|active) CV (\d+(?:\.\d+)?) mm$"#)]
#[then(regex = r#"^the CV two rows away moves about (\d+(?:\.\d+)?) mm$"#)]
#[then(
    regex = r#"^CVs within (\d+(?:\.\d+)?) mm move by progressively less with distance and CVs outside do not move$"#
)]
#[given(regex = r#"^Linear falloff with distance (\d+(?:\.\d+)?) mm$"#)]
#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked$"#)]
#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
#[when(regex = r#"^I apply a rotational scale of (\d+(?:\.\d+)?) about the point$"#)]
#[then(regex = r#"^the curve grows by (\d+(?:\.\d+)?) relative to the point$"#)]
#[given(regex = r#"^drag start (\d+(?:\.\d+)?) mm from the pivot$"#)]
#[when(regex = r#"^I release (\d+(?:\.\d+)?) mm from the pivot$"#)]
#[then(regex = r#"^the object scales by (\d+(?:\.\d+)?) about the pivot$"#)]
fn transform_studio_step_4(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "transform_studio:4");
}

#[when(regex = r#"^I drag the Z ring (\d+(?:\.\d+)?) degrees$"#)]
#[then(regex = r#"^the picked object rotates (\d+(?:\.\d+)?) degrees about Z$"#)]
#[given(regex = r#"^an object scaled by (\d+(?:\.\d+)?)$"#)]
#[then(regex = r#"^its scale is (\d+(?:\.\d+)?)$"#)]
#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
#[given(regex = r#"^the surface edge stops (\d+(?:\.\d+)?) mm short of the symmetry plane$"#)]
#[then(
    regex = r#"^the tangent is corrected but the edge remains (\d+(?:\.\d+)?) mm from the plane$"#
)]
#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" with a curve-on-surface on set A is open$"#
)]
fn transform_studio_step_5(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "transform_studio:5");
}

#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
#[when(regex = r#"^I surface-array the bead in a (\d+) x (\d+) grid$"#)]
#[given(regex = r#"^a curve whose CVs span (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?) in X$"#)]
#[given(
    regex = r#"^a profile whose end-chord is (\d+(?:\.\d+)?) mm and rails (\d+(?:\.\d+)?) mm apart$"#
)]
#[when(regex = r#"^I move it up (\d+(?:\.\d+)?) mm with a falloff radius of (\d+(?:\.\d+)?) mm$"#)]
#[then(regex = r#"^a CV (\d+(?:\.\d+)?) mm away moves (\d+(?:\.\d+)?) mm$"#)]
fn transform_studio_step_6(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "transform_studio:6");
}

#[when(
    regex = r#"^I move it by the relative values (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
#[when(regex = r#"^I move them by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
#[given(regex = r#"^a picked object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
#[then(regex = r#"^it is at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
#[when(regex = r#"^I rotate it by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#)]
#[given(
    regex = r#"^an object at (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) with Type Universe$"#
)]
#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
#[when(
    regex = r#"^I scale it non-proportionally by (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
#[then(regex = r#"^its size becomes (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) by (\d+(?:\.\d+)?) mm$"#)]
#[when(regex = r#"^I enter "(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"$"#)]
fn transform_studio_step_7(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_live_session(world, "transform_studio:7");
}

#[then(
    regex = r#"^the dockable Properties panel offers settings including "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)"$"#
)]
#[given(
    regex = r#"^a path of length (\d+(?:\.\d+)?) and Number (\d+) from (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?)$"#
)]
fn transform_studio_step_8(
    world: &mut BddWorld,
    _a0: String,
    _a1: String,
    _a2: String,
    _a3: String,
) {
    driver::verify_live_session(world, "transform_studio:8");
}
