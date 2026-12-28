// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit Then steps (part 2: locators, labels, curves, surfaces, #4405).

use super::verify::assert_audit_locator_state;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, then};
#[then(regex = "^(?:\
    its first point is attached to the same curve end at G2 and its last point is free|\
    its geometry is displayed but is not stored inside the scene file|\
    its origin and axes are unchanged by the scaling|\
    its rotate pivot and its scale pivot are at the local origin|\
    its settings read Plot Value Radius, Samples 40 and Display Comb|\
    its start and end keypoints coincide|\
    its symmetry plane has origin 0 0 0 and normal 0 1 0|\
    its translation reads \"0 0 0\", its rotation reads \"0 0 0\" and its scale reads \"1 1 1\"|\
    its visible region is the result of the first trim|\
    layer \"body\" has symmetry on and layer \"trim\" has symmetry off|\
    layer \"body\" has symmetry plane normal 0 1 0 and layer \"wheel\" has symmetry plane normal 1 0 0|\
    layer \"body\" is hidden and layer \"trim\" is visible|\
    layer A has its colour and layer B has no colour|\
    layer A has no colour|\
    layer A has the colour red 200, green 40, blue 10|\
    layer A is Pickable, layer B is Reference and layer C is Inactive|\
    moving one of the points updates the displayed angle|\
    no Z sections are drawn|\
    no corner blend surface is created at either end of the edge|\
    no curve is created on the bridge surface\
    )$")]
fn then_audit_group_20(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    no curve-on-surface is added to the patch|\
    no surface is created or changed|\
    one blend point is picked|\
    one fillet curve is created|\
    one fillet surface is created|\
    one fillet surface is created along the edge|\
    one section is drawn for each of the 10 planes at its own point and normal|\
    one shell with two faces is created|\
    one surface follows the surface edge|\
    only the first surface carries the intersection curve|\
    section A shows the range 0\\.2 to 0\\.8 and section B shows the range 0 to 1|\
    side 1 lists its edge, side 2 lists its edge and the profile list holds both profile curves|\
    side A, side B and the bridge each list the surfaces that were picked for them|\
    stitch geometry is placed along the seam|\
    symmetry align is still on for the body with Welding Tolerance 1|\
    that blend point reports interpolation Direction|\
    that blend point reports interpolation Geometry|\
    that blend point reports interpolation Location|\
    that constraint reports parametric curvature|\
    that edge has crease weight 0\
    )$")]
fn then_audit_group_21(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    that edge has crease weight 10|\
    that edge of the cage has crease weight 10|\
    that plane is the active construction plane|\
    the Alternatives pane lists \"Alt A\"|\
    the U direction of the result surface is still reversed|\
    the Variant Lister shows the group \"Review\" containing the variant \"Trim off\"|\
    the Visible checkbox of \"hood\" is off|\
    the alignment definition records Alignment Type Directional with the vector option View|\
    the alignment definition records Alignment Type Directional with the vector option X|\
    the alignment definition records Alignment Type Directional with the vector option Z|\
    the alignment definition records Modify Both with Intersection Fixed|\
    the alignment definition records Modify Both with Intersection Free|\
    the alignment definition records Modify Interior Allowed Both Start And End|\
    the alignment definition records Modify Interior Allowed Only End|\
    the alignment definition records Modify Interior Allowed Only Start|\
    the alignment definition shows the requested continuity G3|\
    the alignment refers to the same end of the curve|\
    the angle stations show 0 degrees at the start and 10 degrees at the end|\
    the annotation is still hidden and still listed among the locators|\
    the annotation reads \"datum A\" and its leader starts at the same point\
    )$")]
fn then_audit_group_22(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the arc has keypoints at its centre, start, end and middle|\
    the arc reports radius 15 mm, a sweep of 200 degrees and the same centre and plane|\
    the array has 4 rows on the positive side and 4 rows on the negative side|\
    the axis choice shows Local Pivot with Y|\
    the axis line is drawn through the same pivot point as before the save|\
    the badge geometry follows the mesh while keeping its relative height|\
    the badge has the same conformed shape as before the save|\
    the badge has the same position, rotation and scale on the panel as before the save|\
    the bead and its copies form a grid of 25 items|\
    the bend path of the rig is the same chain of two curves|\
    the bend rig exists with the same target, the same axis line and the same bend curve|\
    the blend curve has degree 7|\
    the blend curve has degree 7 and Uniform knot spacing|\
    the blend curve has four blend points in the same order|\
    the blend curve has no plane lock|\
    the blend is rebuilt and side 1 is still attached at the middle of the curve|\
    the blend point is at the same position as before the save and does not move with the surface|\
    the blend point stays on the plane where the construction plane was|\
    the blend point stays on the same plane|\
    the blend points of that curve are hidden again\
    )$")]
fn then_audit_group_23(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the blend points of that curve are not shown|\
    the body has a reform feature that refers to the mesh|\
    the body has an align feature that refers to the curve and to those 5 CVs|\
    the body has an align feature that refers to the patch and to those 4 CVs|\
    the body has the same cage vertices at the same positions and the same faces|\
    the body is divided into two parts along the curves|\
    the body is split into two parts along the intersection|\
    the boolean input is on|\
    the bounding box of the cloud encloses all 200 points|\
    the bulge is built on side A only|\
    the cage of the first body is hidden and the cage of the second body is visible|\
    the canvas plane has Opacity 0\\.5|\
    the children of \"grp2\" are \"k1\" then \"k2\"|\
    the chordal length value is kept and the fillet is rebuilt from the tangent length|\
    the circle has a keypoint at its centre and at its start point|\
    the circle reports radius 10 mm, a sweep of 360 degrees and the same centre and plane|\
    the collar still follows the same section of the border|\
    the collar surface follows only the section of the border between the two points|\
    the comb covers the curve from 0\\.25 to 0\\.75 only|\
    the comb covers the same shortened range\
    )$")]
fn then_audit_group_24(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the comb is still attached to its curve|\
    the conform rig exists with the same badge, the same source rectangle and the same destination|\
    the construction history of the surface lists both evaluations|\
    the content of that file is not embedded in the working document|\
    the control point positions and the U and V directions of all four surfaces are unchanged|\
    the copies are listed in a group of the surface array|\
    the copies are listed in one group of the path array|\
    the copy is unchanged|\
    the crown value field accepts a fraction of the section|\
    the crown value field accepts a length in document units|\
    the curve along the bridge contact line no longer exists|\
    the curve has degree 7 and three spans|\
    the curve has four CVs|\
    the curve has no construction history|\
    the curve has the same shape as before the save|\
    the curve has the symmetry plane alignment in its history|\
    the curve is drawn as reference and is still templated|\
    the curve is listed as the path and the surface is listed as an intersecting surface|\
    the curve is on layer \"body\"|\
    the curve is periodic with 12 spans and 12 different CVs\
    )$")]
fn then_audit_group_25(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the curve is reported as part of the trim boundary of the patch|\
    the curve is still a keypoint line with the same start, end and middle keypoints|\
    the curve is still closed with the same continuity at its seam|\
    the curve reports the scale 2 1 1 along the axes of the construction plane|\
    the curve-on-surface of the trim boundary is deleted|\
    the cut is redone on the original mesh along the new position of the curve|\
    the destination of the rig is the same curve on the curved panel|\
    the document contains the three surfaces and no group node|\
    the document has one cloud of 200 points|\
    the document lists a point locator at the reference point|\
    the document lists a point-on-curve locator and a point-on-surface locator at the two ends|\
    the document option for rational primitives is off|\
    the document option for rational primitives is on|\
    the duplicate is still an instance of the source|\
    the edge remains 1 mm from the plane|\
    the editor lists the planes \"seat datum\" and \"roof datum\"|\
    the ellipse has keypoints at its centre, start and end|\
    the ellipse reports half axes 50 mm and 30 mm and the same centre and plane|\
    the expanded surface is unchanged|\
    the extrusion rebuilds along the changed path\
    )$")]
fn then_audit_group_26(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the feature no longer refers to the vector object|\
    the feature owns a fillet surface and a separate flange surface|\
    the feature owns a tube surface and a separate flange surface|\
    the feature owns the swept surface only|\
    the feature owns the swept surface, a start cap surface and an end cap surface|\
    the feature owns two flanges on the first side and two flanges on the second side|\
    the feature refers to the same mesh|\
    the feature reports that it was built with a tangent tolerance of 0\\.1 degrees|\
    the feature reports the same 4 CVs, the same patch and Projection direction Closest|\
    the feature reports the same 5 CVs, the same curve, Projection Type Closest, Start 0 and End 1|\
    the feature reports the same direction vector, source curve and mesh|\
    the feature shows Ground Height 50, Impact Zone 600, Pedestrian Height 1000 and Impact Curve Samples 80|\
    the feature still refers to the same surface and the same contact point on it|\
    the fillet definition lists each station with its position along the fillet and its radius|\
    the fillet definition records Section Type Bias with side selection side 2 only|\
    the fillet definition records Section Type G2 Curvature with side selection both sides|\
    the fillet definition records Section Type G2 Curvature with side selection side 1 only|\
    the fillet definition records Section Type G2 Curvature with side selection side 2 only|\
    the fillet definition records Section Type G3 Curvature with side selection side 1 only|\
    the fillet definition records the three choices independently\
    )$")]
fn then_audit_group_27(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the fillet is still in the quadrant that was picked|\
    the first curve is open and the second is periodic|\
    the first curve is reshaped so that its end lies on the second curve|\
    the first curve is still hidden and the second is still part of the trim boundary|\
    the first curve is templated|\
    the first curve reports Chord and the second reports Uniform knot spacing|\
    the first curve reports Relaxed and the second reports Tight|\
    the first influence factor shows 0\\.2 and the second influence factor shows 0\\.5|\
    the first layer of the reference is hidden|\
    the first point reports G3 and the last point reports G1|\
    the first profile shows Scale X 1, Scale Y 1 and Rotation 0 degrees|\
    the first surface differs from its shape before the alignment only in the edge CV row|\
    the first surface is not drawn|\
    the fit feature lists those 18 triangles of the mesh as its region|\
    the fit feature refers to the mesh as its scan data|\
    the fitted surface has degree 3 in U and 1 in V with one span in each direction|\
    the five options have the same states as before the save|\
    the flange is 12 mm long at the middle of the curve|\
    the flanges of the second side are listed in a second group|\
    the folder contains A and B, and C is outside it\
    )$")]
fn then_audit_group_28(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the folder exists and is empty|\
    the folder has the blue colour and layer A has no colour of its own|\
    the folder is Reference and layer A is stored as Pickable|\
    the folder lists its layers in the order B, A, C|\
    the free point is at 100 50 0 and the other point is still attached to the curve|\
    the generation curve pivot parameter shows 0\\.7 and the rail pivot parameter shows 0\\.5|\
    the groove is built on side A only|\
    the group \"Body X\" is listed with the same enabled axes, step, range, curvature scale and curvature samples|\
    the inserted point is at the same position on the curve|\
    the instance shows the same change|\
    the intersection curves do not change|\
    the label is at the dragged position|\
    the label is at the dragged position and the measured value is unchanged|\
    the label is at the same distance from the anchor as before|\
    the label is at the same place after save and reopen|\
    the label is drawn at the new place with a leader line to the station|\
    the largest deviation of the surface from its profiles is shown as a value with a marker at its location|\
    the lattice has the same number of points and edges as before the save|\
    the lattice rig exists with the same target and the same lattice points|\
    the layer has symmetry on\
    )$")]
fn then_audit_group_29(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}

#[then(regex = "^(?:\
    the length stations show 10 mm at the start and 20 mm at the end|\
    the limit surface is smooth across the edge|\
    the line has exactly three keypoints: its start, its end and its middle|\
    the list offers Closest, Off curve and On curve|\
    the list offers Natural, View and Parallel|\
    the list offers Rail and Gen\\.|\
    the list offers exactly Scale, Non-proportional scale, Rotate no trim and Rotate and trim|\
    the lister shows \"hood\" and \"roof\"|\
    the local-axis angles of the surface read \"0 0 0\"|\
    the local-axis angles of the surface read \"0 0 45\" in degrees\
    )$")]
fn then_audit_group_30(world: &mut BddWorld, step: &Step) {
    assert_audit_locator_state(world, &step.value);
}
