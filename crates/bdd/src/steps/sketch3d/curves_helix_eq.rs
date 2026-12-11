// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 3D Sketch BDD steps: Helical Curve and Equation Curve workflows (#4303).

use crate::{
    steps::sketch3d::driver::{
        assert_live_sketch3d, ensure_live_sketch3d, record_sketch3d_action,
        step_sketch3d_interaction,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user starts Helical Curve in 3D Sketch1")]
#[given("the user places two axis points and a helix start point")]
#[given("the user accepts the preview and no sketch command is active")]
#[given("the user accepts the preview and the helix diameter annotation is visible")]
#[given("the user creates and accepts a helical curve in the same sketch")]
#[given("the user right-clicks the helix body and dismisses its context menu with Escape")]
#[given(
    "the view shows an interior portion of the helical curve crossing its dotted axis on screen"
)]
#[given("the user selects the dotted axis using its Curve candidate at a screen-space crossing")]
#[given("the helical curve is selected")]
#[given("3D Sketch1 contains no geometry")]
#[given("3D Sketch1 is active and no command is running")]
#[given("3D Sketch1 is active with no geometry and no command running")]
#[given("the user starts Equation Curve in 3D Sketch1")]
#[given("the user enters Cartesian x(t)=20*t, y(t)=0 and z(t)=20*t with t from 0 to 1")]
#[given("the user accepts the curve and no sketch command is active")]
#[given("the equation curve body is separately pickable")]
#[given("the user selects its t=1 endpoint using the Point candidate")]
#[given("the user creates a separate 3D line with a Parallel to X Axis constraint in 3D Sketch1")]
#[given("the user selects the equation curve using the Curve candidate at its endpoint")]
#[given("the user finishes 3D Sketch1 and creates a separate planar sketch containing a rectangle")]
#[given("the user finishes the planar sketch, leaves it visible, and edits 3D Sketch1 again")]
#[given(
    "the user creates a Cartesian equation curve with x(t)=20*t, y(t)=0 and z(t)=20*t over t from 0 to 1"
)]
#[given(
    "the viewport is oriented so an interior portion of the equation curve crosses a rectangle edge on screen"
)]
#[given("the user creates and enters a new empty 3D Sketch1")]
#[given(
    "Equation Curve's remembered coordinate system is initialized to Cartesian for this session"
)]
#[given("3D Sketch1 is active and Ready")]
fn curves_helix_eq_given_a0_p1(world: &mut BddWorld) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    regex = r"^no sketch command is active and the separate line's constraint glyph is (hidden|visible)$"
)]
#[given(regex = r"^the separate line's constraint glyph is (hidden|visible)$")]
fn curves_helix_eq_given_a1_p1(world: &mut BddWorld, arg0: String) {
    let _ = ensure_live_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    record_sketch3d_action(world, "helix_eq", &[arg0.as_str()]);
}

#[then("the entire helical curve appears in the selection color")]
#[then("its dotted axis remains visible in its unselected color")]
#[then("its dotted axis remains in the unselected color")]
#[then("the dotted axis returns to its unselected color")]
#[then("the marking menu offers Edit Helical Curve, Construction and Delete")]
#[then("the marking menu offers Edit Helical Curve and Construction")]
#[then("the context menu offers Copy, Display Curvature and Export Object")]
#[then("the list includes Point and Curve for 3D Sketch1")]
#[then("the dotted axis appears in the selection color and the helix remains unselected")]
#[then("the marking menu offers Delete and Finish 3D Sketch")]
#[then("the marking menu does not offer Edit Helical Curve")]
#[then("the annotation is highlighted in the selection color")]
#[then("the context menu offers Dimension Properties")]
#[then("the helical curve and dotted axis remain in their unselected colors")]
#[then(
    "the endpoint appears in the selection color while the helix and its dotted axis remain unselected"
)]
#[then("the helical curve loses its selection highlight but remains in place")]
#[then("the dotted helix axis and diameter annotation remain visible")]
#[then("the list contains two Curve entries for 3D Sketch1")]
#[then("the dotted axis appears in the selection color")]
#[then("the dotted axis remains in the selection color")]
#[then("the helical curve remains in its unselected color")]
#[then("the helical curve returns to its unselected color")]
#[then("the helix is highlighted in the preselection color under the pointer")]
#[then("a window titled \"Helical Curve\" opens with Helical Shape and Helix Ends tabs")]
#[then("the Helical Curve dialog opens before selecting an axis")]
#[then("the Helical Curve dialog opens")]
#[then("the Definition control defaults to Pitch and Revolution")]
#[then("Diameter is 10 millimeters")]
#[then("Height is 10 millimeters and disabled")]
#[then("Pitch is 10 millimeters")]
#[then("Revolutions is 1.000 ul")]
#[then("Taper is 0 degrees")]
#[then("no Helical Curve child is added to the active 3D sketch")]
#[then("no Helical Curve child is added to 3D Sketch1")]
#[then("the dialog closes without adding a Helical Curve child")]
#[then("the status prompt requests the end point of the helix axis")]
#[then("the status prompt requests the helix start point")]
#[then("a dashed purple helix preview appears")]
#[then("the helix preview updates around the selected axis")]
#[then("the dialog closes and the helix preview disappears")]
fn curves_helix_eq_then_a0_p1(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_helix_eq_then_a0_p1");
}

#[then("Start and End are set to Natural")]
#[then("the available end conditions include \"Natural\" and \"Flat\"")]
#[then("Transition Angle and Flat Angle become enabled for Start")]
#[then("End remains Natural with its angle controls disabled")]
#[then("Transition Angle and Flat Angle become enabled for End")]
#[then("a helix preview is active on the Helical Shape tab")]
#[then("Height becomes enabled")]
#[then("Revolutions becomes disabled")]
#[then("Height becomes enabled at 10 millimeters")]
#[then("Pitch becomes disabled at 10000 millimeters")]
#[then("Revolutions remains enabled at 1.000 ul")]
#[then("Taper remains enabled at 0 degrees")]
#[then("Pitch changes to 10000 millimeters")]
#[then("Height remains disabled")]
#[then("Taper becomes disabled")]
#[then("a dotted axis guide is visible in the viewport")]
#[then("the parameters appear in a table with Pitch, Revolutions, Diameter, and Height columns")]
#[then("the table contains two parameter rows")]
#[then("a \"Click to add\" entry appears below the rows")]
#[then("another \"Click to add\" entry remains below the rows")]
#[then("a third parameter row appears")]
#[then("the Helical Curve dialog is open in table form")]
#[then("the Helical Curve dialog remains open with the table visible")]
#[then("the full equation curve appears in the selection color")]
#[then("the entire equation curve appears in the selection color")]
#[then("the entire curve appears in the selection color")]
#[then("the marking menu offers Edit Equation Curve, Construction, and Delete")]
#[then("the marking menu offers Edit Equation Curve and Construction")]
#[then("the context menu offers Copy, Display Curvature, and Export Object")]
#[then("the list includes Point and Curve entries for 3D Sketch1")]
#[then("the endpoint appears in the selection color and the curve body remains unselected")]
#[then("the endpoint remains selected and the full curve is not selected")]
#[then("the marking menu does not offer Edit Equation Curve")]
#[then("the marking menu does not offer Center Point")]
#[then("the equation curve loses its selection highlight but remains in place")]
#[then("the separate line remains in place")]
#[then("the list includes a Curve entry for 3D Sketch1 and a Curve entry for the planar sketch")]
#[then("the rectangle edge appears in the selection color")]
#[then("the spatial equation curve remains in its unselected color")]
#[then("the selected curve changes to construction format without moving")]
fn curves_helix_eq_then_a0_p2(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_helix_eq_then_a0_p2");
}

#[then("the equation curve is the only selected object and remains in construction format")]
#[then("the marking menu shows Construction checked and offers Edit Equation Curve")]
#[then("the selected equation curve returns to ordinary format at the same location")]
#[then("a matching result appears under \"3D Sketch > Draw > Equation Curve\"")]
#[then("a floating Equation Curve toolbar appears")]
#[then("the coordinate system is Cartesian")]
#[then("Equation Curve opens in Cartesian mode")]
#[then("the coordinate system remains Spherical")]
#[then("the equation fields show x(t) equals 0, y(t) equals 0, and z(t) equals 0")]
#[then("the parameter range shows tmin equals 0 and tmax equals 1")]
#[then("the parameter range remains 0 to 1")]
#[then("Show units is disabled")]
#[then("the status bar reads \"Select a dimension to reference the parameter\"")]
#[then("the status still reads \"Select a dimension to reference the parameter\"")]
#[then("the Equation Curve toolbar closes")]
#[then("no Equation Curve is added to the active sketch")]
#[then("the Equation Curve toolbar closes without adding a curve")]
#[then("the displayed equation values remain 0")]
#[then("an Equation Curve preview appears in the viewport")]
#[then("the accept control becomes enabled")]
#[then("the preview disappears")]
#[then("the menu offers Pin Mini-toolbar Position and Auto Fade")]
#[then("the Equation Curve fields remain visible")]
#[then("the x(t) input field has keyboard focus")]
#[then("the floating Equation Curve toolbar remains open")]
fn curves_helix_eq_then_a0_p3(world: &mut BddWorld) {
    assert_live_sketch3d(world, "curves_helix_eq_then_a0_p3");
}

#[then(expr = "the available definitions include {string}")]
#[then(regex = r"^the separate line's geometric constraint glyph is (visible|hidden)$")]
fn curves_helix_eq_then_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "helix_eq", &[arg0.as_str()]);
    assert_live_sketch3d(world, "curves_helix_eq_then_a1_p1");
}

#[then(regex = r"^the equation fields are labeled ([^,]+), ([^,]+), and (.+)$")]
fn curves_helix_eq_then_a3_p1(world: &mut BddWorld, arg0: String, arg1: String, arg2: String) {
    record_sketch3d_action(
        world,
        "helix_eq",
        &[arg0.as_str(), arg1.as_str(), arg2.as_str()],
    );
    assert_live_sketch3d(world, "curves_helix_eq_then_a3_p1");
}

#[when("the user right-clicks an unobstructed interior portion of the helical curve")]
#[when("the user clicks an unobstructed endpoint of the helical curve")]
#[when("the user right-clicks an unobstructed interior portion of the dotted helix axis")]
#[when("the user right-clicks the diameter annotation text")]
#[when(
    "the user clicks an unobstructed helix endpoint and chooses Point from the selection candidate list"
)]
#[when("the user clicks that crossing and opens the selection candidate list")]
#[when("the user chooses the candidate corresponding to the dotted axis")]
#[when("the user clicks an unobstructed interior portion of the helical curve without a modifier")]
#[when("the user clicks an unobstructed interior portion of the dotted axis without a modifier")]
#[when("the user clicks Helical Curve in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks the Definition list")]
#[when("the user clicks a start point for the helix axis")]
#[when("the user clicks an end point for the helix axis")]
#[when("the user clicks a helix start point")]
#[when("the user clicks the Helix Ends tab")]
#[when("the user clicks the Start condition list")]
#[when("the user clicks \"Flat\" in the Start condition list")]
#[when("the user clicks the End condition list")]
#[when("the user clicks \"Flat\" in the End condition list")]
#[when("the user selects the start and end points of a helix axis")]
#[when("the user selects a helix start point")]
#[when("the user clicks the right-hand icon in the Type group")]
#[when("the user clicks \"Click to add\"")]
#[when("the user double-clicks a Pitch cell")]
#[when("the user right-clicks an unobstructed interior portion of the equation curve")]
#[when("the user right-clicks an unobstructed interior portion of the curve")]
#[when("the user clicks the t=1 endpoint and opens the selection candidate list")]
#[when("the user chooses the Curve entry")]
#[when("the user clicks the t=1 endpoint and chooses Point from the selection candidate list")]
#[when("the user clicks an unobstructed interior portion of the curve without a modifier")]
#[when("the user clicks the visible crossing and opens the selection candidate list")]
#[when("the user chooses the planar sketch's Curve entry")]
#[when("the user selects the equation curve body and clicks Construction in the Format panel")]
#[when("the user clicks empty viewport space and then clicks the construction curve body")]
#[when("the user chooses Construction from the marking menu")]
#[when("the user clicks Command Search and types \"Equation Curve\"")]
#[when("the user clicks the \"3D Sketch > Draw > Equation Curve\" result")]
#[when("the user clicks Equation Curve in the 3D Sketch ribbon's Draw panel")]
#[when("the user clicks the coordinate-system selector")]
#[when("the user clicks the toolbar options control")]
fn curves_helix_eq_when_a0_p1(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "helix_eq");
}

#[when("the user clicks the x(t) input field")]
#[when("the user clicks the red cancel control on the toolbar")]
fn curves_helix_eq_when_a0_p2(world: &mut BddWorld) {
    step_sketch3d_interaction(world, "helix_eq");
}

#[when(expr = "the user clicks {string} in Definition")]
#[when(regex = r"^the user presses (F8|F9) to change constraint visibility$")]
#[when(regex = r"^the user clicks (Cartesian|Cylindrical|Spherical) in the list$")]
fn curves_helix_eq_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_sketch3d_action(world, "helix_eq", &[arg0.as_str()]);
}

#[when(
    regex = r#"^the user clicks the (x\(t\)|y\(t\)|z\(t\)|tmin|tmax) field and types "([^"]+)"$"#
)]
fn curves_helix_eq_when_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_sketch3d_action(world, "helix_eq", &[arg0.as_str(), arg1.as_str()]);
}
