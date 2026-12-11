// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing step bindings (`eval_a`, #4304).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Align is active with Continuity G2 Curvature")]
#[when("I select the shared edge of P2 and then the shared edge of P1")]
#[then("P2's first three CV rows move so the shared edge is curvature continuous")]
#[then("P1 is unchanged")]
#[given("an align preview at G1 Tangent with Lock Position Row enabled")]
#[when("I change Continuity to G2 Curvature")]
#[then("the edge CV row of the aligned surface does not move")]
#[given("Align is active with Alignment Type Project and the view vector")]
#[when("I select a free curve end and then a surface")]
#[then("a curve-on-surface is created by projection and the curve aligns to it")]
#[given("an align preview at G2 between P2 and P1")]
#[when("I set Continuity to G3 Curvature")]
#[then("the continuity evaluation reports matching curvature rate across the edge")]
#[given("a trimmed surface edge")]
#[when("I pick it as the edge to modify")]
#[given("two surfaces 2 mm apart at their shared boundary")]
#[when("I align G0 with Position Influence 1.0")]
#[then("both boundaries move about 1 mm to meet")]
#[given("Curvature evaluation is active with Curvature Type Gaussian")]
#[when("I enter a curvature value and select the surface")]
#[then("curves-on-surface are created along lines of that constant Gaussian curvature")]
#[given("a sphere of radius 10 mm")]
#[when("I evaluate Gaussian curvature")]
#[then("it reads 0.01 per square millimetre everywhere")]
#[when("I enable zebra diagnostic shading on P1 and P2")]
#[then("stripes are displayed on both patches in the viewport")]
#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
#[then("each surface point is coloured by its curvature value within that range")]
#[then("a legend maps colours to curvature values")]
#[given("a surface with flipped normals")]
#[when("I shade by Orientation")]
#[then("its visible side is red")]
#[given("Extend is active with Extend Type Extrapolate and Merge off")]
#[when("I select P1's free edge and drag the extension to 10 mm")]
#[then("a separate extension surface is created that is curvature continuous with P1")]
#[given("Extend is active with Extend Type Linear and Merge on")]
#[when("I extend P1's free edge by 10 mm")]
#[then("P1 becomes one surface with a multi-knot at the old edge")]
fn eval_a_step_1(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:1");
}

#[given("Extend By is Distance")]
#[then("Percentage is disabled")]
#[given("Rebuild Surface is active with Rebuild Type Rebuild")]
#[when("I set degree 5 x 5 with 2 x 2 spans and confirm")]
#[then("the result is degree 5 x 5 with 2 x 2 spans")]
#[then("its maximum deviation from the original is reported")]
#[given("Rebuild Surface with Rebuild Type Non-rational")]
#[when("I rebuild the rational patch")]
#[then("all control point weights equal 1")]
#[given("Reduce Spans with Tolerance 0.01")]
#[when("I rebuild a surface")]
#[then("a Max Deviation value of at most 0.01 mm is shown")]
#[given("Smooth is active with Fixed Edges on and Check Deviation on")]
#[when("I apply three smoothing steps")]
#[then("boundary CVs do not move")]
#[then("the displayed maximum deviation updates after each step")]
#[given("three smoothing steps were applied")]
#[when("I set Undo to 0.5")]
#[then("the result is midway between the original and the smoothed shape")]
#[given("a surface with Fixed Edges on")]
#[when("I apply smoothing with Smoothing Factor 0.5")]
#[then("the boundary CVs have not moved")]
#[given("a blend curve attached to a surface edge at G1")]
#[when("I set the constraint continuity to G3")]
#[then("the curve's continuity evaluation at the attachment reports G3")]
#[given("a degree 5 blend curve attached at both ends with G2")]
#[when("I set both ends to G3")]
#[given("a blend point attached to a straight line")]
#[when("I set it to G2")]
#[then("the request is refused and the point stays G1")]
#[given("a blend curve with a G2 constraint")]
#[when("I switch the constraint to parametric curvature")]
#[then("the curve shape near the point changes while G2 continuity is still reported")]
#[given("a blend point with G1 continuity")]
#[when("I open the curvature type control")]
#[then("it is greyed")]
#[given("a blend point attached to an edge")]
#[given("a blend point attached G2 to a curve")]
#[when(regex = r#"^I detach (?:the constraint|it)$"#)]
#[then("moving the edge no longer moves the blend point")]
fn eval_a_step_2(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:2");
}

#[then("it is free G0 at the same position")]
#[given("a blend curve with an interior blend point")]
#[when("I set the point's direction type to a fixed direction")]
#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
#[given("a free blend point")]
#[when("I set Directed and press X")]
#[then("the tangent at that point is parallel to world X")]
#[when("I change the point's interpolation type")]
#[then("the curve's direction through the point follows the new interpolation rule")]
#[when("I set interpolation to Geometry")]
#[then("the request is refused")]
#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
#[then("editing that point now drives the other curve's point")]
#[then("both curves are geometrically unchanged and B now drives the point")]
#[given("two separated curves are present")]
#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
#[then("a blend curve connects both ends with curvature continuity")]
#[given("side 1 is a free 3D curve")]
#[then("Surface Flow is unavailable for side 1")]
#[given(
    "a Class-A surface tool that accepts boundaries is active in the dockable Properties panel"
)]
#[when("I select a free curve as one boundary and a surface edge as another")]
#[then("the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature")]
#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
#[then("G3 Curvature is offered only by tools that support it")]
#[given("a two-sided blend between two surface edges is being previewed")]
#[given(
    "a surface tool result is previewed with Edge Continuity Badges enabled in Live Diagnostics"
)]
#[when("the requested continuity is achieved on a boundary")]
#[then("that boundary displays locators indicating the achieved level")]
#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
#[given("a surface feature was created from boundary curves")]
#[when("I modify a boundary curve or its driving sketch dimension")]
#[then("the surface feature rebuilds in dependency order to follow the modified boundary")]
#[then(
    "if the boundaries no longer meet the build criteria the surface feature is marked as failed to build rather than deleted"
)]
#[given("a Surface Fillet feature built between two surfaces")]
#[when("I move one input so that the sets no longer intersect")]
#[then("the Surface Fillet keeps its last valid shape drawn dotted")]
#[when("I move the input back")]
fn eval_a_step_3(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:3");
}

#[then("the Surface Fillet rebuilds and the failed state clears")]
#[given("Explicit Control is off in Class-A Structure")]
#[when("I build a blend surface with G2 continuity on both sides")]
#[then("the continuity check reports G2 failures with their numeric deviation")]
#[given("a blend whose G2 check fails at some stations")]
#[then("each failing station shows a hollow triangle with its percentage deviation")]
#[then("each passing station shows a filled circle")]
#[given("a part document is open with no pre-selected geometry")]
#[when("I start any Class-A surface or curve tool that requires input picks")]
#[then("its dockable Properties panel opens with focus on the first required Selector Slot")]
#[then("OK and Apply and create new are disabled until all required Selector Slots are populated")]
#[then("no Demo Defaults mode or synthetic geometry dimensions are shown")]
#[given("a committed Class-A surface feature in the Model Browser")]
#[when("I double-click the feature row or choose Edit Feature from its context menu")]
#[then(
    "the dockable Properties panel reopens seeded with the stored input references, Class-A options and parameter expressions"
)]
#[then("clicking Cancel restores the prior committed state unchanged")]
#[given("a procedural surface feature driven by upstream curves")]
#[when("I pull an interior CV 1.5 mm along the surface normal using Edit CVs")]
#[then(
    "a parametric CV Sculpt feature is appended in the Model Browser without breaking upstream associativity"
)]
#[when("I modify an upstream driving curve")]
#[then("the procedural surface rebuilds and CV Sculpt reapplies the 1.5 mm local normal offset")]
#[given("the diagnostic-colour plug-in is loaded and a surface has a diagnostic colour")]
#[given("three surfaces where two share a red diagnostic colour and one is blue")]
#[when(
    regex = r#"^I assign (?:the diagnostic colour as its shader|diagnostic colours as shaders)$"#
)]
#[then("the surface's hardware shader uses its diagnostic colour")]
#[then("two shaders are created and the two red surfaces share one")]
#[given("a scene containing a surface with a multi-knot and a zero-length edge")]
#[when("I run Check Model on all objects")]
#[then("the report lists both problems and identifies the affected surface")]
#[when("I start Check Model")]
#[when("I click Check")]
#[then("clicking the row selects the surface and marks the edge location")]
#[given("an interior panel with a sharp convex edge")]
#[then("the region around the sharp edge is marked as non-compliant")]
#[when("I start Contact Analysis")]
#[then("the fillet region shows red where the sphere can reach it")]
#[when("I select the surface and then the mesh")]
#[then("a Ramp Distance not greater than Acceptable Distance is refused")]
#[given(
    "a coloured surface extending beyond the reference set by more than twice the Ramp Distance"
)]
#[when("I build the deviation map")]
fn eval_a_step_4(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:4");
}

#[then("those samples are drawn grey with hatching and a legend with band limits in mm is shown")]
#[when("I select P1 and P2")]
#[then("five highlight curves-on-surface are created on both patches")]
#[then("they show a visible kink where they cross the tangent-discontinuous edge")]
#[given("Visual is on")]
#[then("Display Tolerance is disabled")]
#[when("I add an angular deviation locator on their shared edge")]
#[when("I start Angular Deviation")]
#[given("a surface")]
#[given("an annotation anchored on a surface")]
#[when("I move the surface")]
#[then("the leader start moves with it")]
#[when("I add a closest-point locator between them")]
#[when("I start Closest Point")]
#[given("the centre of a circle as source")]
#[when("I measure the closest point to the circle")]
#[then("the label is marked with an asterisk")]
#[given("two nearly coincident curves")]
#[when("I add a deviation locator")]
#[then("a locator displays the distance between the curves at the chosen location")]
#[when("I pick a point on the curve then the surface")]
#[given("a shaded model")]
#[when("I hover between two surface points with Dynamic Measurement")]
#[then("the distance between them is shown live and nothing is added to the scene")]
#[given("an anchored measurement between two surface points")]
#[when("I tumble the camera")]
#[then("the measurement remains with the same value")]
#[when("I add a gap check between them")]
#[given("a point cloud of a scanned panel")]
#[when("I convert it to a mesh")]
#[then("a triangulated mesh through the cloud points is created")]
#[when("I start Cloud to Mesh")]
#[when("I click Estimate Tolerances")]
#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
#[when("I combine them")]
#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
#[when("I start Combine Curves")]
#[given("a planar curve in the XY plane and a curved target surface")]
#[when("I map world X to U and world Y to V by arc length over the curve's bounding box")]
#[then("a curve-on-surface reproduces the curve's layout across the target surface")]
fn eval_a_step_5(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:5");
}

#[when("I start Geometry Mapping")]
#[when("I map it onto a surface")]
#[given("the visual-programming environment is installed")]
#[when("I open it from the tool and run a script that creates a curve")]
#[then("the curve appears in the scene")]
#[given("no visual-programming runtime is installed")]
#[then("Send is disabled and Status is Disconnected")]
#[given("a saved script that offsets a picked curve")]
#[when("I run it in the player with a curve selected")]
#[then("the offset curve is created in the scene")]
#[when("I start Dynamo Player")]
#[given("a script input expecting a curve")]
#[when("I pick a surface for it")]
#[then("the pick is rejected")]
#[given("a surface without a comment")]
#[then("the comment is stored with the surface and can be displayed next to it")]
#[given("an object with a comment")]
#[when("I edit the comment to empty text and confirm")]
#[then("the object has no comment attribute")]
#[given("a source curve, a reference curve and a target curve")]
#[when("I apply the feature modifier")]
#[then("a copy of the source is created and deformed by the reference-to-target difference")]
#[when("I start Feature Modifier")]
#[given("a source feature, a reference surface and three target surfaces")]
#[when("I update with Multiple Outputs on")]
#[then("three deformed copies are created")]
fn eval_a_step_6(world: &mut BddWorld) {
    driver::verify_live_session(world, "eval_a:6");
}

#[then(regex = r#"^the pick is refused with the prompt "([^"]+)"$"#)]
#[then(regex = r#"^the curve becomes degree (\d+)$"#)]
#[when(regex = r#"^I set both sides to G([23]) Curvature$"#)]
#[then(regex = r#"^the cross-direction degree (?:reported for|of) the result is at least (\d+)$"#)]
#[when(regex = r#"^I turn Explicit Control on and set degree (\d+)$"#)]
#[then(regex = r#"^the result is built with degree (\d+)$"#)]
#[when(
    regex = r#"^I enter "([^"]+)" into a dimensional field of a Class-A tool's Properties panel and click OK$"#
)]
#[then(regex = r#"^the feature recomputes automatically with ([0-9.]+) mm$"#)]
#[then(regex = r#"^the results list shows a Short Edge row with value ([0-9.]+)$"#)]
#[given(regex = r#"^an interior panel with a ([0-9.]+) mm concave fillet$"#)]
#[then(regex = r#"^regions within ([0-9.]+) mm are shown as acceptable$"#)]
#[then(regex = r#"^regions beyond ([0-9.]+) mm are shown in the saturated end colour$"#)]
#[given(regex = r#"^Highlights is active with (\d+) lights$"#)]
#[given(regex = r#"^two (?:patches|surfaces) meeting at (?:a )?([0-9.]+) degrees?(?: crease)?$"#)]
#[then(regex = r#"^the locator reports about ([0-9.]+) degrees$"#)]
#[then(regex = r#"^the samples are flagged red against the ([0-9.]+) degree threshold$"#)]
#[when(regex = r#"^I annotate a point on it with "([^"]+)"$"#)]
#[then(regex = r#"^a label reading "([^"]+)" is shown with a leader to the point$"#)]
#[given(regex = r#"^a construction point ([0-9.]+) mm above a plane surface$"#)]
#[then(regex = r#"^a locator displays ([0-9.]+) mm and marks the foot point on the surface$"#)]
#[given(regex = r#"^a curve ([0-9.]+) mm above a surface$"#)]
#[then(regex = r#"^the deviation shows ([0-9.]+)$"#)]
#[given(regex = r#"^two edges ([0-9.]+) mm apart everywhere$"#)]
#[given(regex = r#"^a cloud with median spacing ([0-9.]+) mm$"#)]
#[then(regex = r#"^no curve is created and the prompt reads "([^"]+)"$"#)]
#[when(regex = r#"^I add the comment "([^"]+)"$"#)]
fn eval_a_step_7(world: &mut BddWorld, _a0: String) {
    driver::verify_live_session(world, "eval_a:7");
}

#[then(regex = r#"^its status reads "([^"]+)" with the reason "([^"]+)"$"#)]
#[given(
    regex = r#"^a named parameter "([A-Za-z0-9_]+) = ([^"]+)" in the part's Parameters table$"#
)]
#[then(
    regex = r#"^the feature evaluates with ([0-9.]+) mm and records "([^"]+)" in its dependency footprint$"#
)]
#[when(regex = r#"^I update "([^"]+)" to "([^"]+)"$"#)]
#[given(regex = r#"^a surface with a ([0-9.]+) mm edge and Short Edges on at ([0-9.]+)$"#)]
#[when(
    regex = r#"^I run contact analysis with a ([0-9.]+) mm sphere and a minimum radius of ([0-9.]+) mm$"#
)]
#[when(regex = r#"^I set Sphere Radius ([0-9.]+) and Radius ([0-9.]+)$"#)]
#[given(
    regex = r#"^Deviation Map is active with Acceptable Distance ([0-9.]+) mm and Ramp Distance ([0-9.]+) mm$"#
)]
#[given(regex = r#"^two panels separated by a ([0-9.]+) to ([0-9.]+) mm gap$"#)]
#[then(
    regex = r#"^a comb locator displays the gap along the edge with minimum about ([0-9.]+) mm and maximum about ([0-9.]+) mm$"#
)]
#[then(regex = r#"^the gap check shows min ([0-9.]+) and max ([0-9.]+)$"#)]
#[then(regex = r#"^Vertex Tolerance is ([0-9.]+) and Grouping Tolerance is ([0-9.]+)$"#)]
#[then(regex = r#"^only the part from x=([0-9.]+) to x=([0-9.]+) becomes a curve-on-surface$"#)]
fn eval_a_step_8(world: &mut BddWorld, _a0: String, _a1: String) {
    driver::verify_live_session(world, "eval_a:8");
}

#[given(
    regex = r#"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"#
)]
#[given(
    regex = r#"^a line from x=([\-0-9.]+) to x=([\-0-9.]+) and Map Min U ([0-9.]+), Max U ([0-9.]+)$"#
)]
fn eval_a_step_9(world: &mut BddWorld, _a0: String, _a1: String, _a2: String, _a3: String) {
    driver::verify_live_session(world, "eval_a:9");
}
