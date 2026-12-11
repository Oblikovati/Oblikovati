// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`eval_b`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a curve with object editor handles displayed")]
#[given("a surface with Initial boundary constraint Position And Tangent")]
#[when("I drag a handle")]
#[then("the curve reshapes according to the handle's motion")]
#[then("the surface edges keep their position and tangent")]
#[given("a surface showing one isoparm per span")]
#[then("four isoparms are drawn per span and the surface geometry is unchanged")]
#[given("a skin surface committed in the Model Browser")]
#[given("a surface is present")]
#[given("a surface with no construction history")]
#[when("I query edit it")]
#[when("I query it with the alternate pick")]
#[when("I left-click it with Query Edit")]
#[then("the skin options open with the surface's stored settings and its input curves highlighted")]
#[then("its degree, spans and other geometric information are reported")]
#[given("a convex curved surface")]
#[given("a sphere of radius 10 at the origin")]
#[when("I create horizon lines as seen along the view direction")]
#[then("a curve-on-surface traces the silhouette of the surface for that direction")]
#[then("one curve-on-surface is created along the equator")]
#[given("a closed shell box 10 x 20 x 30 mm")]
#[given("an open box shell missing one face")]
#[when(regex = r#"^I (?:evaluate|compute) mass properties$"#)]
#[then(
    "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid"
)]
#[then("Surface Area is reported and Volume shows \"open\"")]
#[given("a surface with one tight bend")]
#[given("a sphere of radius 10")]
#[when(regex = r#"^I (?:evaluate min/max curvature|run Min/Max Curvature)$"#)]
#[then(
    "locators mark the point of maximum curvature at the bend and the point of minimum curvature"
)]
#[then("one locator labelled \"constant\" is placed")]
#[given(regex = r#"^a hood surface (?:with a ground reference|set with ground at 0)$"#)]
#[when("I evaluate pedestrian protection for the standard wrap-around distances")]
#[then("lines marking the wrap-around distances and the head-impact zone are created on the hood")]
#[then("two impact curves bound the head-impact zone")]
#[given("three points forming a right angle")]
#[given("three collinear points with the vertex in the middle")]
#[when("I measure the angle")]
#[given("a semicircle of radius 10 mm")]
#[given("a closed circle of circumference 100")]
#[when("I measure its arc length")]
fn eval_b_step_1(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_b:1");
}

#[given("a circle of radius 10 mm")]
#[when("I measure its diameter")]
#[when("I pick a freeform curve")]
#[then("the prompt says not a circle")]
#[when("I measure its radius")]
#[when("I measure the radius on a straight line")]
#[then("the label shows infinity")]
#[given("a nearly planar curve and a construction plane")]
#[given("a surface crossing the plane")]
#[when("I add an object-to-plane locator")]
#[then("the locator reports how far the curve departs from the plane")]
#[then("the minimum deviation is negative")]
#[given("a perspective view of a model with no active markup")]
#[given("an active markup")]
#[given("a markup drawn in the perspective window")]
#[when("I draw a freehand stroke with a markup brush")]
#[when("I drag with the middle button and then with the right button")]
#[then("a markup is created on the current view containing the stroke")]
#[then("rotating the view exits the markup and it appears in the markup list")]
#[then("a horizontal stroke and then a vertical stroke are drawn")]
#[then("the markup is hidden until the saved view is restored")]
#[given("I click a position on the canvas")]
#[when("I commit without typing")]
#[then("picking the text later lets me edit it")]
#[then("no text item is created")]
#[given("an active canvas layer with an image")]
#[given("a scene without sketch canvases")]
#[when("I choose Transform Layer")]
#[when("I click Reset")]
#[then("the prompt says the transform tool cannot be used")]
#[then("the layer transform is identity")]
#[given("a mesh whose normals point inward")]
#[given("a mesh with two disconnected shells")]
#[when("I reverse its orientation")]
#[when("I click one shell")]
#[then("its normals point outward")]
#[then("only that shell's normals are reversed")]
#[given("a surface committed in the Model Browser")]
#[given("a visually flipped surface committed in the Model Browser")]
#[when("I reverse its visual orientation")]
fn eval_b_step_2(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_b:2");
}

#[when("I edit its input curve")]
#[then("its visual front and back swap and its history remains")]
#[then("the rebuilt surface is still visually flipped")]
#[given("section curves cut along X, Y and Z")]
#[given("two curves in planes x=0 and x=10 and one curve in plane z=5")]
#[when(regex = r#"^I sort (?:sections|them)$"#)]
#[then("the X, Y and Z sections are placed on separate layers")]
#[then("two curves are on layer sections_X and one on sections_Z")]
#[given("a closed model with a section plane")]
#[given("visual clip is on with the box half clipped away")]
#[when("I enable visual clip")]
#[when("I click on the clipped half")]
#[then(
    "only the part of the model on one side of the plane is drawn and the section lines remain visible"
)]
#[then("nothing is selected")]
#[given(
    regex = r#"^(?:an active sketch canvas(?: and a mouse| over a side view)?|an active canvas(?: layer| and the (?:Air Brush|Pen))?)$"#
)]
#[given("an active sketch canvas and a blue brush colour")]
#[given(regex = r#"^a painted stroke on (?:the active|a transparent) canvas layer$"#)]
#[given("the scene has no sketch canvas")]
#[given("a fully transparent area of the active layer")]
#[when("I spray the same area three times")]
#[when("I hold the pointer still for 2 seconds")]
#[then("the area darkens with each pass and has soft edges")]
#[then("the paint at that point becomes darker over time")]
#[then("a solid stroke about 16 pixels wide is painted")]
#[then("the stroke is 16 canvas pixels wide with a 1 pixel antialiased edge")]
#[when(
    regex = r#"^I (?:pass the hard eraser over part of it|erase over it with the hard eraser)$"#
)]
#[then("that part of the stroke is completely removed")]
#[then("the erased pixels become transparent rather than a background colour")]
#[when(regex = r#"^I pass the soft eraser over it(?: once)?$"#)]
#[then("the stroke is partially faded rather than fully removed")]
#[then("the alpha there remains 0")]
#[when("I drag a stroke with the pen")]
#[when("I RMB-drag diagonally")]
#[when("I MMB-drag diagonally")]
#[when("I drag with the left button using the pencil")]
#[when("I start the Pencil tool")]
#[then("a solid blue hard-edged stroke is painted")]
#[then("a vertical line along the canvas V axis is drawn")]
#[then("a horizontal line along the canvas U axis is drawn")]
#[then("a thin grey freehand stroke is painted on the active canvas layer")]
fn eval_b_step_3(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_b:3");
}

#[then("a horizontal stroke and then a vertical stroke are painted")]
fn eval_b_step_4(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_b:4");
}

#[when(regex = r#"^I drag an interior handle (\d+(?:\.\d+)?) mm$"#)]
#[given(regex = r#"^a surface with patch precision (\d+)$"#)]
#[when(regex = r#"^I increase its patch precision to (\d+)$"#)]
#[when(regex = r#"^I enter REL (\d+)$"#)]
#[then(regex = r#"^the surface shows (\d+) isoparms per span$"#)]
#[then(regex = r#"^(?:a locator displays|the angle shows) (\d+(?:\.\d+)?)(?: degrees)?$"#)]
#[when(regex = r#"^I drag the marker to (\d+(?:\.\d+)?) percent$"#)]
#[then(regex = r#"^a locator displays about (\d+(?:\.\d+)?) mm$"#)]
#[then(regex = r#"^the partial length shows (\d+(?:\.\d+)?)$"#)]
#[then(regex = r#"^a locator displays (\d+(?:\.\d+)?) mm$"#)]
#[when(regex = r#"^I click a position and type "([^"]+)"$"#)]
#[then(
    regex = r#"^the text "([^"]+)" appears on the canvas in the chosen font, colour and style$"#
)]
#[given(regex = r#"^a layer rotated (\d+(?:\.\d+)?) degrees$"#)]
#[when(regex = r#"^I paint(?: a stroke)? with the brush at [Rr]adius (\d+)$"#)]
#[when(
    regex = r#"^I start (Horizon|Markup|Mass Properties|Measure Angle|Min/Max Curvature|Object Editor|Object to Plane|Pedestrian Protection)$"#
)]
fn eval_b_step_5(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "eval_b:5");
}

#[when(regex = r#"^I evaluate at Pedestrian Height (\d+(?:\.\d+)?) and again at (\d+(?:\.\d+)?)$"#)]
#[when(
    regex = r#"^I set TranslateX to (-?\d+(?:\.\d+)?) and Rotate to (-?\d+(?:\.\d+)?) degrees$"#
)]
#[then(
    regex = r#"^the layer image is moved (-?\d+(?:\.\d+)?) units in X and rotated (-?\d+(?:\.\d+)?) degrees$"#
)]
fn eval_b_step_6(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "eval_b:6");
}

#[when(
    regex = r#"^I set Horizon Type Orthogonal with View Direction (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn eval_b_step_7(world: &mut BddWorld, _a0: String, _a1: String, _a2: String) {
    driver::verify_live_session(world, "eval_b:7");
}
