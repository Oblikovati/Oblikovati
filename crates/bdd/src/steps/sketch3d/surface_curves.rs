// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: Curve on Face, Intersection, Project to Surface, Silhouette, and Include Geometry (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and enters an empty 3D Sketch3")]
#[given("Solid1 has a visible planar face")]
#[given("3D Sketch3 is empty and the solid top face is visible")]
#[given("3D Sketch3 is empty and active")]
#[given("the 3D Sketch tab is active and no command is active")]
#[given(
    "the rectangular solid has an XY-parallel front end face separated from the XY origin plane"
)]
#[given("the front end face and XY Plane are parallel and separated")]
#[given("the YZ origin plane crosses the interior of that face")]
#[given("the active 3D sketch contains no geometry")]
#[given("3D Sketch3 is active with the rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid and origin planes visible")]
#[given("3D Sketch3 is active with a rectangular solid visible")]
#[given("3D Sketch3 is active with no command running")]
#[given("3D Sketch3 is active with a rectangular solid visible and no command running")]
#[given(
    "the user creates 3D Sketch3 with a line from (-30, -18, 30) mm to (-10, -8, 30) mm and exits Line"
)]
#[given("3D Sketch3 remains active")]
#[given("Solid1 is visible in the viewport")]
#[given("3D Sketch3 contains a visible curve")]
#[given("the source line in 3D Sketch3 is visible above the solid top face")]
#[given("Solid1 is selected")]
#[given("no body is selected in the part containing only Solid1")]
#[given("the Create Silhouette Curve dialog has Solid1 selected and Direction active")]
#[given("the Create Silhouette Curve dialog is open with Direction active")]
#[given(
    "the setup has created Silhouette Curve1 on this fixture's Solid1 using Z Axis, with the feature under 3D Sketch3"
)]
#[given("the user checks Exclude straight faces")]
#[given("the user opens Silhouette Curve, selects Solid1 and the X Axis")]
#[given("the Create Silhouette Curve dialog has Solid1 and X Axis selected")]
#[given(
    "a disposable copy of the native fixture \"fixtures/cad/body-properties-start.opd\" containing a rectangular solid named Solid1 is open"
)]
#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
#[given("the user creates and enters 3D Sketch3")]
#[given("the user uses Include Geometry to include one visible solid edge and ends the command")]
#[given("another visible solid edge remains available for inclusion")]
#[given("a different Solid1 edge remains available for inclusion")]
#[given("Solid1 has a visible model edge that is not included in 3D Sketch3")]
#[given("3D Sketch3 contains an included model edge")]
fn surface_curves_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[then("the command prompts for a first point on a face or a face vertex")]
#[then("the face is highlighted green")]
#[then(
    "the prompt reads \"Select next point on face, snap vertex on face or double click to end spline.\""
)]
#[then("a spline preview follows the selected points on the face")]
#[then("cyan point markers appear at the selected points")]
#[then("a Curve On Face1 entry appears under 3D Sketch3")]
#[then("Curve On Face1 appears under 3D Sketch3")]
#[then("the curve remains visible on the face")]
#[then("Curve On Face1 is visible on Solid1")]
#[then("Curve On Face remains active for another placement")]
#[then("the second point is the current spline endpoint")]
#[then("a Create Curve on Face error dialog opens")]
#[then("the dialog says \"Failed to create a spline because two adjoining points were the same\"")]
#[then("the error dialog closes")]
#[then("Curve On Face remains active and prompts for a first point on a face or a face vertex")]
#[then("the context menu offers Repeat Curve on Face")]
#[then("the context menu offers Insert Point and Close Spline")]
#[then("the context menu offers Break Link")]
#[then("the context menu offers Delete and Finish 3D Sketch")]
#[then("the pick cue identifies \"1. Curve (3D Sketch3)\"")]
#[then("the tooltip says it creates an associative 3D curve directly on a face")]
#[then("the tooltip says the curve can be associated with edges or vertices using constraints")]
#[then("the tooltip says the curve is constrained to the part face")]
#[then("a dialog titled 3D Intersection Curve opens")]
#[then("geometry selectors 1 and 2 are displayed")]
#[then("an intersecting-geometry illustration is displayed")]
#[then("selector 1 is active")]
#[then("selector 1 is active and OK is disabled")]
#[then("a help control is visible")]
#[then("the 3D Intersection Curve dialog opens with selector 1 active")]
#[then("selector 2 becomes active")]
#[then("selector 2 is active")]
#[then("the selected face appears violet with a blue edge")]
#[then("XY Plane appears as a translucent blue sheet through the solid")]
#[then("YZ Plane appears translucent blue across the solid")]
#[then("selector 2 contains XY Plane")]
#[then("both selectors contain their selected geometry")]
#[then("the error dialog offers Edit and Cancel")]
#[then("the intersection command ends without displaying a created intersection curve")]
#[then("the 3D Intersection Curve definition dialog is shown again")]
fn surface_curves_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "surface_curves_then_a0_p1");
}

#[then("a new straight yellow intersection curve appears across the selected face")]
#[then("the new intersection curve is visible in the active sketch")]
#[then("the new intersection curve is removed")]
#[then("no intersection curve is created")]
#[then("no curve from the cancelled operation remains")]
#[then("the pre-existing sketch geometry and solid remain visible")]
#[then("the intersection command ends")]
#[then("the dialog closes and the intersection command ends")]
#[then("the active 3D sketch remains open")]
#[then("a Project Curve to Surface dialog opens")]
#[then("the Project Curve to Surface dialog reopens")]
#[then("Faces and Curves selectors are displayed")]
#[then("Faces is the active selector and Curves is inactive")]
#[then("three Output icon choices are displayed")]
#[then("the first Output icon is selected with a blue background")]
#[then("the second Output icon is selected with a blue background")]
#[then("the third Output icon is selected with a blue background")]
#[then("a Help control is displayed at the lower-left of the dialog")]
#[then("a Direction selector is displayed below the Output choices")]
#[then("OK and Apply are disabled while Cancel is enabled")]
#[then("the face is highlighted blue")]
#[then("a \"1. Face\" cue appears")]
#[then("the curve is highlighted blue")]
#[then("a blue axis line appears across the solid with yellow endpoint markers")]
#[then("green direction arrows appear along the axis")]
#[then(
    "the status prompt reads \"Select planar face, workplane, linear edge, sketch line or workaxis\""
)]
#[then("a Project to Surface1 entry appears under 3D Sketch3")]
#[then("Project to Surface1 remains in the model browser")]
#[then("yellow projected curve geometry appears on the solid")]
#[then("its projected geometry remains visible")]
#[then("Project to Surface1 appears under 3D Sketch3 with its projected geometry visible")]
#[then("the face, curve, and direction are represented in the viewport")]
#[then("the Direction selector appears disabled")]
#[then(
    "the tooltip describes an associative 3D curve along the outer boundary determined by a direction vector"
)]
#[then("the tooltip lists work planes, planar faces, edges, and axes as direction inputs")]
#[then("the tooltip says faces in the pull direction are ignored")]
#[then("a Create Silhouette Curve dialog opens")]
#[then("the Create Silhouette Curve dialog reopens")]
#[then("Body and Direction selectors are displayed")]
#[then("a Faces selector is displayed under Exclusion")]
fn surface_curves_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "surface_curves_then_a0_p2");
}

#[then("Exclude straight faces and Exclude internal faces are unchecked")]
#[then("the body remains highlighted cyan")]
#[then("Solid1 is highlighted cyan in the viewport")]
#[then("Solid1 remains highlighted cyan")]
#[then("Direction is the active selector")]
#[then(
    "a blue direction line with yellow endpoint markers and green arrows appears across the body"
)]
#[then("a blue direction line with green arrows and yellow endpoint markers appears")]
#[then("a Silhouette Curve1 entry appears under 3D Sketch3")]
#[then("Silhouette Curve1 remains in the model browser")]
#[then("yellow curve geometry appears along the solid silhouette")]
#[then("yellow silhouette curve geometry appears on the solid")]
#[then("a yellow silhouette curve appears on the solid")]
#[then("the silhouette geometry remains visible in the viewport")]
#[then("the applied curve remains visible")]
#[then("the dialog closes without creating a silhouette curve")]
#[then("the body and direction are represented in the viewport")]
#[then("both exclusion checkboxes are checked")]
#[then("the selected face shows a blue fill and green outline")]
#[then("a nearby cue identifies \"1. Face\"")]
#[then("the status prompt reads \"Select faces to exclude\"")]
#[then("no silhouette curve is created")]
#[then("an update error reports \"Part1: Errors occurred during update\"")]
#[then("the definition dialog reopens with X Axis selected")]
#[then("Exclude straight faces remains checked")]
#[then("the newly created silhouette curve is removed")]
#[then("the applied silhouette curve is removed")]
#[then("the pre-existing solid and sketch geometry remain visible")]
#[then("the definition dialog remains open")]
#[then("Apply and OK become disabled")]
#[then("the definition dialog closes")]
#[then(
    "the help says the command copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch"
)]
#[then("the help says the copies are associative and may be used as paths for a 3D sweep")]
#[then("the help compares the command with Project Geometry in a 2D sketch")]
#[then("the status prompts \"Select edge or sketch geometry to include\"")]
#[then("a plus marker appears beside the viewport pointer")]
#[then("the edge is highlighted green")]
#[then("the command remains ready to include more geometry")]
#[then("Include Geometry remains ready to include more geometry")]
#[then("no separate Include Geometry feature row appears under 3D Sketch3")]
#[then("the included edge remains visible as a curve in 3D Sketch3")]
fn surface_curves_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "surface_curves_then_a0_p3");
}

#[then("the marking menu offers Delete, Undo, Construction, and Finish 3D Sketch")]
#[then(
    "the context menu offers Repeat Include Geometry, Select Other..., Copy, Edit 3D Sketch, Delete Constraints, Insert Point, Show All Constraints, Show Constraints, Properties..., Measure, Break Link, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
#[then("the context menu offers Repeat Include Geometry")]
#[then("the context menu offers Break Link and Properties")]
#[then("a Geometry Properties dialog opens")]
#[then("Line Color, Line Type, and Line Weight are set to Default")]
#[then("Scale is unchecked and its value is 1.00")]
#[then("the Scale value field is disabled")]
#[then("OK and Cancel are enabled while Apply is disabled")]
#[then("the Geometry Properties dialog closes")]
#[then("the included curve remains visible")]
fn surface_curves_then_a0_p4(world: &mut BddWorld) {
    assert_live_sketch3d(world, "surface_curves_then_a0_p4");
}

#[then(expr = "the dialog displays {string}")]
#[then(expr = "the status hint reads {string}")]
fn surface_curves_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "surface_curve", &[arg0.as_str()]);
    assert_live_sketch3d(world, "surface_curves_then_a1_p1");
}

#[then(expr = "a dialog titled {string} reports {string}")]
fn surface_curves_then_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_sketch3d_action(world, "surface_curve", &[arg0.as_str(), arg1.as_str()]);
    assert_live_sketch3d(world, "surface_curves_then_a2_p1");
}

#[when("the user clicks Curve On Face in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks a point on the face")]
#[when("the user clicks additional points on the face")]
#[when("the user double-clicks a new endpoint on the face")]
#[when("the user clicks two distinct points on the face")]
#[when("the user double-clicks that same endpoint")]
#[when(
    "the user creates a Curve On Face spline with a first point, an additional point, and a double-clicked endpoint"
)]
#[when("the user creates a Curve On Face spline on Solid1")]
#[when("the user right-clicks Curve On Face1 in the model browser")]
#[when("the user clicks along Curve On Face1 away from a visible point marker")]
#[when("the pointer hovers over the Curve On Face ribbon command")]
#[when("the user clicks Intersection Curve in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks the solid front face")]
#[when("the user clicks the solid front face for selector 1")]
#[when("the user opens Intersection Curve and selects the solid front face for selector 1")]
#[when("the user selects XY Plane for selector 2")]
#[when("the user creates an intersection curve from the solid front face and YZ Plane")]
#[when("the user clicks Project to Surface in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks a face on Solid1")]
#[when("the user clicks the Curves selector")]
#[when("the user clicks the visible 3D curve")]
#[when("the user clicks the Direction selector")]
#[when("the user clicks Z Axis in the model browser")]
#[when(
    "the user creates Project to Surface1 by selecting the solid face, the source curve, and the Z Axis, then clicks OK"
)]
#[when("the user double-clicks Project to Surface1 in the model browser")]
#[when("the user clicks the second Output icon")]
#[when("the user clicks the third Output icon")]
#[when("the user hovers over Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks Z Axis in the model browser as the direction")]
#[when("the user clicks X Axis in the model browser")]
#[when("the user double-clicks Silhouette Curve1 in the model browser")]
#[when("the user clicks the Exclude straight faces checkbox")]
#[when("the user clicks Exclude straight faces to clear it")]
#[when("the user clicks the Exclude internal faces checkbox")]
#[when("the user clicks Faces in the Exclusion section")]
#[when("the user hovers over Include Geometry in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks Include Geometry in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn surface_curves_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "surface_curve");
}

#[when("the user right-clicks the included curve in the viewport")]
#[when("the user clicks \"Properties...\"")]
fn surface_curves_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "surface_curve");
}
