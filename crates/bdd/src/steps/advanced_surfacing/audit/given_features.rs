// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit Given steps (part 1: features and options, #4405).

use super::super::{
    eval::blackbox::ensure_surface_patch,
    shared::{add_named_feature, create_cv_curve, ensure_part_doc},
};
use super::actions::{
    create_blend_deg5_four_points, create_blend_deg7_saved, create_blend_deg7_uniform_snapped,
};
use super::collections::create_blue_folder_and_uncolored_layer_a;
use super::display_layers::try_given_display_layer;
use super::verify::{ensure_quoted_collections, ensure_quoted_layers_if_mentioned};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given};
use serde_json::json;
#[given(regex = "^(?:\
    Align is active with Continuity G0|\
    Apply Trim-Shrink to Output is off|\
    Auto Update is off|\
    Axis respects surface normals is off|\
    Bridge Fillet is active with Bridge Curve off and Trim Type Off|\
    Circle is active with Periodic Circle on, Degree 5 and Spans 12|\
    Corner Blend is active|\
    Create History is off|\
    Create History is on|\
    Curvature evaluation is active with Create History on|\
    Fitting Objective is Accurate \\(Adaptive\\)|\
    I created layers \"L1\" and \"L2\"|\
    I have centred the pivot with CV Bounding Box|\
    I have zeroed its transforms|\
    Map Max Axis is U 20, V 5|\
    Map Min Axis is U 0, V 0 and Map Max Axis is U 1, V 1|\
    Mapping Type is Arc Length Base|\
    Mapping Type is Parameter Base|\
    Mesh Output is on|\
    Multi-Edge Blend is active with Single surface off\
    )$")]
fn given_audit_group_1(world: &mut BddWorld, step: &Step) {
    if step.value == "Align is active with Continuity G0" {
        ensure_part_doc(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf1");
    ensure_quoted_layers_if_mentioned(world, &step.value);
}

#[given(regex = "^(?:\
    Multi-Surface Draft is active|\
    Panel Gap is active with Create flange on for both sides and Closeout Flanges off|\
    Proportionality Method is Distance|\
    Rail is active with 1 generation curve and 2 rails|\
    Rebuild is off for the rail|\
    Scale target to full axis length is off|\
    Scaling is off|\
    Scaling pivot is off|\
    Square is active and four boundaries are selected|\
    Surface Offset is active with Offset Mode Explicit, degree 3 in U and V and 1 span in U and V|\
    Surface U axis is X and Surface V axis is Y|\
    Surface U axis is X and Surface V axis is Z|\
    Symmetry Plane Align is applied to that end|\
    Symmetry Plane Align is applied with Project For Position off|\
    Type is Exponential with Exponent 1|\
    a 3D curve combined from a plan curve and an elevation curve with Automatic Direction off and a direction set for each curve|\
    a Work Point attached to a surface|\
    a Work Point placed on a surface at u 0\\.25 and v 0\\.625|\
    a bead object and two separate path curves|\
    a bend rig with one target surface bent along a chain of two curves\
    )$")]
fn given_audit_group_2(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf2");
    if step.value.contains("Symmetry Plane Align") {
        super::verify::ensure_quoted_collections(world, "\"SymmetryPlane\"");
    }
}

#[given(regex = "^(?:\
    a blend curve of degree 7 with Uniform knot spacing whose first point is attached to a curve end at G2 and whose last point is free|\
    a blend curve planarized to a construction plane|\
    a blend curve whose blend points are hidden|\
    a blend curve whose degree was set to 7|\
    a blend curve whose first point is attached to a surface edge at G3 and whose last point is attached to a curve at G1|\
    a blend curve whose middle blend point has an edited tangent direction and a tangent length of twice its initial value|\
    a blend curve with a G2 constraint set to parametric curvature|\
    a blend curve with a blend point attached to a curve and set to interpolation Direction|\
    a blend curve with a blend point attached to a curve and set to interpolation Geometry|\
    a blend curve with a blend point attached to a curve and set to interpolation Location|\
    a blend curve with three blend points and a fourth point inserted between the first and the second|\
    a blend point attached to a curve that was slid to the middle of that curve|\
    a blend point set to Directed along world X|\
    a blend point that was attached to a surface and then detached|\
    a border row of 4 cage CVs aligned to a NURBS patch with Projection direction Closest, with history|\
    a canvas plane with Opacity 0\\.5|\
    a closed curve that crosses the XZ plane at two places with symmetric modelling enabled on it|\
    a closed loop of four free curves|\
    a closed shell made of six faces|\
    a closest-point locator between a reference point and a surface that displays 5 mm\
    )$")]
fn given_audit_group_3(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    match step.value.as_str() {
        "a blend curve of degree 7 with Uniform knot spacing whose first point is attached to a curve end at G2 and whose last point is free" =>
        {
            create_blend_deg7_uniform_snapped(world);
        }
        "a blend curve whose degree was set to 7" => create_blend_deg7_saved(world),
        _ => ensure_surface_patch(world, "AuditSrf3"),
    }
}

#[given(regex = "^(?:\
    a closest-point locator created with Length set to Projected|\
    a collar with Width 2\\.5, Spans Per Segment 1 and Periodic off between two picked points of a border|\
    a combine surfaces preview with Show Deviation on|\
    a committed Class-A surface feature built with a tangent tolerance of 0\\.1 degrees|\
    a committed Class-A surface feature driven by upstream curves|\
    a committed Class-A surface feature of a tool that has Flow Control|\
    a committed Class-A surface feature whose result surface had U and V exchanged|\
    a committed accelerated surface built from two curves-on-surface in one set|\
    a committed accelerated surface with Explicit Control on, degree 5, Surface Type Single Surface and Bezier on|\
    a committed accelerated surface with Flow Control Start Edge Align, Interior Default and End Connect|\
    a committed accelerated surface with Length 35 mm, Normal Distance -8 mm, Continuity G3 Curvature and Form Factor 2\\.5|\
    a committed ball corner|\
    a committed ball corner with Explicit Control on, degree 5 for the sides and degree 3 for the pivot direction|\
    a committed ball corner with Lock 4th Edge Ratios off, Start Edge Ratio 0\\.6, End Edge Ratio 0\\.8 and Continuity Curvature|\
    a committed combined surface built with Use Construction Options off and its own tolerances|\
    a committed combined surface with Auto Smooth U on and Max Smoothing Deviation 0\\.5 mm|\
    a committed combined surface with U Degree 5, V Spans 6, CV Guide Edge Edge 1, U Smooth 0\\.3 and Extend U - Edge 1 of 4 mm|\
    a committed corner blend over four fillets with Edge Shape 1 to 4 set to 1\\.0, 0\\.8, 1\\.2 and 0\\.9|\
    a committed corner blend over three fillets and a base surface|\
    a committed corner blend over three fillets with Base Blend Control Shape, the shape lock off, Side A Shape 1\\.5 and Side B Shape 0\\.7\
    )$")]
fn given_audit_group_4(world: &mut BddWorld) {
    ensure_surface_patch(world, "AuditSrf4");
}

#[given(regex = "^(?:\
    a committed corner blend over three fillets with Base Curve Type Freeform, Side A Param 0\\.25 and Side B Param 0\\.4|\
    a committed draft flange on one curve with angle stations of 0 degrees at the start and 10 degrees at the end|\
    a committed draft flange whose Draft Vector Options is Y|\
    a committed draft flange with Crown Mode Proportional, a crown value of 0\\.2 and Crown Flip on|\
    a committed draft flange with Double Sided on and Intersect Flanges on|\
    a committed draft flange with Type Draft, Draft Angle 3 degrees, Length 15 mm, Length Mode Projected, Radial on and Flip Surface on|\
    a committed extrusion of a circle profile along a path curve|\
    a committed extrusion of a closed planar profile with Create Caps Cap Both|\
    a committed extrusion of a closed planar profile with Style Flat, Create Caps Cap Start and Extrude Pivot Component|\
    a committed fillet flange with Modify Range on, start 0\\.1 and end 0\\.8|\
    a committed fillet flange with Show Wall on and Auto Trim on|\
    a committed fillet flange with Variable \"Angle\" and three stations at the start, the middle and the end of the boundary|\
    a committed fillet flange with Variable \"Length\" and three stations at the start, the middle and the end of the boundary|\
    a committed fillet flange with Variable \"Radius\" and three stations at the start, the middle and the end of the boundary|\
    a committed fillet flange with Wall Type Draft, Angle 5 degrees, wall Flip on, Shift Method Flange\\+Fillet, Radius 3 mm, fillet Flip on, Sweep Angle 60 degrees and Length 12 mm|\
    a committed linear array with Plane XZ, Axis 1 Number 4, Spacing 30 mm and Mirror on, and Axis 2 Number 2, Offset 5 mm and Scale 1\\.5|\
    a committed linear array with Scale Position on|\
    a committed multi-edge blend of four surface edges|\
    a committed multi-edge blend whose Edge Split Type is User Defined|\
    a committed multi-edge blend whose Star Point Modification is User Defined\
    )$")]
fn given_audit_group_5(world: &mut BddWorld) {
    ensure_surface_patch(world, "AuditSrf5");
}

#[given(regex = "^(?:\
    a committed multi-edge blend with Seam Continuity G2 Curvature, Shape Factor 1\\.5, Cross Variation on, Inner Curvature on, U Degree 5 and V Degree 5|\
    a committed path array with Position 0, 2 and 0 mm, Rotation 0, 0 and 90 degrees and Incremental Rotation 10, 0 and 0 degrees|\
    a committed path array with Specify Number and Number 7|\
    a committed path array with Specify Spacing, Spacing 20 mm, Start 0\\.1, End 0\\.9, Scale 1\\.1 and Range Fit on|\
    a committed planar surface built from a closed outer loop|\
    a committed planar surface built from an outer loop and an inner loop|\
    a committed profile blend with Explicit Control on, degree 7, Surface Type Single surface, Bezier Surfaces on and Interior Edge Align on|\
    a committed profile blend with Side 1 Continuity G2 Curvature and Side 2 Continuity G0 Position|\
    a committed profile blend with one edge on side 1, one edge on side 2 and two profile curves|\
    a committed profile sweep whose second profile has Scale X 2, Scale Y 0\\.5 and Rotation 15 degrees|\
    a committed profile sweep with Explicit control on, degree 3 in both directions, Rebuild on and Bezier surfaces on|\
    a committed profile sweep with Modify range on and the path range 0\\.25 to 0\\.75|\
    a committed profile sweep with Profile orientation Parallel, Frame travel Parallel and Transition type Local|\
    a committed radial array with Rotate Duplicates on, Fit to Circle on and Center Original off|\
    a committed rail surface built with Curve Segments on|\
    a committed rail surface with 1 generation curve and 1 rail|\
    a committed rail surface with 1 generation curve and 2 rails whose Transform Control is \"Non-proportional scale\"|\
    a committed rail surface with 1 generation curve and 2 rails whose Transform Control is \"Rotate and trim\"|\
    a committed rail surface with 1 generation curve and 2 rails whose Transform Control is \"Rotate no trim\"|\
    a committed rail surface with 1 generation curve and 2 rails whose Transform Control is \"Scale\"\
    )$")]
fn given_audit_group_6(world: &mut BddWorld) {
    ensure_surface_patch(world, "AuditSrf6");
}

#[given(regex = "^(?:\
    a committed revolve about the local Y axis of its profile curve|\
    a committed revolve whose axis is a picked vector object|\
    a committed revolve whose start angle is 30 degrees and whose end angle is 120 degrees|\
    a committed revolve with Sweep Angle 180, Segments 2, Degree 3 and Pitch 5 mm|\
    a committed revolve with Sweep Angle 360, Pitch 0 and Periodic on|\
    a committed square surface|\
    a committed square surface whose boundary 1 is G1 Tangent with Rebuild on|\
    a committed square surface with Blend Type Cubic and the influence factors 0\\.2 and 0\\.5|\
    a committed square surface with Blend Type Cubic, 1-3 Boundary Blend 0\\.3 and 2-4 Boundary Blend 0\\.7|\
    a committed square surface with Insert at Midpoint off|\
    a committed surface array with Primary Rotation on and a rotation per step of 0, 0 and 15 degrees|\
    a committed surface array with Primary Specify Number, Number 6, Start 0\\.1, End 0\\.9, Scale 1\\.2, Offset 2 mm and Stagger on|\
    a committed surface array with Primary Specify Spacing and Spacing 25 mm|\
    a committed surface array with Range Fit on for Primary and off for Secondary|\
    a committed surface array with Secondary Direction Perpendicular, Side Both and Number Per Side 4|\
    a committed tube flange whose Tube Flange Range is on with start 0\\.2 and end 0\\.9|\
    a committed tube flange with Radius 2 mm, tube Flip on, Type Sweep angle, Sweep Angle 60 degrees, flange Flip on and Length 8 mm|\
    a committed tube flange with Variable Radius and the stations 2 mm at the start, 4 mm at the middle and 2 mm at the end of the curve|\
    a committed tubular offset along a closed curve with Trim Type Automatic and Periodic on|\
    a committed tubular offset along a free curve with one intersecting surface picked after the curve\
    )$")]
fn given_audit_group_7(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf7");
}

#[given(regex = "^(?:\
    a committed tubular offset with Surface Groove, Flip on, Radius 3 mm, Tangent Offset 1 mm and Normal Offset -0\\.5 mm|\
    a committed tubular offset with the radius stations 1\\.5 mm at the start, 3 mm at the middle and 1\\.5 mm at the end of the curve|\
    a committed two-section skin whose Crown Mode is Proportional with Crown Value 0\\.5|\
    a committed two-section skin whose Crown Mode is Proportional with Crown Value 0\\.5, Crown Shape 2 and Crown Flip on|\
    a committed two-section skin whose Flow Control Start is Extend and whose Flow Control End is Connect ends|\
    a committed two-section skin with Explicit Control on, degree 5 in U, 2 spans in U and Bezier surfaces on|\
    a committed two-section skin with Modify range on|\
    a conform rig that places a flat badge on a curved panel|\
    a conform rig whose destination is a curve on the curved panel|\
    a construction plane|\
    a construction plane renamed to \"seat datum\"|\
    a construction plane with Visible off|\
    a construction plane with origin 1 2 3 that is tilted about its X axis|\
    a construction vector object and a curve above a curved patch|\
    a control vertex of the free curve is moved by 5 mm after it was added|\
    a corner lattice point is moved|\
    a crease chain modified with Sharpness 3 and Bias 0\\.5|\
    a cross-section group built from 10 picked planes|\
    a cross-section group is applied to a surface and the document was saved and reopened|\
    a cross-section group named \"Body X\" with X sections every 10 mm from -500 mm to 500 mm, curvature scale 2 and 20 curvature samples\
    )$")]
fn given_audit_group_8(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf8");
    ensure_quoted_collections(world, &step.value);
}

#[given(regex = "^(?:\
    a cross-section group with X sections every 10 mm and automatic range on|\
    a cross-section group with X sections every 10 mm, Y sections every 20 mm and Z sections disabled|\
    a cross-section group with radial planes enabled and the axis-aligned sections disabled|\
    a curvature comb whose range is limited to Start 0\\.25 and End 0\\.75|\
    a curvature comb with Auto Scale off and a scale value of 5|\
    a curvature comb with Plot Value Radius, Samples 40 and Display Comb|\
    a curvature evaluation created with Curvature Type Mean, Curvature Value 0\\.02 and Subdivisions 5|\
    a curve above a curved patch and Create set to Curves|\
    a curve above a subdivision body|\
    a curve created in an active construction plane and scaled by 2 along the X axis of that plane|\
    a curve crossed by a cutting curve at a quarter of its parameter range|\
    a curve end made tangent to a surface with keep tangent length on|\
    a curve is added as a constraint|\
    a curve near a curved patch and Vector Options set to Normal|\
    a curve offset by 1 mm with Curve Break Connection Circular, Curve Cutting Radius 2 mm and Curve Loop Cutting off|\
    a curve offset by 5 mm with Offset Measure Chordal Length, Both Sides on, Cut Curve Loops on and Blend G2|\
    a curve offset created with Deviation Tolerance 0\\.1 mm and Min\\. Span Length 0\\.1 mm|\
    a curve on layer \"L1\"|\
    a curve projected normal to a mesh, with history|\
    a curve projected onto a mesh along a direction vector, with history\
    )$")]
fn given_audit_group_9(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "a curve above a curved patch and Create set to Curves" {
        add_named_feature(
            world,
            "networkSurface",
            json!({
                "uCurves": [
                    [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                    [[0.0, 5.0, 0.0], [5.0, 5.0, 0.0], [10.0, 5.0, 0.0]],
                    [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
                ]
            }),
            "ProjPatch",
        );
        create_cv_curve(
            world,
            "ProjSourceCurve",
            &[
                [2.0, 2.0, 5.0],
                [4.0, 4.0, 5.0],
                [6.0, 6.0, 5.0],
                [8.0, 8.0, 5.0],
            ],
        );
        return;
    }
    ensure_surface_patch(world, "AuditSrf9");
    ensure_quoted_layers_if_mentioned(world, &step.value);
}

#[given(regex = "^(?:\
    a curve projected onto a surface along a picked construction vector|\
    a curve rebuilt with Rebuild Type Match Knots against a reference curve, with history|\
    a curve that is templated and invisible|\
    a curve that spans the XZ plane with symmetric modelling enabled on it|\
    a curve trimmed by a cutting curve, with the part from its start to the crossing kept|\
    a curve trimmed with Trim Type Range, Segment on and Display Original Template|\
    a curve whose CVs span 0 to 100 in X with both pivots at the origin|\
    a curve whose end lies near the symmetry plane|\
    a curve-on-surface on a patch|\
    a curve-to-curve locator created with Length Projected in the top view|\
    a curve-to-curve locator that reports a minimum near 0 mm and a maximum near 2 mm|\
    a curve-to-curve locator whose maximum label was dragged aside|\
    a curve-to-curve locator whose range is limited to Start 0\\.25 and End 0\\.75|\
    a curve-to-curve locator with Show Mean on and Show Comb off|\
    a curve-to-surface locator on a curve lying near a surface|\
    a curve-to-surface locator with Show Mean on and Show Comb off|\
    a curved panel with sections perpendicular to X every 10 mm between -500 and 500 mm|\
    a degree 5 blend curve with four blend points|\
    a deviation locator placed at the middle of a curve|\
    a deviation locator whose label was dragged aside\
    )$")]
fn given_audit_group_10(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "a degree 5 blend curve with four blend points" {
        create_blend_deg5_four_points(world);
        return;
    }
    ensure_surface_patch(world, "AuditSrf10");
}

#[given(regex = "^(?:\
    a diameter locator on a circle of radius 10 mm|\
    a disposable scene contains a surface patch and a profile curve that touches a free edge of the patch|\
    a disposable surface patch is open|\
    a distance locator between two construction points 50 mm apart|\
    a distance locator created with Length set to Projected and Show Prefix on|\
    a distance locator from a point on a curve to a point on a surface|\
    a distance locator renamed to \"wheelbase\"|\
    a distance locator whose label was dragged aside|\
    a distance measurement that I have made invisible|\
    a document with one referenced file|\
    a document with one referenced file that has been moved away on disk|\
    a draft flange preview on two curves|\
    a feature modifier result made with Keep Continuity on at G2, Min\\. Degree 5 and Vector Options X|\
    a feature modifier result made with Scale in U 2, Slide in V 0\\.25, Mirror on, Flip Side on and one Rotation step of \\+90 degrees|\
    a fillet flange preview with Create Flange on|\
    a fit to a scan mesh with Projection direction Surface Normal, Proximity limit 0, Match Surface off, U degree 3, V degree 1, U spans 1 and V spans 1|\
    a flat badge and a mesh of a curved panel|\
    a folder set to Reference that contains a Pickable layer A|\
    a folder that contains layers A and B, and layer C outside it|\
    a folder that contains layers A, B and C in the order B, A, C\
    )$")]
fn given_audit_group_11(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    ensure_surface_patch(world, "AuditSrf11");
}

#[given(regex = "^(?:\
    a folder with a blue colour that contains layer A without a colour|\
    a folder with no layers in it|\
    a free Work Point at 100 50 0 and a Work Point attached to a curve|\
    a free curve and Offset Mode Explicit with Degree 3 and Spans 1|\
    a free curve whose end lies near the end of a second free curve|\
    a freeform curve blend preview with Blend Control Shape, Side 1 Shape 2\\.0 and Side 2 Shape 0\\.5|\
    a full keypoint ellipse with half axes 50 mm and 30 mm|\
    a gap check locator made with Check Radius 25, Samples 30 and Show Min Gap off\
    )$")]
fn given_audit_group_12(world: &mut BddWorld, step: &Step) {
    if try_given_display_layer(world, &step.value) {
        return;
    }
    if step.value == "a folder with a blue colour that contains layer A without a colour" {
        create_blue_folder_and_uncolored_layer_a(world);
        return;
    }
    if step.value == "a free curve whose end lies near the end of a second free curve" {
        create_cv_curve(
            world,
            "FreeCrvRef",
            &[
                [10.0, 0.0, 0.0],
                [13.0, 1.0, 0.0],
                [16.0, 1.0, 0.0],
                [20.0, 0.0, 0.0],
            ],
        );
        create_cv_curve(
            world,
            "FreeCrv1",
            &[
                [0.0, 0.0, 0.0],
                [3.0, 1.0, 0.0],
                [6.0, 1.0, 0.0],
                [9.5, 0.2, 0.0],
            ],
        );
        return;
    }
    ensure_surface_patch(world, "AuditSrf12");
}
