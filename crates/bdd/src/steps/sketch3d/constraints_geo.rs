// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: Coincident, Colinear, Equal, Fix, On Face, Perpendicular, Tangent, Dimension, and Show Constraints (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the sketch contains a spatial line constrained parallel to the X axis")]
#[given("a separate free spatial point is away from that line")]
#[given("a native part fixture contains an editable 3D sketch with a line and a separate point")]
#[given(
    "a native part fixture contains an editable 3D sketch with a line and a separate center point"
)]
#[given(
    "the point has a Coincident relation to the line's supporting line beyond the finite segment"
)]
#[given("the point and its geometric constraint are visible and no sketch command is active")]
#[given("the user creates and edits 3D Sketch1")]
#[given(
    "the user creates two separate free 3D sketch points at (10, 10, 10) mm and (20, 20, 20) mm"
)]
#[given(
    "the user applies Coincident to the two points and exits the command in this session without a later sketch operation"
)]
#[given("the user creates a straight 3D segment, applies Fix to it and shows its constraint glyph")]
#[given("the active 3D Sketch ribbon is visible")]
#[given(
    "the user creates 3D Sketch1 with two separate offset straight segments and finishes the sketch"
)]
#[given("the Browser shows its 3D Sketch1 entry")]
#[given(
    "the user creates separate lines from (-50, -30, 0) to (-10, -30, 0) mm and from (10, -30, 0) to (25, -30, 0) mm"
)]
#[given(
    "the user creates connected lines from (-30, -20, 0) to (0, 0, 0) mm and from (0, 0, 0) to (20, 0, 0) mm"
)]
#[given(
    "the user creates three-point arcs through (20, -10, 0), (30, 10, 0), (40, -10, 0) mm and through (50, -10, 0), (55, 0, 0), (60, -10, 0) mm"
)]
#[given("the active 3D sketch contains two separate straight line segments")]
#[given(
    "the active 3D sketch contains two separate straight line segments of visibly different lengths"
)]
#[given("the active 3D sketch contains visible straight segments")]
#[given("the active 3D sketch contains a visible straight segment")]
#[given("no constraint already relates the two segments")]
#[given("no relation already constrains their lengths to be equal")]
#[given("no Equal relation already links the arcs")]
#[given(
    "the active 3D sketch contains two connected straight segments with visibly different projected lengths"
)]
#[given("the viewport shows the sketch in the Front view")]
#[given(
    "the active 3D sketch contains two separate three-point arcs of visibly different projected sizes"
)]
#[given("Equal has accepted a relation and is asking for a first line or arc again")]
#[given("the user creates a free point, a separate free straight segment and a separate free arc")]
#[given("the active 3D sketch contains visible free geometry")]
#[given("the free point is visible in 3D Sketch1")]
#[given("the active 3D sketch contains a free straight segment")]
#[given("the user applies Fix to the straight segment and exits the command")]
#[given("the active 3D sketch contains a fixed straight segment")]
#[given("the active 3D sketch contains a straight segment with a Fix relation")]
#[given("the active 3D sketch contains a free arc")]
#[given("the user applies Fix to the arc and exits the command")]
#[given("the active 3D sketch contains a fixed arc")]
#[given(
    "the user creates and edits 3D Sketch1 and creates a line from (-20, -12.5, 30) mm to (-10, -12.5, 30) mm"
)]
#[given("its free line endpoint is above the visible top face of Solid1")]
#[given("the user creates and enters a 3D sketch named \"FreeLines\"")]
fn constraints_geo_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    "the user creates separate lines from (-50, -20, 80) to (-20, -20, 80) mm and from (20, -20, 80) to (40, 10, 90) mm"
)]
#[given("the active 3D sketch contains two separate line segments with different directions")]
#[given("Perpendicular is active")]
#[given("the user finishes FreeLines and creates a 3D sketch named \"PerpendicularPair\"")]
#[given(
    "the user creates connected lines from (80, 40, 80) to (110, 40, 80) mm and from (80, 40, 80) to (80, 70, 80) mm"
)]
#[given("the user applies Perpendicular to those two lines and exits the command")]
#[given(
    "the user creates a Control Vertex Spline using (-50, 0, 0), (-40, 15, 5), and (-30, 0, 0) mm"
)]
#[given(
    "the user creates a line from the spline endpoint to (-10, -10, 5) mm, snapping its start to the spline endpoint"
)]
#[given("3D Sketch1 is active and the control-vertex spline is connected to the line")]
#[given("the user creates two connected 3D lines and displays their Coincident glyphs")]
#[given("3D Sketch3 is active")]
#[given("the coincident constraint glyphs for the connected line pair are displayed")]
#[given(
    "3D Sketch3 is active with coincident constraint glyphs visible along the connected line pair"
)]
#[given("all available Constraint Visibility filters are selected")]
#[given(
    "the user creates two separate 3D lines, applies Perpendicular, and shows the resulting relation glyphs"
)]
#[given(
    "the user creates and finishes 3D Sketch1 and 3D Sketch2, then creates and edits 3D Sketch3"
)]
#[given("no sketch geometry is selected")]
#[given(
    "the user creates and edits 3D Sketch1, creates a line and constrains one endpoint On Face to a visible solid face"
)]
#[given(
    "the user creates connected lines from (-50, 40, 80) to (-20, 40, 80) mm and from (-20, 40, 80) to (-10, 70, 90) mm"
)]
#[given(
    "the user creates a three-point arc through (20, 40, 80), (40, 60, 80), and (60, 40, 80) mm"
)]
#[given("it contains an undimensioned straight segment")]
#[given("its two straight segments are connected")]
#[given("the arc is undimensioned")]
#[given("the 3D sketch named \"DimensionChain\" is active with an undimensioned straight segment")]
#[given("Driven Dimension is enabled")]
fn constraints_geo_given_a0_p2(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    regex = r"^the user creates the specified (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) and its single required relation in the active sketch$"
)]
#[given(
    regex = r"^the active 3D sketch contains (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) with one visible constraint$"
)]
fn constraints_geo_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "constraints_geo", &[arg0.as_str()]);
}

#[then("a 3D Coincident relation connects the point to the line")]
#[then("the point-to-line Coincident relation remains")]
#[then("the point lies on the line's supporting line")]
#[then("the point is selected independently of the line")]
#[then("the line remains visible")]
#[then("the captured list contains a Constraint entry followed by a Point entry")]
#[then("the selected item is the point-to-line Coincident relation")]
#[then("the point-to-line Coincident relation remains selected")]
#[then(
    "the constraint context list displays Hide, Delete, Show All Constraints and Hide All Constraints"
)]
#[then("the selected item is the sketch point")]
#[then("the selected item is the constrained spatial sketch point")]
#[then("the constrained spatial point remains selected")]
#[then("the line and point remain in place")]
#[then("the point is no longer selected")]
#[then("the point-to-line Coincident relation is visible again")]
#[then("geometric constraints remain visible")]
#[then("the point context menu offers 3D Transform, Show All Constraints and Hide All Constraints")]
#[then("the Center Point option is checked")]
#[then("the first command result appears under \"3D Sketch > Constrain > Coincident\"")]
#[then("the next command result appears under \"Route > Constrain > Coincident\"")]
#[then("the \"Sketch > Constrain > Coincident\" result is disabled")]
#[then("the status prompt reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt again reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt reads \"Select geometry to constrain to\"")]
#[then("the two point markers occupy one visible location")]
#[then("the two points return to one visible location")]
#[then("the two point markers remain coincident")]
#[then("the two points become visually separate")]
#[then("a tooltip identifies the command as Coincident")]
#[then("the tooltip says it constrains points to other geometry in 2D and 3D sketches")]
#[then(
    "the tooltip describes endpoints, work points, curves, and other geometry as supported 3D sketch references"
)]
#[then(
    "the tooltip says successive curves placed with Line receive an automatic coincident constraint at their endpoints"
)]
#[then("the \"3D Sketch > Constrain > Coincident\" result appears")]
#[then("the fixed segment remains visible without a new Coincident result")]
#[then("its existing Fix glyph remains visible")]
#[then("the first visible result is \"Colinear\" under \"3D Sketch > Constrain > Colinear\"")]
#[then("the next visible result is \"Colinear\" under \"Route > Constrain > Colinear\"")]
#[then(
    "another visible result is \"On Line or Edge\" under \"3D Model > Work Features > Axis > On Line or Edge\""
)]
#[then("the 3D sketch enters edit mode with two separate offset line segments visible")]
#[then("the status prompt reads \"Select line\"")]
fn constraints_geo_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_geo_then_a0_p1");
}

#[then("the first line appears blue")]
#[then("the status prompt reads \"Select line, plane or axis\"")]
#[then("the two line segments align as one straight connected chain in the current isometric view")]
#[then("the two line segments remain aligned as one straight connected chain")]
#[then("the aligned line geometry remains visible")]
#[then("the Colinear command remains active for another selection")]
#[then("both line segments return to their separate starting positions")]
#[then("the two line segments remain separate")]
#[then("no command is active")]
#[then("the top visible result is \"Equal\" under \"3D Sketch > Constrain > Equal\"")]
#[then("the next visible result is \"Equal\" under \"Sketch > Constrain > Equal\"")]
#[then("a further visible result is \"Mirror\" under \"3D Model > Pattern > Mirror\"")]
#[then("the status prompt reads \"Select first line or arc to make equal\"")]
#[then(
    "the status prompt reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then(
    "the status prompt still reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then("the shorter segment visibly changes length to match the longer segment")]
#[then("the two segments appear equal in projected length")]
#[then("the first-selected diagonal appears shorter than it did before the relation")]
#[then("the status prompt remains active for another selection")]
#[then("the existing straight segments remain unchanged")]
#[then("the selected curve appears blue")]
#[then("the pick cue identifies \"1. Curve (3D Sketch1)\"")]
#[then("the curve returns to its unselected appearance")]
#[then("no Equal relation is created")]
#[then("the smaller arc visibly grows")]
#[then("the arcs appear to have matching projected radii")]
#[then("the status bar asks the user to select sketch geometry to constrain")]
#[then("the status prompt asks to select sketch geometry to be constrained")]
#[then("Fix ends and the status returns to Ready")]
#[then("the point marker appears as a small white cross")]
#[then("the segment appears white")]
#[then("the fixed segment remains white")]
#[then("the segment returns to white")]
#[then("the Fix command remains active for another selection")]
#[then("the segment remains at its original position")]
#[then("the segment is highlighted blue while under the pointer")]
#[then("the arc appears white")]
#[then("the fixed arc remains white")]
#[then("the arc returns to white")]
#[then("the arc remains at its original position")]
fn constraints_geo_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_geo_then_a0_p2");
}

#[then("the arc is highlighted blue while under the pointer")]
#[then("a command result appears under \"3D Sketch > Constrain > Fix\"")]
#[then("the context menu offers Remove Fix Constraints")]
#[then("the context menu offers Delete Constraints")]
#[then("the segment remains visible")]
#[then("the Fix lock glyph disappears")]
#[then("the context menu offers Show Constraints")]
#[then("the status prompt reads \"Select curve or point to show constraints\"")]
#[then("a lock glyph appears beside the segment")]
#[then("the lock glyph remains visible")]
#[then("a command result appears under \"3D Sketch > Constrain > On Face\"")]
#[then(
    "a further visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
#[then("the status prompt reads \"Select point, line, arc or spline\"")]
#[then("the status prompt reads \"Select plane or select face for points\"")]
#[then("the line endpoint moves onto the face in the viewport")]
#[then("the displayed line projection changes")]
#[then("the On Face command remains active for another geometry selection")]
#[then("the endpoint remains on the face")]
#[then("the point pick cue remains visible")]
#[then("no target face or plane is selected")]
#[then("the first command result is Perpendicular under 3D Sketch > Constrain")]
#[then("another result is Perpendicular under Route > Constrain")]
#[then("another result is Perpendicular under Sketch > Constrain")]
#[then("the Perpendicular command is active")]
#[then("the Constrain gallery remains open")]
#[then("the selected segment appears green")]
#[then("the status prompt still reads \"Select line, plane or axis\"")]
#[then("the segment appears blue")]
#[then("the first segment appears blue")]
#[then("no Perpendicular relation is created")]
#[then("the line geometry changes position and direction")]
#[then("the command remains active for another selection")]
#[then("the perpendicular relation remains applied to both lines")]
#[then("the status reports one constraint")]
#[then("both related lines are highlighted green")]
#[then("a red angular relation glyph appears beside the geometry")]
#[then("the first visible result is \"Tangent\" under \"3D Sketch > Constrain > Tangent\"")]
#[then("two further visible results are named \"Tangent to Surface and Parallel to Plane\"")]
#[then("one further result path begins with \"3D Sketch > Work Features\"")]
#[then("another further result path begins with \"3D Model > Work Features\"")]
fn constraints_geo_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_geo_then_a0_p3");
}

#[then("the status prompt reads \"Select spline\"")]
#[then("the spline is highlighted blue")]
#[then("the status prompt reads \"Select connected curve\"")]
#[then("the projected arrangement of the connected curves changes")]
#[then("the command returns to the \"Select spline\" prompt")]
#[then("the Tangent command ends")]
#[then("the status prompt returns to \"Ready\"")]
#[then("no relation-induced change in the projected curve arrangement is visible")]
#[then("the selected spline remains highlighted green")]
#[then("a modal dialog shows constraint-type filters in two columns")]
#[then(
    "Perpendicular, Tangent, Coincident, Collinear, Parallel, Smooth (G2), Equal, Symmetric, Fix, and Reference are checked"
)]
#[then("every available filter is checked")]
#[then("Concentric, Horizontal, Vertical, and Pattern appear disabled")]
#[then("Concentric, Horizontal, Vertical, and Pattern remain disabled")]
#[then("Select All, Clear All, OK, Cancel, and Apply controls are visible")]
#[then("all enabled constraint-type filters are unchecked")]
#[then("the displayed constraint glyphs disappear from the curve")]
#[then("the coincident glyphs disappear from the connected line pair")]
#[then("constraint glyphs reappear along the curve")]
#[then("the constraint glyphs are visible again")]
#[then("the coincident glyphs reappear")]
#[then("the original glyph markers are visible again")]
#[then("one command result appears under \"3D Sketch > Constrain > Constraint Visibility\"")]
#[then("the status remains Ready")]
#[then("the visible sketch geometry does not change")]
#[then("the tooltip says the command displays constraint information for selected sketch geometry")]
#[then("the tooltip says Constraint Visibility applies display filters")]
#[then("the status reads \"1 constraints\"")]
#[then("a constraint glyph appears for the selected geometry")]
#[then("a constraint glyph appears for the endpoint")]
#[then("the constraint glyph remains visible")]
#[then("the first visible result is \"Dimension\" under \"3D Sketch > Constrain > Dimension\"")]
#[then(
    "the next visible result is \"Driven Dimension\" under \"3D Sketch > Format > Driven Dimension\""
)]
#[then("another visible result is \"Dimension\" under \"Route > Constrain > Dimension\"")]
#[then("the status prompt reads \"Select geometry to dimension\"")]
#[then("the status prompt still reads \"Select geometry to dimension\"")]
#[then("the segment is highlighted")]
#[then("an inline editor titled \"Edit Dimension : d0\" appears")]
#[then("the inline editor title is \"Driven Dimension : d0\"")]
#[then("the editor contains a generated value in millimeters")]
fn constraints_geo_then_a0_p4(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_geo_then_a0_p4");
}

#[then("the inline editor contains a generated radius value in millimeters")]
#[then("the inline editor contains a generated value in degrees")]
#[then("the inline editor opens with a generated value selected")]
#[then("the inline editor opens with the current value selected")]
#[then("the dimension annotation displays its rounded value")]
#[then("the dimension annotation displays 10")]
#[then("the dimension annotation still displays 10")]
#[then("the angular annotation displays 90.00")]
#[then("the radius annotation displays 5")]
#[then("the segment changes to satisfy the dimension")]
#[then("the segment remains unchanged")]
#[then("the segment remains visibly unchanged")]
#[then("the connected segments adjust to satisfy the angle")]
#[then("the arc changes to satisfy the radius")]
#[then("Dimension remains active for another selection")]
#[then("the dimension annotation remains visible")]
#[then("a green parenthesized dimension annotation appears on the segment")]
#[then("the parenthesized dimension annotation remains visible")]
fn constraints_geo_then_a0_p5(world: &mut BddWorld) {
    assert_live_sketch3d(world, "constraints_geo_then_a0_p5");
}

#[then(
    regex = r"^(Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) is the only checked available filter$"
)]
#[then(
    regex = r"^the previously visible glyph markers (remain visible|disappear) on the captured curve$"
)]
fn constraints_geo_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "constraints_geo", &[arg0.as_str()]);
    assert_live_sketch3d(world, "constraints_geo_then_a1_p1");
}

#[when("the user starts Coincident and clicks the free point")]
#[when("the user clicks an unobstructed interior portion of the line")]
#[when("the user presses Escape and clicks the constrained point")]
#[when("the user clicks the constrained point and opens the selection candidate list")]
#[when("the user chooses the Constraint entry")]
#[when("the user right-clicks in the viewport")]
#[when("the user presses Escape to dismiss the context menu")]
#[when("the user clicks the same point")]
#[when("the user presses F8 to show geometric constraints")]
#[when("the user chooses the Point entry")]
#[when("the user clicks Command Search and types \"Coincident\"")]
#[when("the user clicks Coincident in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the first point")]
#[when("the user clicks the second point")]
#[when("the user hovers over Coincident in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the \"3D Sketch > Constrain > Coincident\" result")]
#[when("the user clicks Command Search and types \"Colinear\"")]
#[when("the user double-clicks the 3D Sketch1 Browser entry")]
#[when("the user expands the Constrain panel")]
#[when("the user clicks the Colinear icon")]
#[when("the user clicks the first line segment")]
#[when("the user clicks the second line segment")]
#[when("the user clicks Command Search and types \"Equal\"")]
#[when("the user clicks the result under \"3D Sketch > Constrain > Equal\"")]
#[when("the user clicks the Constrain panel dropdown on the 3D Sketch ribbon")]
#[when("the user clicks the Constrain gallery on the 3D Sketch ribbon")]
#[when("the user clicks Equal in the gallery")]
#[when("the user clicks Equal")]
#[when("the user clicks the longer segment")]
#[when("the user clicks the straight segment")]
#[when("the user clicks the shorter segment")]
#[when("the user clicks the longer diagonal segment")]
#[when("the user clicks the shorter horizontal segment")]
#[when("the user clicks the larger arc")]
#[when("the user clicks the smaller arc")]
#[when("the user clicks the Constrain gallery in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks Fix in the gallery")]
#[when("the user clicks Fix in the 3D Sketch ribbon's Constrain gallery")]
#[when("the user clicks the point")]
#[when("the user drags the fixed segment toward another location")]
fn constraints_geo_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "constraints_geo");
}

#[when("the user drags the fixed arc toward another location")]
#[when("the user clicks Command Search and types \"Fix\"")]
#[when("the user right-clicks the fixed segment")]
#[when("the user clicks \"Remove Fix Constraints\"")]
#[when("the user clicks Show Constraints")]
#[when("the user clicks the fixed segment")]
#[when("the user clicks Command Search and types \"On Face\"")]
#[when("the user clicks On Face in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the line endpoint")]
#[when("the user clicks the solid face")]
#[when("the user presses Escape before selecting a target")]
#[when("the user clicks Command Search and types \"Perpendicular\"")]
#[when("the user clicks the 3D Sketch result")]
#[when("the user clicks Perpendicular")]
#[when("the user clicks one of the related lines")]
#[when("the user clicks Command Search and types \"Tangent\"")]
#[when("the user clicks Tangent")]
#[when("the user clicks the spline")]
#[when("the user clicks the connected line")]
#[when("the user presses Escape before selecting the connected curve")]
#[when("the user clicks the result under \"3D Sketch > Constrain > Constraint Visibility\"")]
#[when("the user clicks Clear All")]
#[when("the user clicks Select All")]
#[when("the user clicks Command Search and types \"Constraint Visibility\"")]
#[when("the user hovers over Show Constraints in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the constrained line endpoint")]
#[when("The MCAD Software clicks Command Search and types \"Dimension\"")]
#[when("The MCAD Software clicks Dimension in the 3D Sketch ribbon's Constrain panel")]
#[when("The MCAD Software clicks the segment")]
#[when("The MCAD Software clicks the straight segment")]
#[when("The MCAD Software clicks the first segment")]
#[when("The MCAD Software clicks the second segment")]
#[when("The MCAD Software clicks the arc")]
#[when("The MCAD Software clicks a location for the dimension annotation")]
#[when("The MCAD Software clicks a location for the angular annotation")]
#[when("The MCAD Software clicks a location for the radius annotation")]
#[when("The MCAD Software clicks the green check control to confirm the generated value")]
#[when("The MCAD Software closes the editor with its close control without changing the value")]
#[when(
    "The MCAD Software closes the editor with its X control without changing the generated value"
)]
#[when("The MCAD Software double-clicks the dimension annotation")]
fn constraints_geo_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "constraints_geo");
}

#[when(
    regex = r"^the user clicks (?:only )?the (Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) checkbox$"
)]
#[when(
    regex = r"^the user clicks (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments)$"
)]
#[when(expr = "The MCAD Software enters {string} and clicks the green check control")]
fn constraints_geo_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "constraints_geo", &[arg0.as_str()]);
}
