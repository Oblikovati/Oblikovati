// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit Then steps (part 1: feature options and Edit Feature readback, #4405).

use super::verify::assert_audit_feature_readback;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, then};
#[then(regex = "^(?:\
    \"L1\" is the current layer|\
    \"hood\" is marked Exclusive and \"roof\" is not|\
    \"k1\" comes before \"k2\" at the level where the group was|\
    24 copies of the bead are created|\
    72 copies are created in one group of the array|\
    Auto Scale is off and the scale value reads 5|\
    Auto Smooth U is on and Max Smoothing Deviation shows 0\\.5 mm|\
    Auto Update is off|\
    Axis 1 shows Number 4, Spacing 30 mm and Mirror on|\
    Axis 2 shows Number 2, Offset 5 mm and Scale 1\\.5|\
    Base Blend Control shows Shape, the shape lock is off, Side A Shape shows 1\\.5 and Side B Shape shows 0\\.7|\
    Base Curve Type shows Freeform, Side A Param shows 0\\.25 and Side B Param shows 0\\.4|\
    Blend Type shows Cubic, 1-3 Boundary Blend shows 0\\.3 and 2-4 Boundary Blend shows 0\\.7|\
    CV Guide Edge shows None and Use Construction Options is on|\
    Center radius is 5 mm and Form factor is 0\\.5 on both sides|\
    Closeout Flanges is on|\
    Crown Mode shows Proportional, Crown Value shows 0\\.5, Crown Shape shows 2 and Crown Flip is on|\
    Crown Mode shows Proportional, the crown value shows 0\\.2 and Crown Flip is on|\
    Crown Value shows 0\\.5|\
    Curve Segments is on\
    )$")]
fn then_audit_group_1(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Double Sided is on and Intersect Flanges is on|\
    Draft Vector Options shows Y|\
    Edge Shape 1 to 4 show 1\\.0, 0\\.8, 1\\.2 and 0\\.9|\
    Edit Feature is not offered for the sphere|\
    Edit Feature on the corner blend lists four blend surfaces and no base surface|\
    Edit Feature shows 1, 2, 3 and 4 mm at the same four corners|\
    Edit Feature shows On First Surface and the same first and second surface|\
    Edit Feature shows Rebuild Type Match Knots and the same reference curve|\
    Edit Feature shows Rebuild Type Non-rational, Tolerance 0\\.5, Continuity Angle 0\\.2 and Max Deviation on|\
    Edit Feature shows Trim Type Range, Segment on and Display Original Template|\
    Edit Feature shows Vector Options Normal with no vector and with Limit Projection unavailable|\
    Edit Feature shows Vector Options Picked with that vector object and its direction|\
    Edit Feature shows position and tangent matching on, curvature matching off and keep tangent length on|\
    Edit Feature shows the body, not one of its surfaces, as one side|\
    Edit Feature shows the body, not one of its surfaces, as the target|\
    Edit Feature shows the same Create, Vector Options, Limit Projection and distance values|\
    Edit Feature shows the same Distance, Curve Break Connection, Curve Cutting Radius and Curve Loop Cutting values|\
    Edit Feature shows the same Offset Mode, Offset Distance, Edge Accuracy, Both Sides and Keep Continuity values|\
    Edit Feature shows the same distance, Offset Measure, Both Sides, Cut Curve Loops and Blend values|\
    Edit Feature shows the same two input curves in the same order\
    )$")]
fn then_audit_group_2(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Edit Feature still shows Deviation Tolerance 0\\.1 mm|\
    Explicit Control is on with the span rule Maximum and maximum spans 37|\
    Explicit Control is on, the degree in U shows 5, the spans in U show 2 and Bezier surfaces is on|\
    Explicit Control is on, the degree of the sides shows 5 and the degree of the pivot direction shows 3|\
    Explicit Control is on, the degree shows 5, Surface Type shows Single Surface and Bezier is on|\
    Explicit Control is on, the degree shows 7, Surface Type shows Single surface, Bezier Surfaces is on and Interior Edge Align is on|\
    Explicit control is on, both degrees show 3, Rebuild is on and Bezier surfaces is on|\
    Fillet Flip, Bridge Treatment, Bridge Curve and the Modify range fractions show the values I set|\
    Fillet Plane shows the direction Z and not Automatic|\
    Fitting Objective is Accurate \\(Adaptive\\)|\
    Flip Fillet, Flow Control, the Modify range fractions and Chain Select show the values I set|\
    Flip Seam Side, the Modify Range fractions, Stitch Length, Stitch Spacing and Add Jitter show the values I set|\
    Flow Control Start shows Extend and Flow Control End shows Connect ends|\
    Flow Control shows Extend at the start, Default in the interior and Edge align at the end|\
    Flow Control shows Start Edge Align, Interior Default and End Connect|\
    Gap Position is Centre line and Gap distance is 4 mm|\
    Gap Position is Primary Side and Gap distance is 5 mm|\
    Insert at Midpoint is off|\
    Keep Continuity is on at G2|\
    Length shows 20 mm, Normal Distance shows 5 mm, Continuity shows G2 Curvature and Form Factor shows 5\
    )$")]
fn then_audit_group_3(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Length shows 35 mm, Normal Distance shows -8 mm, Continuity shows G3 Curvature and Form Factor shows 2\\.5|\
    Lock 4th Edge Ratios is off, Start Edge Ratio shows 0\\.6, End Edge Ratio shows 0\\.8 and Continuity shows Curvature|\
    Lock Position Row, the Blending row count, the Partial range and the tangent-length value show the values I set|\
    Map Max Axis is U 20, V 5|\
    Map Min Axis is U 0, V 0 and Map Max Axis is U 1, V 1|\
    Mapping Type is Arc Length Base|\
    Mapping Type is Parameter Base|\
    Max Iterations is 100|\
    Min\\. Degree is 5|\
    Mirror is on and Flip Side is on|\
    Mode shows Radial|\
    Modify Range is on with start 0\\.1 and end 0\\.8|\
    Modify range is on|\
    Modify range is on and the path range shows 0\\.25 to 0\\.75|\
    Modify shows First|\
    Modify, Continuity, Alignment Type and Lock Position CV Row show the values I set|\
    Number shows 7|\
    P2 differs from its shape before the alignment only in the edge CV row|\
    Periodic is on|\
    Plane shows XZ and Mode shows Linear\
    )$")]
fn then_audit_group_4(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Position shows 0, 2 and 0 mm, Rotation shows 0, 0 and 90 degrees and Incremental Rotation shows 10, 0 and 0 degrees|\
    Primary Rotation is on and the rotation per step shows 0, 0 and 15 degrees|\
    Primary Section Type is G2 Curvature|\
    Primary Spacing shows 25 mm|\
    Primary Stagger is on|\
    Primary shows Specify Number, Number 6, Start 0\\.1, End 0\\.9, Scale 1\\.2 and Offset 2 mm|\
    Profile orientation shows Parallel, Frame travel shows Parallel and Transition type shows Local|\
    Project For Position is off|\
    Projection direction, Proximity limit, Match Surface, both degrees and both span counts have the same values|\
    Proportionality Method is Diffusion|\
    Radial is on and Flip Surface is on|\
    Radius shows 2 mm, tube Flip is on, Type shows Sweep angle, Sweep Angle shows 60 degrees, flange Flip is on and Length shows 8 mm|\
    Radius shows 3 mm, fillet Flip is on, Sweep Angle shows 60 degrees and Length shows 12 mm|\
    Range Fit is on|\
    Range Fit is on for Primary and off for Secondary|\
    Rotate Duplicates is on, Fit to Circle is on and Center Original is off|\
    Rotate Xform shows 30 degrees and Scale Xform shows 2|\
    Scale Position is on|\
    Scale in U is 2 and Slide in V is 0\\.25|\
    Scale is selected\
    )$")]
fn then_audit_group_5(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Seam Continuity shows G2 Curvature, Shape Factor shows 1\\.5, Cross Variation is on, Inner Curvature is on and both degrees show 5|\
    Secondary shows Direction Perpendicular, Side Both and Number Per Side 4|\
    Sharpness is 3 and Bias is 0\\.5|\
    Show Wall is on and Auto Trim is on|\
    Side 1 Continuity shows G2 Curvature and Side 2 Continuity shows G0 Position|\
    Side 1 Continuity, Side 2 Alignment, the flipped state of side 2, Planar and Lock Shape Controls show the values I set|\
    Side 1 Shape shows 2\\.0 and Side 2 Shape shows 0\\.5|\
    Specify shows Spacing, Spacing shows 20 mm, Start shows 0\\.1, End shows 0\\.9 and Scale shows 1\\.1|\
    Specify, Trim Type, the Modify range fractions and the minimum radius show the values I set|\
    Star Point Modification shows User Defined|\
    Style shows Flat, Create Caps shows Cap Start and Extrude Pivot shows Component|\
    Surface U axis is X and Surface V axis is Y|\
    Surface U axis is X and Surface V axis is Z|\
    Surface shows Groove, Flip is on, Radius shows 3 mm, Tangent Offset shows 1 mm and Normal Offset shows -0\\.5 mm|\
    Sweep Angle shows 180, Per Segment shows 90, Segments shows 2, Degree shows 3 and Pitch shows 5 mm|\
    Sweep Angle shows 90|\
    Sweep Mode shows Parallel, Sweep Pivot shows On curve and Fixed Curve shows Gen\\.|\
    Sweep angle is 90 degrees and Length is 10 mm on both sides|\
    Target Face Number is 50 and Reduce to % is 50|\
    Transform Control shows \"Non-proportional scale\"\
    )$")]
fn then_audit_group_6(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    Transform Control shows \"Rotate and trim\"|\
    Transform Control shows \"Rotate no trim\"|\
    Transform Control shows \"Scale\"|\
    Trim Type is Automatic|\
    Trim Type shows Automatic and Periodic is on|\
    Type is SmoothStep|\
    Type shows Draft, Draft Angle shows 3 degrees, Length shows 15 mm and Length Mode shows Projected|\
    U Degree and V Degree show 3 and U Spans and V Spans show 3|\
    U Degree is 3, V Degree is 3, Smooth is off and Smooth factor is 0\\.2|\
    U Degree shows 5, V Spans shows 6, CV Guide Edge shows Edge 1, U Smooth shows 0\\.3 and Extend U - Edge 1 shows 4 mm|\
    U and V of the result surface are still exchanged|\
    Use Construction Options is off|\
    Variable shows \"Angle\"|\
    Variable shows \"Length\"|\
    Variable shows \"Radius\"|\
    Vector Options is X|\
    Wall Type shows Draft, Angle shows 5 degrees, wall Flip is on and Shift Method shows Flange\\+Fillet|\
    Width is 2\\.5, Spans Per Segment is 1 and Periodic is off|\
    X sections are drawn every 10 mm and Y sections every 20 mm|\
    X sections are drawn only between -500 mm and 500 mm\
    )$")]
fn then_audit_group_7(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    a blend curve of degree 5 with one span is created|\
    a blend is built whose cross-section follows the first profile at its position and the second profile at its position|\
    a corner patch closes the corner|\
    a flange is previewed along that isoparametric curve|\
    a free curve in space lies on the patch below the original curve|\
    a passive CV that is farther along the hull moves by less than a nearer one|\
    a seam follows the shared edge across both surfaces|\
    a selection set \"hood\" containing the same three surfaces exists|\
    a subdivision body is created from the region|\
    a text label that shows 1000 is displayed with the impact curve|\
    all four face the same side|\
    all four surfaces face the same side as before the save|\
    an impact curve is created|\
    both input surfaces have the boundaries they had before the round|\
    both lines have the end points they had before the fillet|\
    both lines have the same end points as before|\
    both surfaces are drawn|\
    both surfaces are listed together under the feature|\
    boundaries 2, 3 and 4 show G0 Position with Rebuild off|\
    boundary 1 shows G1 Tangent with Rebuild on\
    )$")]
fn then_audit_group_8(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    changing Blend Control to Form Factor again shows Form Factor 1\\.5|\
    changing Vector Options back to Picked offers the same vector object|\
    curve A reports G2 and curve B reports G1 at that point|\
    curves-on-surface are created along the intersection on the body and on the plane surface|\
    curves-on-surface lie on the body below the curve|\
    each copy is listed under the bead it was copied from|\
    each curve has the same shape as before the save|\
    each group shows the number of copies on its curve|\
    each input curve shows the same start and end of its used range as before the save|\
    each of its two points is attached to the surface at the position where it was placed|\
    each of the four region edges has Divisions 4 and Snap Distance is 10|\
    each of the six corner settings shows the value it had when the round was accepted|\
    each part has its own start, end and middle keypoints|\
    each part remembers its own region pin|\
    each passive CV moves by more than 0 mm and by less than 10 mm|\
    each surface is still on the layer it was on before|\
    each value is marked at the same place on both curves as before|\
    each value is marked at the same place on both surfaces as before|\
    each value is marked at the same place on the curve and on the surface as before|\
    edge 2 shows G0 Position and edges 1, 3 and 4 show G1 Tangent\
    )$")]
fn then_audit_group_9(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    editing either stage shows its trim curves and its region pin with the same action|\
    editing the evaluation shows the same plane origin and plane normal|\
    editing the sections shows direction X, step 10 mm and the range -500 to 500 mm|\
    every control vertex of the surface has the same world position as before|\
    every edge of each of the six surfaces is a free edge|\
    every face of the mesh is a triangle|\
    every other edge has crease weight 0|\
    every other edge of the cube has crease weight 0|\
    four boundary rows are listed|\
    four surfaces fill the loop and meet at a star point|\
    it has a keypoint at a quarter turn and at a half turn from its start|\
    it has a keypoint at a quarter turn from its start|\
    it has a keypoint at a quarter, at a half and at three quarters of a turn from the start point|\
    it has no keypoint at three quarters of a turn|\
    it has the same active CV, the same three passive CVs and the same weight for each passive CV|\
    it has the same keypoints as before|\
    it is a checkbox that is off|\
    it is still listed among the curves-on-surface of the patch|\
    it is still periodic after I save the document, close it and open it again|\
    it lists a distance locator between the two points\
    )$")]
fn then_audit_group_10(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}

#[then(regex = "^(?:\
    it lists a point-on-surface locator at the foot point|\
    it reports the form periodic, five spans and five different CVs|\
    it reports the tangent in u, the tangent in v and the normal of the surface at its position, each of unit length|\
    it reports the tangent, the normal and the binormal of the curve at its position|\
    it shows Curvature Type Mean, Curvature Value 0\\.02 and Subdivisions 5|\
    it shows the continuity that was reached as a separate value|\
    it shows the same direction for each curve|\
    it still uses the symmetry plane of the same layer|\
    its control point positions and knot values are unchanged|\
    its end lies on the surface and its end tangent lies in the surface's tangent plane\
    )$")]
fn then_audit_group_11(world: &mut BddWorld, step: &Step) {
    assert_audit_feature_readback(world, &step.value);
}
