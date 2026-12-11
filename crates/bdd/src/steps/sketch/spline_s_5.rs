// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`spline_s_5`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user zooms to show the return-to-start profile and its apparent join")]
#[given("the user starts Coincident and selects the apparent join as the first element")]
#[given("Coincident requests a second curve or point")]
#[when("the user expand the recorded chooser")]
#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
#[then("Ready returns with no new constraint or visible shape change")]
#[given("the viewport is zoomed to show the small spline and both endpoints")]
#[when("the user invoke Coincident and select the two recorded separated endpoints in order")]
#[then("a pointed loop-shaped spline replaces the open bowed shape")]
#[then("the command requests a first selection again")]
#[when("the user open Region Properties and select the new spline boundary")]
#[when("the user click Calculate")]
#[then("area is 0.106 square millimeters and perimeter is 1.516 millimeters")]
#[then("centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters")]
#[given(
    "the user joins the spline endpoints, opens Region Properties, selects the resulting region and closes Region Properties"
)]
#[given("the confirmed spline region is retained after closing Region Properties")]
#[then("the open bowed spline returns with separated endpoints and 135 dimensions needed")]
#[then("the pointed joined profile returns with 133 dimensions needed")]
#[given("the control polygon is visible and no sketch command is active")]
#[given("the control polygon is visible with an interior vertex separated from the spline curve")]
#[given(
    "the control polygon is visible with a segment separated in the viewport from the spline curve"
)]
#[given("an interior control vertex is separately pickable")]
#[given("the spline curve is selected")]
#[given(
    "the user creates a Control Vertex Spline and a separate rectangle with geometric constraints"
)]
#[given("the user selects the spline interior control vertex")]
#[given("an interior spline control vertex is selected as a sketch point")]
#[given(
    "a native part fixture contains an editable 2D sketch with a control-vertex spline and a separate ellipse"
)]
#[given("the ellipse has a Horizontal constraint on its major axis")]
#[given(
    "geometric constraint glyphs and the spline polygon are visible and no sketch command is active"
)]
#[given("the ellipse Horizontal relation is selected")]
#[when("the user selects the spline curve and turns off Polygon Visibility from its context menu")]
#[when("the user turns on Polygon Visibility from the spline context menu")]
#[when("the user clicks the separated interior control vertex without a modifier")]
#[when(
    "the user selects that interior vertex and turns off Polygon Visibility from its context menu"
)]
#[when("the user clicks the former vertex location and right-clicks empty viewport space")]
#[when("the user right-clicks a separately pickable interior spline control vertex")]
#[then("the chooser closes and the entire spline is selected in blue")]
#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve is unselected"
)]
#[then(
    "the dotted polygon and interior control vertices are hidden while the spline remains visible"
)]
fn spline_s_step_33(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:33");
}

#[then("the polygon and interior vertices are hidden while the spline remains visible")]
#[then("the dotted polygon and its interior vertices reappear")]
#[then("its dotted control polygon and interior vertices remain visible")]
#[then("the interior vertex is selected in blue and the spline is in its unselected color")]
#[then("the control vertex is selected as a sketch point instead of the ellipse relation")]
#[then("the context menu shows Polygon Visibility checked")]
#[then("Insert Vertex and Convert to Interpolation are absent from the context menu")]
#[then("the generic sketch marking menu offers Create Line and Finish 2D Sketch")]
#[then("no spline or control vertex is visibly selected")]
#[then("the spline and rectangle remain in their original positions")]
#[then("both curves remain in place")]
#[then("the ellipse Horizontal relation is selected instead of the spline")]
#[then("the ellipse Horizontal relation is selected instead of the control vertex")]
#[then("the spline curve is selected instead of the ellipse relation")]
#[then("the spline context offers Polygon Visibility and Convert to Interpolation")]
#[then("the point marking menu offers Center Point and Finish 2D Sketch")]
#[then("the context list offers Polygon Visibility")]
#[given("Spline Interpolation is active")]
#[given("the user starts Spline Interpolation")]
#[when("the user starts Spline Interpolation")]
#[when("the user invokes Spline Interpolation")]
#[given("the user starts Spline Interpolation and clicks the first fit point at (0, 0) mm")]
#[given("the user starts Spline Interpolation and clicks fit points (0, 0) and (20, 10) mm")]
#[given("the user starts Spline Interpolation and clicks fit points (20, 0) and (30, 20) mm")]
#[given(
    "the user starts Spline Interpolation and clicks fit points (0, 0), (20, 10) and (40, 0) mm"
)]
#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0), (20, 10) and (40, 0) mm, presses Enter and then Escape"
)]
#[given(
    "the user starts Spline Interpolation, clicks fit points (0, 0) and (20, 10) mm, presses Enter and then Escape"
)]
#[given(
    "the user starts Spline Interpolation, clicks (0, 0) mm, presses Enter and cancels the minimum-point diagnostic"
)]
#[given("a two-point spline preview is displayed")]
#[given("Enter committed the three-point spline and Escape exited creation")]
#[given("three fit points have been supplied")]
#[given("the minimum-point failure has reset spline creation to its first point")]
#[when("the user clicks fit points (0, 0), (20, 10) and (40, 0) mm")]
#[when(
    "the user chooses Spline Interpolation and places fit points (0, 0), (20, 10) and (40, 0) mm"
)]
#[when("the user selects fit points (0, 0) and (20, 10) mm separately")]
#[when("the user selects fit points (0, 0), (20, 20), and (-20, 20) mm")]
#[when("inspects and dismisses the active context menu")]
#[when("clicks the initial fit-point location at (0, 0) mm")]
#[when("the user clicks the green check")]
#[when("the user double-clicks the fit-point location (40, 0) mm")]
fn spline_s_step_34(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:34");
}

#[when("the user presses Enter and Escape separately")]
#[when("the user presses Return then Escape")]
#[then("the curved spline remains through the visible fit-point markers")]
#[then("the accepted bowed curve remains with its middle fit point visible")]
#[then("Create Spline reports that at least two points were not defined")]
#[then("the first-point prompt returns without retaining that pending input")]
#[then("the pending preview disappears and Ready returns")]
#[then("the new spline disappears")]
#[then("the result disappears")]
#[then("the spline returns")]
#[then("the visible result returns")]
#[then("the curve is committed and the first-point prompt returns")]
#[then("the result is retained and creation requests another first point")]
#[then("the curved result is retained and the first-point prompt returns")]
#[then("the two-point result remains and the first-point prompt returns")]
#[then("a straight continuation is retained and the first-point prompt returns")]
#[then("the new curved spline remains and the first-point prompt repeats")]
#[then("Ready returns with the committed curve retained")]
#[then("Ready appears and the result remains")]
#[then("Ready appears with the continuation retained")]
#[then("a straight-looking preview and completion mini-toolbar appear")]
#[then("a loop-shaped preview appears while the next-point prompt remains")]
#[then("Ready appears with 68 dimensions needed")]
#[then("the curve remains beside the earlier two-point result")]
#[then("the result remains at Ready with 76 dimensions needed")]
#[given("the user measures the resulting curve and closes Measure")]
#[given("Measure has closed after the two-point result inspection")]
#[when("the user presses M and select its curve")]
#[then("Measure identifies Curve with Length 3.865 mm")]
#[then("no spline subtype or straightness classification is exposed")]
#[then("the panel closes and the result remains")]
#[when("the user right-clicks its side")]
#[when("the user reopens the side context menu")]
#[when("the user reopens its side context menu")]
#[then("Close Spline is available and unchecked")]
#[when("the user chooses Close Spline")]
#[given("the user chooses Close Spline from the curve context menu")]
#[given("the loop-shaped spline has Close Spline checked after its closure edit")]
#[then("the visible curve profile changes")]
#[then("the reshaped profile returns")]
fn spline_s_step_35(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:35");
}

#[then("Close Spline is checked")]
#[then("Close Spline remains checked")]
#[then("Close Spline remains checked in the parent menu")]
#[then("the menu closes with the reshaped result retained at Ready")]
#[then("76 dimensions needed remains displayed")]
#[when("the user presses Ctrl+Z and inspect its side context menu")]
#[then("the earlier rounded profile returns and Close Spline is unchecked")]
#[when("the user dismisses the menu and press Ctrl+Y")]
#[then("the menu closes with Ready and 76 dimensions needed displayed")]
#[when("the user opens its context menu and Fit Method")]
#[when("the user reopens its context menu and Fit Method")]
#[when("the user reopens the curve context menu and Fit Method")]
#[when("the user reopens Fit Method")]
#[when("the user inspects Fit Method again")]
#[given(
    "the user opens the curve context menu, chooses Standard from Fit Method, then reopens Fit Method"
)]
#[given("the user chooses Standard from the closed spline's Fit Method menu")]
#[when("the user chooses Standard from Fit Method")]
#[given("Standard is checked in the Fit Method submenu")]
#[then("Standard is checked in this fixture")]
#[then("Standard, a second fit method and Minimum Energy are offered in that order")]
#[given(
    "the user selects the second Fit Method option between Standard and Minimum Energy for the closed spline"
)]
#[when("the user chooses the second Fit Method option between Standard and Minimum Energy")]
#[given(
    "the user selects the second Fit Method option and then Minimum Energy on the closed spline"
)]
#[given(
    "the user selects the second Fit Method option, selects Minimum Energy, then undoes and redoes that change"
)]
#[when("the user opens Fit Method and choose Minimum Energy")]
#[then("the curve visibly reshapes and Ready returns")]
#[then("the menus close and the curve visibly reshapes")]
#[then("the menus close and the spline visibly reshapes")]
#[then("the second Fit Method option is checked and Standard is unchecked")]
#[then("the menus close with the changed curve retained")]
#[then("Minimum Energy is checked")]
#[given("Minimum Energy is checked after Redo")]
#[then("Standard and the second Fit Method option are unchecked")]
#[when("the user presses Ctrl+Z and inspect Fit Method")]
#[then("the second Fit Method option is checked and its earlier visible curve shape returns")]
#[when("the user dismisses the menus and press Ctrl+Y")]
#[then("Minimum Energy is checked and its visible curve shape returns")]
#[then("Standard is checked and the other two methods are unchecked")]
#[given("the user opens Move with Copy, Precise Input and Optimize for Single Selection unchecked")]
#[when(
    "the user clicks the middle fit point, clicks in its candidate area, chooses Base Point and clicks a canvas base"
)]
fn spline_s_step_36(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:36");
}

#[then("Move returns to geometry selection without changing the curve")]
#[when("the user clicks the middle fit point again and selects its Point candidate row")]
#[when(
    "the user chooses Base Point 251 screen pixels right and 240 pixels down from the original middle fit point"
)]
#[then("the status requests the Move end point")]
#[when("the user chooses a destination 60 screen pixels below that base")]
#[then("the middle fit point visibly moves down and the curve deepens")]
#[then("the deeper curve and its moved middle-point position return")]
#[then("both endpoints remain at their earlier locations")]
#[then("Ready returns with the deeper curve retained and 142 dimensions needed")]
#[given(
    "the user selects the middle fit point in Move, sets a free-canvas base 251 pixels right and 240 pixels down from the fit point, and accepts a target 60 pixels below that base in the current session"
)]
#[given("the deeper interpolation curve is retained after Move")]
#[then("the shallower curve and its earlier middle-point position return")]
#[when("the user drags from that endpoint 25 screen pixels right and 65 pixels down")]
#[when(
    "the user clicks a fit point 50 screen pixels left and 105 pixels down from the original endpoint and presses Enter"
)]
#[then("the next-point prompt appears")]
#[then("Ready shows 79 dimensions needed in this fixture")]
#[then("the curve context menu offers spline-specific controls")]
#[when("the user dismisses the menu and press F8")]
#[when("the user presses F9")]
#[then("constraint glyphs are visible")]
#[then("the constraint glyphs are hidden")]
#[then("the first-point prompt offers dragging off an existing endpoint for tangent connection")]
#[when("the user drags from its right endpoint 60 screen pixels right and 38 pixels up")]
#[when(
    "the user clicks a second point 50 screen pixels right and 62 pixels down from the original endpoint and presses Enter"
)]
#[when("the user dismisses the point chooser and presses F8")]
#[then(
    "constraint glyphs appear without establishing an identifiable tangent relation at the join"
)]
#[given(
    "the user projects the arc and interpolation spline from Sketch1 into Sketch2 and hides the source sketch"
)]
#[given(
    "the user creates a bridge between the projected arc near its left end and the projected spline near its upper end"
)]
#[when(
    "the user invokes Spline Interpolation and drags from the projected arc's right endpoint 57 screen pixels right and 77 pixels up"
)]
#[when(
    "the user clicks fit points respectively 107 pixels right and 127 pixels up, and 267 pixels right and 47 pixels up, from that endpoint"
)]
#[when("the user presses Escape and F8")]
#[when("the user presses Ctrl+Z again")]
#[then("Ready remains and constraint glyphs are displayed")]
#[then("the constraint glyphs disappear while the new spline remains visible")]
#[then("the new spline disappears while the projected fixture and bridge remain")]
#[then("the new spline returns")]
#[when("the user drags 60 screen pixels right and 55 pixels down from that endpoint")]
#[when(
    "the user places fit points 140 pixels right and 40 pixels up, then 310 pixels right and 20 pixels up from that endpoint"
)]
#[then("a new curve remains at the earlier endpoint screen location and Ready returns")]
#[then("a visible corner and differently directed handles remain at the join")]
fn spline_s_step_37(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:37");
}

#[given("the sketch is zoomed to show a 100 mm wide region")]
#[given("the three-point spline exists")]
#[given("the closed spline is present")]
#[given("the two-point interpolation curve is visible")]
#[given("the deeper three-point interpolation spline is visible")]
#[given("the native comparison spline is visible in the editable sketch")]
#[given("the closed Standard-fit spline is selected")]
#[given("the interpolation curve has Close Spline checked")]
#[given("the loop-shaped result offers unchecked Close Spline")]
#[given(
    "the sketch shows 77 dimensions needed and the lower endpoint of the sloping line is visible"
)]
#[given("the sloping line's upper endpoint meets a horizontal segment")]
#[given(
    "the reconstructed lower-side fit point is visible and the sketch shows 81 dimensions needed"
)]
#[given(
    "the reconstructed closed spline has a fit point on its lower side and the sketch shows 81 dimensions needed"
)]
#[given("no sketch command is active and the user activates a spline endpoint handle")]
#[given("the user activates an endpoint handle on the interpolation spline")]
#[given("the user activates a spline endpoint handle")]
#[given("the view separates part of the handle line from the spline curve and endpoint")]
#[given("no sketch command is active and the handle line and glyph are separately pickable")]
#[given("the spline handle line and rectangle dimension label are separately pickable")]
#[given("the handle line and rectangle dimension label are separately pickable")]
#[given("no sketch command is active and the handle line and spline body are separately pickable")]
#[given("the handle line and its Horizontal glyph are separately pickable")]
#[when("the user clicks the separated part of the handle line")]
#[then("the handle is the only selected object and the rest of the spline remains unselected")]
#[then("the handle remains selected and highlighted")]
#[then("the context list shows Activate Handle checked and offers Reset Handle")]
#[then("the marking menu shows Construction checked and offers Centerline")]
#[given("the user creates a separate rectangle with a visible Parallel constraint glyph")]
#[given("the user creates a separate dimensioned rectangle")]
#[given("the user activates a spline endpoint handle and creates a separate dimensioned rectangle")]
#[given("the user activates a spline endpoint handle and creates a separate constrained rectangle")]
#[given("no sketch command is active and the spline handle is the only selected object")]
#[when("the user clicks the rectangle dimension label without a modifier")]
#[when("the user right-clicks the rectangle dimension label")]
#[then("the dimension is the only selected object")]
#[then("the spline handle line disappears while the spline remains visible")]
#[then("the handle line is no longer displayed")]
#[when("the user clicks the former handle-line location away from the spline")]
#[then("the dimension marking controls offer Driven Dimension and Dimension Properties")]
#[given("the user activates an oblique endpoint handle and applies Horizontal to that handle")]
fn spline_s_step_38(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:38");
}

#[given("geometric constraint glyphs are shown and no sketch command is active")]
#[when("the user chooses Activate Handle from the middle-point context menu")]
#[given("the user activates the middle fit-point handle")]
#[given("the middle-point handle is activated")]
#[given("the user activates the middle-point handle and chooses Curvature")]
#[given("the user activates the middle-point handle and chooses Flat")]
#[given("the middle point has Activate Handle and Curvature checked")]
#[given("the middle point has Activate Handle and Flat checked")]
#[given("Flat is unchecked")]
#[then("Flat is unchecked")]
#[given("Curvature is unchecked and the curve has a visibly flattened middle region")]
#[then("the menu closes and a circular glyph appears near that point")]
#[then("the added glyph disappears")]
#[when("the user presses Ctrl+Y and reopen the middle-point context menu")]
#[then("Activate Handle is checked and Reset Handle is available")]
#[when("the user hides overlapping constraint glyphs and open the point context menu")]
#[when("the user hides the overlapping glyph and reopen the point menu")]
#[when("the user chooses Curvature")]
#[then("Activate Handle and Curvature are checked")]
#[when("the user chooses Flat from that point context menu")]
#[then("the curve becomes visibly flatter around the middle point")]
#[when("the user reopens the point menu")]
#[when("the user reopens the point context menu")]
#[then("Flat and Activate Handle are checked and Curvature is unchecked")]
#[when("the user dismisses the menu and press Ctrl+Z")]
#[then("the prior rounded profile returns")]
#[then("the rounded middle profile returns")]
#[then("the rounded profile returns")]
#[then("the flattened profile returns")]
#[when("the user chooses Reset Handle")]
#[then("Activate Handle and Curvature are checked and Flat is unchecked")]
#[when("the user chooses Insert Point from its context menu")]
#[given("the user chooses Insert Point from the closed spline context menu")]
#[given("Insert Point is active for the closed spline")]
#[then("the prompt says Select point to insert")]
#[then("the insertion prompt remains active")]
#[when("the user presses Escape without choosing a location")]
#[then("Ready returns without inserting a point")]
#[when("the user clicks a lower-side location on the spline")]
#[then("Ready returns and the inserted point remains")]
fn spline_s_step_39(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:39");
}

#[then("Ready returns with the inserted point retained")]
#[given("the user inserts a point on the lower side of the closed spline and exits Insert Point")]
#[given("the inserted point is retained after exiting Insert Point")]
#[when("the user right-clicks the recorded inserted-point location")]
#[then("Activate Handle, Curvature and Flat point controls are available")]
#[then("the menu closes and Point Sketch1 is identified at the hovered location")]
#[when("the user drags that fit point 5 screen pixels right and 25 pixels down")]
#[then("no visible displacement appears")]
#[then("Ready remains displayed with 81 dimensions needed")]
#[given("the user opens that fit point's context menu")]
#[given("the fit point menu offers Activate Handle")]
#[when("the user chooses Activate Handle")]
#[then("a circular glyph appears and dimensions needed becomes 87")]
#[then("dimensions needed returns to 81")]
#[when("the user presses Ctrl+Y and reopen the point menu")]
#[then("Curvature and Flat are unchecked")]
#[then("the menu closes and two handle squares are visible")]
#[given("the user activates that fit point's handle in the current session")]
#[given("the fit point has Activate Handle checked and 87 dimensions needed")]
#[when("the user clicks checked Activate Handle")]
#[then("the menu closes and the visible handle squares disappear")]
#[then("Activate Handle is unchecked and Reset Handle is absent")]
#[given("the three-fit-point interpolation spline is visible and no sketch command is active")]
#[given("the three-fit-point spline is visible and no sketch command is active")]
#[given(
    "the three-fit-point spline is visible, geometric constraint glyphs are hidden, and no command is active"
)]
#[given("geometric constraint glyphs are hidden and the middle fit point is individually pickable")]
#[given(
    "geometric constraint glyphs are hidden and the middle fit point overlaps the curve in the viewport"
)]
#[given(
    "geometric constraint glyphs are hidden and an endpoint is separated from other sketch geometry"
)]
#[given("the whole spline curve is selected")]
#[given("the middle fit point is selected")]
#[when(
    "the user clicks the spline curve away from its fit points and right-clicks empty viewport space"
)]
#[then("the whole spline curve is blue while its fit-point markers are not selected")]
#[then("the whole spline is selected in blue and the middle fit point is not selected")]
#[then("the whole spline is selected in blue and the middle fit point is no longer selected")]
#[then("the marking menu offers Construction and Display Curvature")]
#[then(
    "the context list offers Convert to CV Spline, Fit Method, Insert Point, Close Spline, and Spline Tension"
)]
#[then("the context list offers Convert to CV Spline and Spline Tension")]
#[when("the user dismisses the menu and clicks the middle fit point without a modifier")]
#[then("the middle fit point is blue and the spline curve returns to its ordinary color")]
#[then("the context list offers Activate Handle, Curvature, and Flat")]
fn spline_s_step_40(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "spline_s:40");
}
