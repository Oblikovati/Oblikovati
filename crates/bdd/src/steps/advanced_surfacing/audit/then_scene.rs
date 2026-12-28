// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit Then steps (part 3: layers, variants, references, rigs, #4405).

use super::verify::assert_audit_scene_state;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, then};
#[then(regex = "^(?:\
    the local-axis angles of the surface read \"10 20 30\"|\
    the locator displays 10 mm at the middle of the arc|\
    the locator displays 20 mm at the middle of the arc|\
    the locator displays 20 mm on the same circle|\
    the locator displays 5 mm and marks the same foot point|\
    the locator displays 50 mm|\
    the locator displays 90 degrees|\
    the locator has Check Radius 25, Samples 30 and Show Min Gap off|\
    the locator is listed as \"wheelbase\"|\
    the locator is present at the joint with Tangency Scale 20, Curvature Scale 8 and Display Tangent|\
    the locator is present on the P1/P2 edge without running the check again|\
    the locator measures the \"from\" curve between 0\\.25 and 0\\.75 only|\
    the locator reports pass or fail against a gap tolerance of 0\\.01 mm|\
    the locator reports pass or fail against a tangent tolerance of 0\\.1 degrees|\
    the locator reports the same minimum and maximum|\
    the locator reports the same minimum and maximum deviations as before the save|\
    the locator reports the same minimum and maximum distances|\
    the locator shows minimum about 3 mm and maximum about 4 mm before any input is edited|\
    the locator shows no mean value and no comb|\
    the locator shows the mean value and no comb\
    )$")]
fn then_audit_group_40(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the locator shows the minimum and the maximum label and no comb|\
    the locator shows the same deviation at the middle of the curve|\
    the locator still checks curvature continuity at 5 checkpoints per span|\
    the locator still reports the deviation projected onto the plane of the top view|\
    the locator still reports the projected angle with its prefix|\
    the locator still reports the projected length|\
    the locator still reports the projected length with its prefix|\
    the maximum label is at the dragged position and the minimum label is at its default position|\
    the maximum label moves and the minimum label stays where it was|\
    the measurement is not drawn|\
    the mesh has no link back to the repair|\
    the mesh has the same vertices, triangles and normals as after the repair|\
    the mesh has the same vertices, triangles, normals and texture coordinates|\
    the middle keypoint is at 10 0 0|\
    the mirrored display is reflected across the plane through 1 2 3 with normal 0 0 1|\
    the mirrored half is reflected across the plane through 1 2 3 with normal 0 0 1|\
    the modification exists as history of the surface|\
    the new layer is \"L3\"|\
    the new set contains the same two surfaces and no new surface exists|\
    the new surface carries its own copies of the three curves-on-surface\
    )$")]
fn then_audit_group_41(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the new surface is at the same world position as the instance was|\
    the offset curve has degree 3 and one span|\
    the offset curve is still linked to the same script and to the same sent curve|\
    the offset curve is unchanged|\
    the offset curve lies on the same side of the original as before|\
    the offset surface carries a copy of the other curve-on-surface|\
    the offset surface does not carry a copy of the other curve-on-surface|\
    the offset surface has degree 3 in both directions and one span in both directions|\
    the offset surface is an untrimmed surface|\
    the offset surface is trimmed like the original|\
    the outer loop and the inner loop are listed as its boundary curves in the picked order|\
    the output is the same offset curve|\
    the panel shows the same sections|\
    the parameter of its first blend point is 0 and the parameter of its last blend point is 1|\
    the patch has two trim stages|\
    the patch still has two trim stages|\
    the path array lists two groups of copies, one for each curve|\
    the picked input is the same curve|\
    the planar surface rebuilds with the changed outline|\
    the plane has origin 1 2 3 and the same X, Y and Z axes\
    )$")]
fn then_audit_group_42(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the plane is drawn 3 along its X axis and 2 along its Y axis|\
    the plane is listed with Visible off and is not drawn|\
    the plane is named \"seat datum\"|\
    the point is attached to the same curve at the middle|\
    the point is attached to the surface at u 0\\.25 and v 0\\.625|\
    the point of curve A follows it|\
    the point of the largest deviation between the result and the input surfaces is marked with its value|\
    the point reports Directed and the tangent at that point is parallel to world X|\
    the primary range is from 0\\.2 to 0\\.8|\
    the primary surface is trimmed along the boundary of the corner surface|\
    the projected curve does not move|\
    the projected curve updates to the new closest positions on the mesh|\
    the projection follows the surface normals|\
    the projection names that construction vector as its direction|\
    the projection runs along X|\
    the prompt line explains that the contact line must lie inside the first surface set|\
    the prompt states that a rational rail curve needs Rebuild|\
    the radius station of 4 mm at the middle is still present|\
    the radius stations show 1\\.5 mm at the start, 3 mm at the middle and 1\\.5 mm at the end|\
    the radius stations show 2 mm at the start, 4 mm at the middle and 2 mm at the end\
    )$")]
fn then_audit_group_43(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the range is on with start 0\\.2 and end 0\\.9|\
    the rebuilt surface faces the same side as its unified neighbours|\
    the rebuilt surface has the reversed geometric orientation|\
    the reference is displayed moved by \"100 0 0\"|\
    the reference is listed with the same source file|\
    the reference is still listed with its source file path and its tessellation tolerances|\
    the reference manager lists the reference with the same source file|\
    the reference reports a curve tolerance of 0\\.001 and a surface tolerance of 0\\.01|\
    the reference reports the curve and surface tessellation tolerances it was displayed with|\
    the referenced geometry is not stored inside the document|\
    the region pin is shown at the same place on the patch with the same action|\
    the reported minimum and maximum each change by 1 mm|\
    the result curve covers the first quarter of the parameter range of the original|\
    the result has a primary rolled edge, a primary flange, a secondary rolled edge and a secondary flange|\
    the result has no closeout surface|\
    the result is a curve-on-surface on the same patch|\
    the result is one group that holds the projected curves|\
    the result of the first stage is kept with the patch|\
    the result still runs from the start of the original to the new crossing|\
    the retopo feature lists no projection target\
    )$")]
fn then_audit_group_44(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the revolve rebuilds about the new direction|\
    the rig has a handle of 0 degrees at the start of the axis and a handle of 90 degrees at the end|\
    the rig has the same constraint curve and the same clamp point|\
    the rig has the same target, the same free modifier and the same pair of curves|\
    the rotate pivot X is 50|\
    the rotate pivot is at \"10 10 0\"|\
    the rotate pivot is at \"7 8 9\"|\
    the rotation is \\+90 degrees|\
    the rotation of the surface still reads \"0 0 0\"|\
    the same edge has crease weight 10|\
    the same front surfaces are picked|\
    the same seam is rebuilt with a depth of 2 mm and no second seam is created|\
    the same triangles of the mesh are selected as the region|\
    the scale pivot X is 0|\
    the scale pivot is at \"11 12 13\"|\
    the scale pivot is at the origin|\
    the script of the result is the same script|\
    the seam handle of edge 1 is at one quarter of the edge length|\
    the second curve is normal|\
    the second curve is unchanged\
    )$")]
fn then_audit_group_45(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the second curve-on-surface is still on the patch|\
    the second layer of the reference shows the local colour|\
    the second profile shows Scale X 2, Scale Y 0\\.5 and Rotation 15 degrees|\
    the second surface is drawn|\
    the secondary range is from 0 to 1|\
    the section at the first profile is unchanged|\
    the section at the second profile is twice as wide, half as high and turned by 15 degrees|\
    the section lines on that surface are recomputed|\
    the sections lie on planes that share one axis|\
    the set \"hood\" contains the surface \"panel_lh\"|\
    the set \"hood\" is exclusive|\
    the set \"roof\" is not exclusive|\
    the set B normal arrow is shown flipped and the set A arrow is not|\
    the shared edge of each face names the other face as its neighbour|\
    the shell has the same two faces, one stitched edge and six free edges|\
    the side surface of the cylinder is non-rational|\
    the side surface of the cylinder is rational|\
    the six remaining edges are free|\
    the slider shows 35 with a range from 0 to 100 and a step of 5|\
    the source and the three duplicates have four different object identifiers\
    )$")]
fn then_audit_group_46(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the source geometry file is unchanged on disk|\
    the source object is the source curve|\
    the source reference is the reference curve|\
    the sphere is listed as geometry without construction history|\
    the stage list shows the second stage with the same file|\
    the star point is at the moved position with the same normal|\
    the start angle shows 30 degrees and the end angle shows 120 degrees|\
    the stitch is built on side A only|\
    the surface \"trim_b\" is hidden|\
    the surface from that face has the same outer boundary and the same hole|\
    the surface has a curvature evaluation in its construction history|\
    the surface has the same geometry, name and layer as before|\
    the surface is a member of \"roof\"|\
    the surface is closed in U and open in V|\
    the surface is not a member of \"hood\"|\
    the surface is not accepted as the primary surface|\
    the surface is still not drawn|\
    the surface normal points to the same side as before the save|\
    the surface of the first curve grows on its original side|\
    the surface of the second curve grows on the reversed side\
    )$")]
fn then_audit_group_47(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the surface rebuilds|\
    the surface reports an identity transform|\
    the surface reports one trim stage|\
    the surface still has no construction history|\
    the surface still shows its reversed visual orientation|\
    the surface still shows the contour line of that plane|\
    the symmetry plane of layer \"body\" has origin 1 2 3 and normal 0 0 1|\
    the symmetry plane of the constraint passes through the origin with its normal along Y|\
    the tangent direction and the tangent length handle show the edited values|\
    the target has the same bent shape as before the save|\
    the target has the same deformed shape as before the save|\
    the target has the same twisted shape as before the save|\
    the target has the shape it had before the free curve was edited|\
    the target reference is the target curve|\
    the three edge manipulators show 3, 5 and 8 mm on the edges they were set on|\
    the three fillets and the base surface have the outlines they had before the corner blend|\
    the three fillets and the primary surface are listed as its inputs|\
    the three input surfaces are not trimmed|\
    the three options have the same states as before the save|\
    the three stations show the same positions and values as before the save\
    )$")]
fn then_audit_group_48(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}

#[then(regex = "^(?:\
    the tolerances of the combined surface are the ones it was built with|\
    the top level contains the group \"grp2\"|\
    the translation of the group reads \"10 0 0\"|\
    the translation of the instance reads \"10 0 0\"|\
    the translation of the surface reads \"0 5 0\"|\
    the translation, rotation and scale values of the surface are unchanged|\
    the twist rig exists with the same target and the same axis curve|\
    the two curves still share one point|\
    the two input surfaces are listed as its inputs|\
    the two new surfaces have object identifiers different from those of the original two|\
    the two surfaces are not drawn|\
    the vector reports the direction 0 0\\.6 0\\.8 and the length 5|\
    the vector reports the direction 1 0 0 and the length 4|\
    the visible surface is drawn and the individually invisible surface is not|\
    the whole cage of the body is hidden and the limit surface is unchanged|\
    there are two keypoint arcs of radius 10 mm with the same centre, each with a sweep of 60 degrees|\
    three blend surfaces and one base surface are listed as its inputs|\
    two influence factor fields are available|\
    two trimmed surfaces exist|\
    with Blend Type Linear the two influence factor fields are not available\
    )$")]
fn then_audit_group_49(world: &mut BddWorld, step: &Step) {
    assert_audit_scene_state(world, &step.value);
}
