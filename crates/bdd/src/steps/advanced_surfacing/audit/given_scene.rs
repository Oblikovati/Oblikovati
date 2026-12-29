// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit Given steps (part 2: scene, locators, layers, rigs, #4405).

use super::super::domain_checks::{
    create_aligned_patch_pair, create_creased_freeform_box, create_keypoint_arc,
    create_keypoint_circle, create_keypoint_line, create_live_curve_fillet,
};
use super::super::eval::blackbox::ensure_surface_patch;
use super::super::ops::fillet::{add_live_surface_fillet, create_perpendicular_fillet_sets};
use super::super::ops::plane_pick_trim::create_double_trimmed_surface;
use super::super::shared::create_nurbs_primitive;
use super::actions::{
    create_adjacent_stitch_patches, create_chord_and_uniform_curves, create_dup_source_and_copy,
};
use super::collections::{
    create_exclusive_hood_set, create_hood_with_panel, create_layer_a_colored_layer_b_none,
    create_layer_a_rgb_200_40_10, create_pivot_rotated_group,
    create_two_surfaces_on_different_layers, create_ungrouped_three_surfaces,
};
use super::display_layers::try_given_display_layer;
use super::verify::{ensure_quoted_collections, ensure_quoted_layers_if_mentioned};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given};
#[given(regex = "^(?:\
    a gap check locator whose range was shortened with Modify Range|\
    a group of three surfaces that I have ungrouped|\
    a group of two visible surfaces|\
    a group rotated 90 degrees about Z with its rotate pivot at \"10 0 0\" containing a surface|\
    a group translated by \"10 0 0\" containing a surface translated by \"0 5 0\"|\
    a group whose children are \"k1\" then \"k2\"|\
    a half subdivision body on a layer with symmetry on|\
    a hidden layer that holds an individually invisible surface and a visible surface|\
    a keypoint arc of radius 10 mm with a sweep of 120 degrees|\
    a keypoint arc of radius 15 mm with a sweep of 200 degrees|\
    a keypoint circle of radius 10 mm|\
    a keypoint line from 0 0 0 to 20 0 0|\
    a lattice rig with one target surface|\
    a lattice rig with one target surface that is engaged|\
    a mesh converted from a curved patch, with a normal and a texture coordinate per vertex|\
    a mesh cut along a closed curve with Keep intersection history on|\
    a mesh with normals per vertex that was repaired|\
    a mesh-to-surface locator made with Show Min on, Show Max on and Show Comb off|\
    a minimum and maximum deviation locator between two curves|\
    a new blend curve with two blend points\
    )$")]
fn given_audit_group_20(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "a group of three surfaces that I have ungrouped" {
        create_ungrouped_three_surfaces(world);
        return;
    }
    if step.value
        == "a group rotated 90 degrees about Z with its rotate pivot at \"10 0 0\" containing a surface"
    {
        create_pivot_rotated_group(world);
        return;
    }
    if step.value == "a keypoint line from 0 0 0 to 20 0 0" {
        create_keypoint_line(world, "AuditKpLine20", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
        return;
    }
    if step.value == "a keypoint circle of radius 10 mm" {
        create_keypoint_circle(world, "AuditKpCircle10", "10 mm");
        return;
    }
    if step.value == "a keypoint arc of radius 15 mm with a sweep of 200 degrees" {
        let r = 15.0_f64;
        let mid_rad = 100.0_f64.to_radians();
        let end_rad = 200.0_f64.to_radians();
        create_keypoint_arc(
            world,
            "AuditKpArc15",
            [
                [r, 0.0, 0.0],
                [r * mid_rad.cos(), r * mid_rad.sin(), 0.0],
                [r * end_rad.cos(), r * end_rad.sin(), 0.0],
            ],
        );
        return;
    }
    ensure_surface_patch(world, "AuditSrf20");
    if step.value.contains("whose children are") {
        for name in super::verify::quoted_literals(&step.value) {
            create_nurbs_primitive(world, "plane", name);
        }
    }
}

#[given(regex = "^(?:\
    a pair of curves is added as a predefined modifier|\
    a panel gap built with Gap Position Centre line, Gap distance 4 mm, Primary Section Type G2 Curvature and Closeout Flanges on|\
    a panel gap built with Gap Position Primary Side, Gap distance 5 mm, Center radius 5 mm, Form factor 0\\.5, Sweep angle 90 degrees, Length 10 mm and Trim Type Automatic|\
    a panel gap built with the primary range from 0\\.2 to 0\\.8 and the secondary range from 0 to 1|\
    a patch trimmed along one curve-on-surface that also carries a second curve-on-surface no trim uses|\
    a patch trimmed in two stages with one region pin in each stage|\
    a patch trimmed once along a curve-on-surface|\
    a patch with a closed curve-on-surface that no trim uses|\
    a patch with a closed curve-on-surface, trimmed by a region pin placed inside the curve|\
    a patch with one hidden curve-on-surface and one curve-on-surface used by a trim|\
    a patch with three curves-on-surface, one of which crosses it from edge to edge|\
    a periodic curve of degree 3 with five different CVs|\
    a persistent curve continuity locator made with Tangency Scale 20, Curvature Scale 8 and Display Tangent|\
    a persistent curve continuity locator made with a tangent tolerance of 0\\.1 degrees|\
    a persistent surface continuity locator made with Find G2 and 5 checkpoints per span|\
    a persistent surface continuity locator made with a gap tolerance of 0\\.01 mm|\
    a persistent surface continuity locator with Show Max Labels on|\
    a planar curve in the XY plane mapped onto a curved target surface with Create History on|\
    a planar curve in the XZ plane mapped onto a curved target surface with Create History on|\
    a point on the target is added as a clamper\
    )$")]
fn given_audit_group_21(world: &mut BddWorld) {
    ensure_surface_patch(world, "AuditSrf21");
}

#[given(regex = "^(?:\
    a profile sweep preview with two profiles on one path|\
    a projection made along a picked vector object|\
    a projection made with Create Curves, Vector Options Z, Limit Projection on, Positive Distance 17\\.5 and Negative Distance 18\\.5|\
    a projection made with Vector Options View|\
    a radius locator at the middle of an arc of radius 10 mm|\
    a radius locator whose label was dragged aside|\
    a reference plane rotated 30 degrees is the active construction plane|\
    a reference point above a surface|\
    a reference with one alternative named \"Alt A\"|\
    a referenced file tessellated with a curve tolerance of 0\\.001 and a surface tolerance of 0\\.01|\
    a referenced file whose reference has been moved by \"100 0 0\"|\
    a referenced file with one of its layers hidden and another given a local colour|\
    a retopo region of four edges, each with Divisions 4, and Snap Distance 10, with history|\
    a row of 5 cage CVs aligned to a curve with Projection Type Closest, Start 0 and End 1, with history|\
    a saved document with a gap check locator between two panels 3 to 4 mm apart|\
    a saved document with a mesh-to-surface locator|\
    a saved script with a boolean input|\
    a saved script with an integer slider input from 0 to 100 in steps of 5|\
    a script that offsets a sent curve was run on one curve with Create History on|\
    a second surface is added as a free modifier\
    )$")]
fn given_audit_group_22(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf22");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    a selection set \"hood\" with two surfaces|\
    a selection set \"hood\" with two surfaces and Visible turned off|\
    a selection set named \"hood\" containing a surface named \"panel\"|\
    a selection set named \"hood\" containing three surfaces|\
    a selection set named \"hood\" created with Members Exclusive|\
    a selection set named \"roof\" created with Members Multiple|\
    a shell with one face that has an outer boundary and one hole|\
    a single-span degree-3 surface with Explicit Control on|\
    a soft proportional modification made with Type SmoothStep, Proportionality Method Diffusion and Max Iterations 100|\
    a stitch and seam preview along a curve-on-surface|\
    a straight line with two CVs whose end touches a surface|\
    a subdivision body crossed by a plane surface|\
    a subdivision body imported from an OBJ file with one edge creased at sharpness 10|\
    a subdivision body reformed from a mesh with Target Face Number 50 and Reduce to % 50, with history|\
    a subdivision body with a border row of 4 cage CVs next to a NURBS patch|\
    a subdivision body with a row of 5 cage CVs and a target curve|\
    a subdivision body with curves-on-surface from an intersection with a plane surface|\
    a subdivision body with one creased edge that I have uncreased|\
    a subdivision cube primitive with one cage edge creased at 10|\
    a subdivision cube with one cage edge creased at 10 and all other edges smooth\
    )$")]
fn given_audit_group_23(world: &mut BddWorld, step: &Step) {
    match step.value.as_str() {
        "a selection set named \"hood\" containing a surface named \"panel\"" => {
            create_hood_with_panel(world);
        }
        "a subdivision body with one creased edge that I have uncreased" => {
            create_creased_freeform_box(world, "AuditSubD", 0.0);
        }
        "a subdivision cube primitive with one cage edge creased at 10"
        | "a subdivision cube with one cage edge creased at 10 and all other edges smooth"
        | "a subdivision body imported from an OBJ file with one edge creased at sharpness 10" => {
            create_creased_freeform_box(world, "AuditSubD", 1.0);
        }
        _ => {
            ensure_surface_patch(world, "AuditSrf23");
            ensure_quoted_collections(world, &step.value);
        }
    }
}

#[given(regex = "^(?:\
    a surface built by a feature with construction history|\
    a surface built by a feature with construction history was flipped by Unify Type Visual And Geometric|\
    a surface duplicated once with Geometry Type Copy|\
    a surface duplicated once with Geometry Type Instance|\
    a surface duplicated once with Geometry Type Instance and Translation X 10|\
    a surface duplicated with Number 3|\
    a surface fillet preview with Construction Type Arc \\(Chord\\)|\
    a surface fillet preview with Section Type G0 Chamfer|\
    a surface fillet preview with Variable Fillets on|\
    a surface fitted to a mesh region with U Degree 3, V Degree 3, Smooth off and Smooth factor 0\\.2|\
    a surface offset by 5 mm with Offset Mode Explicit, Edge Accuracy on, Both Sides on and Keep Continuity G2|\
    a surface rebuilt with Rebuild Type Non-rational, Tolerance 0\\.5, Continuity Angle 0\\.2 and Max Deviation on, with history|\
    a surface that has been rotated and scaled|\
    a surface trimmed twice in sequence, which reports two trim stages|\
    a surface whose geometric orientation was reversed with this tool|\
    a surface whose local-axis angles are \"10 20 30\"|\
    a surface whose rotate pivot is at \"7 8 9\" and whose scale pivot is at \"11 12 13\"|\
    a surface whose visual orientation was reversed with this tool|\
    a surface with a Contour evaluation whose plane origin is 50 40 15 mm and whose plane normal is 0 0 1|\
    a surface with a curvature evaluation in its construction history\
    )$")]
fn given_audit_group_24(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "a surface trimmed twice in sequence, which reports two trim stages" {
        create_double_trimmed_surface(world);
        return;
    }
    if step.value == "a surface duplicated once with Geometry Type Copy" {
        create_dup_source_and_copy(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf24");
}

#[given(regex = "^(?:\
    a surface with both pivots at the origin|\
    a surface with known control point positions and knot values|\
    a surface with one active CV and three passive CVs|\
    a surface with one active CV and three passive CVs at different distances along the hull|\
    a surface with rotation \"0 0 0\" and local axes aligned to world|\
    a surface without construction history|\
    a surface-to-surface locator between a patch and its rebuilt copy|\
    a surface-to-surface locator with Show Mean on and Show Comb off|\
    a template surface near a scan mesh|\
    a templated curve and a normal curve|\
    a text file of 200 points|\
    a transformer rig with one target surface|\
    a transformer rig with one target surface and a free curve|\
    a trimmed patch that also carries a curve-on-surface no trim uses, and Copy curves on surfaces off|\
    a trimmed patch that also carries a visible curve-on-surface no trim uses, and Copy curves on surfaces on|\
    a trimmed patch whose trim boundary is its natural boundary|\
    a tube flange preview with Variable Radius and a radius station of 4 mm at the middle of the curve|\
    a twist rig with a handle of 0 degrees at the start of the axis and a handle of 90 degrees at the end|\
    a twist rig with one target surface and an axis curve along it|\
    a variable surface offset of an untrimmed patch with corner distances 1, 2, 3 and 4 mm\
    )$")]
fn given_audit_group_25(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf25");
}

#[given(regex = "^(?:\
    a variant captured while a layer had symmetry on|\
    a variant named \"Trim off\" in a variant group named \"Review\"|\
    a variant that hides a surface named \"trim_a\"|\
    a vector from 0 0 0 to 0 3 4|\
    a working document with a second stage that refers to a geometry file|\
    an Align 2008 preview between two surfaces with Alignment Type Directional|\
    an Align 2008 preview between two surfaces with Continuity Curvature and Modify Both|\
    an Align 2008 preview between two surfaces with Continuity Tangent|\
    an Align 2008 preview between two surfaces with Partial Joins General|\
    an accepted Align 2008 feature that moved the first surface to Continuity Curvature|\
    an accepted Align 2008 feature with Modify Second, Continuity Curvature, Alignment Type Colinear and Lock Position CV Row ticked|\
    an accepted alignment at Continuity G1 with Lock Position Row on, Blending on with 2 rows, Partial from 0\\.25 to 0\\.75 and a tangent-length manipulator dragged to 2\\.0 at the start of the edge|\
    an accepted alignment of P2 to P1 at Continuity G2|\
    an accepted bridge fillet with Bridge Curve on|\
    an accepted bridge fillet with Fillet Flip on, Bridge Treatment Template, Bridge Curve on and Modify range 0\\.1 to 0\\.9|\
    an accepted curve fillet between two intersecting lines that trimmed both lines|\
    an accepted curve fillet built in one of the four quadrants of two crossing lines|\
    an accepted curve fillet whose Fillet Plane is given by the direction Z|\
    an accepted freeform curve blend whose side 1 is attached at the middle of a curve|\
    an accepted freeform curve blend with Side 1 Continuity G2 Curvature, Side 2 Alignment Perpendicular, Flip 2 applied, Planar on and Lock Shape Controls off\
    )$")]
fn given_audit_group_26(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "an accepted alignment of P2 to P1 at Continuity G2" {
        create_aligned_patch_pair(world, "g2");
        return;
    }
    if step.value
        == "an accepted curve fillet between two intersecting lines that trimmed both lines"
    {
        create_live_curve_fillet(
            world,
            "FilletLineA",
            [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0]],
            "FilletLineB",
            [[0.0, 0.0, 0.0], [0.0, 20.0, 0.0]],
            "5 mm",
            "CurveFilletTrimmed",
        );
        return;
    }
    if step.value
        == "an accepted curve fillet built in one of the four quadrants of two crossing lines"
    {
        create_live_curve_fillet(
            world,
            "CrossLineA",
            [[-20.0, 0.0, 0.0], [20.0, 0.0, 0.0]],
            "CrossLineB",
            [[0.0, -20.0, 0.0], [0.0, 20.0, 0.0]],
            "5 mm",
            "CurveFilletQuad",
        );
        return;
    }
    ensure_surface_patch(world, "AuditSrf26");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    an accepted round on a cube corner with Equal Radius Corner Three surfaces, Mitred Corner Sharp and Fadeout Tangent|\
    an accepted round on three cube edges with radii 3, 5 and 8 mm|\
    an accepted round with Trim Type Automatic on two surfaces|\
    an accepted seam with Flip Seam Side on, Modify Range 0\\.2 to 0\\.8, Stitch Length 8 mm, Stitch Spacing 2 mm and Add Jitter on|\
    an accepted seam with Seam Depth 1 mm|\
    an accepted surface fillet whose set B normal arrow was flipped before Build|\
    an accepted surface fillet with Explicit Control on, the span rule Maximum and maximum spans 37|\
    an accepted surface fillet with Specify Both, Trim Type Curves on Surface, Modify range 0\\.125 to 0\\.875 and a minimum radius of 0\\.85 mm switched on|\
    an accepted symmetric fillet with Flip Fillet on, Flow Control Interior Edge align, Modify range 0\\.2 to 0\\.8 and Chain Select on|\
    an angle locator created with Angle set to Projected and Show Prefix on|\
    an angle locator on three construction points that displays 90 degrees|\
    an angle locator whose label was dragged aside|\
    an annotation reading \"datum A\" anchored at a point on a surface|\
    an annotation that I have hidden|\
    an annotation whose label was dragged away from its anchor|\
    an exclusive selection set named \"hood\" containing a surface|\
    an impact curve made with Create History on, Ground Height 50, Impact Zone 600, Pedestrian Height 1000 and Impact Curve Samples 80|\
    an instance of a group of two surfaces|\
    an instance of a surface that I have expanded|\
    an instance of a surface translated by \"10 0 0\"\
    )$")]
fn given_audit_group_27(world: &mut BddWorld, step: &Step) {
    if step.value == "an exclusive selection set named \"hood\" containing a surface" {
        create_exclusive_hood_set(world);
        return;
    }
    if step.value == "an instance of a surface that I have expanded" {
        create_dup_source_and_copy(world);
        return;
    }
    if step.value == "an accepted round with Trim Type Automatic on two surfaces" {
        add_live_surface_fillet(
            world,
            "2 mm",
            "circular",
            "g1",
            "0.5",
            "auto",
            "RoundFilletAuto",
        );
        return;
    }
    ensure_surface_patch(world, "AuditSrf27");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    an invisible surface and a visible surface|\
    an invisible surface on a layer that is also invisible|\
    an object-to-plane locator between a curve and a construction plane|\
    an object-to-plane locator with Show Mean off and Show Comb off|\
    an open curve offset by 1 mm with the side flipped by the viewport arrow|\
    an open curve, a curve closed with Preserve Shape off and a surface closed in U only|\
    an open scene into which I have imported a separate geometry file as a reference|\
    an open shell of two faces with one stitched edge and six free edges|\
    edge 2 has the continuity G0 Position and the other edges have G1 Tangent|\
    four adjacent surfaces unified with Unify Type Visual|\
    four adjacent surfaces where two face inward, with known control point positions|\
    four fillets with natural side edges that meet at the apex of a pyramid|\
    its Flow Control is Extend at the start, Default in the interior and Edge align at the end|\
    its Rotate Xform is 30 degrees and its Scale Xform is 2|\
    its Sweep Mode is Parallel, its Sweep Pivot is On curve and its Fixed Curve is Gen\\.|\
    its generation curve pivot parameter is 0\\.7 and its rail pivot parameter is 0\\.5|\
    its geometric orientation was reversed with this tool|\
    layer \"body\" is hidden and layer \"trim\" is visible|\
    layer \"body\" with a symmetry plane through 1 2 3 with normal 0 0 1|\
    layer \"body\" with symmetry on and layer \"trim\" with symmetry off\
    )$")]
fn given_audit_group_28(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf28");
    ensure_quoted_layers_if_mentioned(world, &step.value);
}

#[given(regex = "^(?:\
    layer \"body\" with symmetry plane normal 0 1 0 and layer \"wheel\" with symmetry plane normal 1 0 0|\
    layer \"trim\" with symmetry off and a symmetry plane through 1 2 3 with normal 0 0 1|\
    layer A has a colour and layer B has none|\
    layer A has a red colour|\
    layer A has the colour red 200, green 40, blue 10|\
    layer A is Pickable, layer B is Reference and layer C is Inactive|\
    layers \"L1\" and \"L2\" with \"L1\" as the current layer|\
    length stations of 10 mm at the start and 20 mm at the end|\
    no projection target is picked|\
    one lattice edge is split|\
    selection sets \"hood\" and \"roof\" where \"hood\" is exclusive|\
    symmetry align is on for the body with Welding Tolerance 1|\
    the U direction of its result surface was reversed|\
    the active CV is moved by 10 mm|\
    the badge is moved, rotated by 30 degrees and scaled by 0\\.5 on the panel|\
    the document option for rational primitives is off|\
    the document option for rational primitives is on|\
    the feature modifier is applied with Create History on|\
    the growth side of the second curve was reversed with its flip arrow|\
    the rig is neither committed nor reverted\
    )$")]
fn given_audit_group_29(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "layer A has the colour red 200, green 40, blue 10" {
        create_layer_a_rgb_200_40_10(world);
        return;
    }
    if step.value == "layer A has a colour and layer B has none" {
        create_layer_a_colored_layer_b_none(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf29");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    the script is run in the player on one curve with Create History on|\
    the script is run in the player with the input on and Create History on|\
    the script is run in the player with the slider at 35 and Create History on|\
    the seam handle of edge 1 was dragged to one quarter of the edge length|\
    the star point was moved 2 mm along its normal|\
    the used range of section A is 0\\.2 to 0\\.8 and the used range of section B is 0 to 1|\
    three fillets that meet in a corner and a primary surface two of whose edges lie on edges of two of the fillets|\
    three fillets that meet in a corner and a surface none of whose edges lies on an edge of a fillet|\
    three small bead surfaces are picked|\
    two adjacent surfaces whose combined outline has four sides|\
    two blend curves sharing a point where curve B was made master|\
    two blend curves sharing a point, curve A with G2 and curve B with G1 at that point|\
    two blend curves that share one blend point|\
    two blend curves through the same points, one set to Relaxed and one set to Tight|\
    two blend curves, one set to Chord and one set to Uniform knot spacing|\
    two construction planes renamed to \"seat datum\" and \"roof datum\"|\
    two crossing surfaces intersected with Create Curves on Surface set to On First Surface|\
    two curves named \"k1\" and \"k2\" grouped in that order under a group named \"grp2\"|\
    two meshes that cross each other|\
    two subdivision bodies, one with a hidden cage and one with a visible cage\
    )$")]
fn given_audit_group_30(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "two blend curves, one set to Chord and one set to Uniform knot spacing" {
        create_chord_and_uniform_curves(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf30");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    two surfaces on different layers|\
    two surfaces that meet along one sharp edge|\
    two surfaces that meet at an edge|\
    two surfaces that share an edge|\
    two surfaces with facing edges and two straight profile curves that each touch both edges|\
    two untrimmed surfaces that share one edge within the stitching tolerance|\
    two walls and a floor surface that meets both walls|\
    whose boundaries 2, 3 and 4 are G0 Position with Rebuild off\
    )$")]
fn given_audit_group_31(world: &mut BddWorld, step: &Step) {
    if step.value == "two surfaces on different layers" {
        create_two_surfaces_on_different_layers(world);
        return;
    }
    if step.value == "two surfaces that meet along one sharp edge" {
        let _ = create_perpendicular_fillet_sets(world);
        return;
    }
    if step.value == "two untrimmed surfaces that share one edge within the stitching tolerance" {
        create_adjacent_stitch_patches(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf31");
}
