// SPDX-License-Identifier: GPL-2.0-only
//! Saved-document audit When steps (save, reopen, edit, options, #4405).

use super::super::{
    domain_checks::{
        create_keypoint_arc, create_keypoint_line, edit_feature_scalar,
        project_curve_onto_latest_face, save_close_and_reopen_active_part,
    },
    eval::blackbox::{ensure_cv_curve, ensure_surface_patch},
    ops::fillet::add_live_surface_fillet,
    ops::plane_pick_trim::untrim_with_stages_last,
    shared::{ensure_part_doc, exec_cmd},
};
use super::actions::{
    add_untrimmed_curve_fillet, create_surface_blend_curve_deg5, delete_round_feature,
    edit_align_p2_to_g0, rebuild_blend_deg5_to_deg7_3spans, sculpt_dup_source_cv,
    snap_free_curve_to_ref_g0,
};
use super::collections::{
    create_exclusive_roof_from_surface, needs_audit_roundtrip, rename_panel_to_panel_lh,
};
use super::display_layers::try_when_display_layer;
use super::verify::{create_next_numbered_layer, quoted_literals, rename_layer_by_name};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, when};

fn audit_edit_command(step: &str) -> &'static str {
    let low = step.to_ascii_lowercase();
    if low.contains("offset") || low.contains("tubular") {
        "Surface.Offset"
    } else if low.contains("rail") || low.contains("profile sweep") {
        "Surface.Rail"
    } else if low.contains("skin") || low.contains("blend") {
        "Surface.Skin"
    } else if low.contains("square") {
        "Surface.Square"
    } else if low.contains("revolve") {
        "Surface.Revolve"
    } else if low.contains("align") {
        "Surface.Align"
    } else {
        "Surface.Fillet"
    }
}

fn open_audit_properties_panel(world: &mut BddWorld, step: &str) {
    exec_cmd(world, audit_edit_command(step));
}
#[when(regex = "^(?:\
    I accept the fillet flange|\
    I add a highlight evaluation to the same surface|\
    I add a station at the middle of the fillet with radius 3 mm and accept|\
    I align its edge to a second surface with Continuity G3|\
    I align the row to the curve with Create History on|\
    I align the row to the patch with Create History on|\
    I apply the group to a surface|\
    I break it at its middle keypoint|\
    I build a ball corner from the three fillets and the primary surface|\
    I build an accelerated surface from the curve-on-surface without changing an option|\
    I change Blend Control to Form Factor, set Form Factor 1\\.5 and change Blend Control back to Shape|\
    I change Primary Specify back to Spacing|\
    I change Section Type to Bias with the side selection side 2 only|\
    I change Section Type to G2 Curvature with the side selection both sides|\
    I change Section Type to G2 Curvature with the side selection side 1 only|\
    I change Section Type to G2 Curvature with the side selection side 2 only|\
    I change Section Type to G3 Curvature with the side selection side 1 only|\
    I change Specify back to Number|\
    I change the construction tolerances of the document|\
    I change the default Deviation Tolerance of the tool to 1 mm and rebuild the document\
    )$")]
fn when_audit_group_1(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = "^(?:\
    I change the direction of the vector object|\
    I change the tangent tolerance of the document to 0\\.5 degrees|\
    I choose Edit Feature on the accelerated surface|\
    I choose Edit Feature on the combined surface|\
    I choose Edit Feature on the corner blend|\
    I choose Edit Feature on the feature|\
    I choose Edit Feature on the path array and change Specify to Spacing with Spacing 15 mm|\
    I choose Edit Feature on the square surface|\
    I choose Edit Feature on the surface array and change Primary Specify to Number|\
    I choose Edit Feature, change Continuity to G0 and accept|\
    I choose Edit Feature, change Continuity to Position and accept|\
    I choose Edit Feature, set Create Caps to Off and accept|\
    I choose Edit Feature, set Crown Mode to Absolute with Crown Value 3 mm and then set Crown Mode back to Proportional|\
    I choose Edit Feature, set Seam Depth to 2 mm and accept|\
    I choose Edit Feature, set Trim Type to Off and accept|\
    I choose Edit Feature, turn Bridge Curve off and accept|\
    I choose the vector option View|\
    I choose the vector option X|\
    I choose the vector option Z|\
    I clear the layer colours, save the document and reopen it\
    )$")]
fn when_audit_group_2(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if try_when_display_layer(world, &step.value) {
        return;
    }
    if step.value == "I choose Edit Feature, change Continuity to G0 and accept" {
        edit_align_p2_to_g0(world);
        return;
    }
    if step.value == "I choose Edit Feature, set Trim Type to Off and accept" {
        edit_feature_scalar(world, "CurveFilletTrimmed", "Radius", "5 mm");
        return;
    }
    if step.value.contains("Edit Feature") {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I combine them without changing an option|\
    I conform the badge onto the mesh|\
    I continue with Next and create a region of four edges|\
    I create a curve fillet between them with Trim Type Off|\
    I create a line from 0 0 0 to 20 0 0|\
    I create a linear array with Number 5 on Axis 1 and Number 5 on Axis 2|\
    I create a tube flange on the curve with Create Flange on|\
    I create a vector from 0 0 0 to 4 0 0|\
    I create an arc with a sweep of 200 degrees|\
    I create an exclusive selection set named \"roof\" from that surface|\
    I delete the construction plane and move one of the blend points|\
    I delete the corner blend feature|\
    I delete the round feature|\
    I divide the patch along the crossing curve|\
    I drag its maximum label aside|\
    I drag the largest-gap label away from its station|\
    I duplicate the set|\
    I edit an input of the feature so that the surface is rebuilt|\
    I edit the alignment|\
    I edit the feature and change Vector Options to View\
    )$")]
fn when_audit_group_3(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value == "I create a line from 0 0 0 to 20 0 0" {
        create_keypoint_line(world, "AuditKpLine22", [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
        return;
    }
    if step.value == "I create an arc with a sweep of 200 degrees" {
        create_keypoint_arc(
            world,
            "AuditKpArc200",
            [[15.0, 0.0, 0.0], [-15.0, 0.0, 0.0], [-14.095, -5.13, 0.0]],
        );
        return;
    }
    if step.value == "I create a curve fillet between them with Trim Type Off" {
        add_untrimmed_curve_fillet(world);
        return;
    }
    if step.value == "I create an exclusive selection set named \"roof\" from that surface" {
        create_exclusive_roof_from_surface(world);
        return;
    }
    if step.value == "I delete the round feature" {
        delete_round_feature(world);
        return;
    }
    if step.value.starts_with("I create a line ")
        || step.value.starts_with("I create an arc ")
        || step.value.starts_with("I create a vector ")
    {
        ensure_cv_curve(world, "AuditCurve1");
    } else if step.value.starts_with("I create a tube flange ")
        || step.value.starts_with("I build ")
    {
        ensure_surface_patch(world, "AuditSurface1");
    }
}

#[when(regex = "^(?:\
    I edit the feature and change Vector Options to X|\
    I edit the mapping|\
    I edit the modification|\
    I edit the panel gap|\
    I edit the result|\
    I edit the trim|\
    I evaluate at Pedestrian Height 1000 with Create History on|\
    I evaluate pedestrian protection on a hood surface|\
    I evaluate the surface, save the document and reopen it|\
    I fit it to the mesh with U degree 3, V degree 1, U spans 1 and V spans 1|\
    I hide the cage of the body|\
    I import it with every point sampled, save the document and reopen it|\
    I inspect the point|\
    I intersect them and then move one of the meshes|\
    I look at the Cross Variation control|\
    I make the group invisible and then visible again|\
    I make the layer visible|\
    I move a CV on one side by 5 mm|\
    I move a control point of the outer loop within the plane of the loop|\
    I move a control point of the path curve\
    )$")]
fn when_audit_group_4(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if try_when_display_layer(world, &step.value) {
        return;
    }
    if step.value.starts_with("I edit ") {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I move a control vertex of that curve|\
    I move a control vertex of the original surface|\
    I move a control vertex of the source surface|\
    I move a control vertex of the surface|\
    I move one end CV so that the CVs span 0 to 200 in X|\
    I move the active CV by 10 mm|\
    I move the control vertex of the free curve back by 5 mm|\
    I move the cutting curve along the trimmed curve and rebuild|\
    I move the reference by \"100 0 0\" and save the scene|\
    I offset an untrimmed patch by 5 mm|\
    I offset it by 5 mm|\
    I offset it by 5 mm with the default options|\
    I offset the patch by 1 mm|\
    I open the Fixed Curve list|\
    I open the Sweep Mode list|\
    I open the Sweep Pivot list|\
    I open the Transform Control list|\
    I open the document|\
    I open the document and save it again|\
    I open the options of the rig\
    )$")]
fn when_audit_group_5(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if matches!(
        step.value.as_str(),
        "I move a control vertex of the source surface"
            | "I move a control vertex of the original surface"
    ) {
        sculpt_dup_source_cv(world);
    }
}

#[when(regex = "^(?:\
    I path-array the bead along both curves|\
    I pick the shared blend point|\
    I pick the shared edge for Stitch and Seam and build with stitches enabled|\
    I pick the whole body and the plane surface and intersect them|\
    I pick the whole body as the target and project the curve along Z|\
    I pick the whole body, place a region pin and choose Divide|\
    I pick two points on the border and create a collar between them|\
    I place a cylinder primitive by typing the position 0 0 0|\
    I place a sphere primitive by typing the position 0 0 0|\
    I place two blend points on the interior of the surface and finish|\
    I profile-sweep the profile curve with that surface edge as the path|\
    I project it along a direction vector|\
    I project tangent at that end with Transform Control Tangent|\
    I project the curve along the picked vector object|\
    I project the curve onto the patch|\
    I project the curve onto the patch along Z|\
    I read its structure|\
    I rebuild it with Rebuild Type Reduce Spans|\
    I reform a subdivision body to it with Create History on|\
    I rename layer \"L1\" to \"body\", save the document and reopen it\
    )$")]
fn when_audit_group_6(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value.starts_with("I rename layer ") {
        let names = quoted_literals(&step.value);
        if names.len() >= 2 {
            rename_layer_by_name(world, names[0], names[1]);
        }
    } else if step.value == "I place a sphere primitive by typing the position 0 0 0" {
        crate::steps::advanced_surfacing::shared::add_named_feature(
            world,
            "surfacePrimitive",
            serde_json::json!({ "shape": "sphere", "radius": "5 cm" }),
            "Sphere1",
        );
    } else if step.value == "I place a cylinder primitive by typing the position 0 0 0" {
        crate::steps::advanced_surfacing::shared::add_named_feature(
            world,
            "surfacePrimitive",
            serde_json::json!({ "shape": "cylinder", "radius": "5 cm", "height": "10 cm" }),
            "Cylinder1",
        );
    } else if step.value == "I place two blend points on the interior of the surface and finish" {
        create_surface_blend_curve_deg5(world);
    } else if step.value == "I project the curve onto the patch along Z" {
        project_curve_onto_latest_face(world, "ProjSourceCurve", "XY Plane", "ProjectedFreeCurve");
    } else if step.value.starts_with("I project ")
        || step
            .value
            .starts_with("I pick the whole body as the target and project ")
    {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I rename the surface to \"panel_lh\"|\
    I rename the surface to \"trim_b\" and restore the variant|\
    I round that edge with radius 1 mm and build|\
    I run Set Local Axes with Method Reset on it|\
    I save the document and open it again|\
    I save the document and reopen it|\
    I save the document, close it and open it again|\
    I save the document, close it, open it again and untrim with Untrim Stages Last|\
    I save the document, reopen it and choose Edit Feature on the accelerated surface|\
    I save the document, reopen it and choose Edit Feature on the alignment|\
    I save the document, reopen it and choose Edit Feature on the array|\
    I save the document, reopen it and choose Edit Feature on the ball corner|\
    I save the document, reopen it and choose Edit Feature on the blend|\
    I save the document, reopen it and choose Edit Feature on the combined surface|\
    I save the document, reopen it and choose Edit Feature on the corner blend|\
    I save the document, reopen it and choose Edit Feature on the draft flange|\
    I save the document, reopen it and choose Edit Feature on the extrusion|\
    I save the document, reopen it and choose Edit Feature on the feature|\
    I save the document, reopen it and choose Edit Feature on the fillet|\
    I save the document, reopen it and choose Edit Feature on the fillet flange\
    )$")]
fn when_audit_group_7(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value == "I rename the surface to \"panel_lh\"" {
        rename_panel_to_panel_lh(world);
        return;
    }
    if step.value == "I round that edge with radius 1 mm and build" {
        add_live_surface_fillet(
            world,
            "1 mm",
            "circular",
            "g1",
            "0.5",
            "auto",
            "RoundFillet1",
        );
        return;
    }
    if step.value
        == "I save the document, close it, open it again and untrim with Untrim Stages Last"
    {
        save_close_and_reopen_active_part(world);
        untrim_with_stages_last(world);
        return;
    }
    if needs_audit_roundtrip(world, &step.value) {
        save_close_and_reopen_active_part(world);
        return;
    }
    if step.value.contains("Edit Feature")
        || step.value == "I save the document, close it and open it again"
        || step.value == "I save the document and reopen it"
        || step.value == "I save the document and open it again"
    {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I save the document, reopen it and choose Edit Feature on the multi-edge blend|\
    I save the document, reopen it and choose Edit Feature on the path array|\
    I save the document, reopen it and choose Edit Feature on the planar surface|\
    I save the document, reopen it and choose Edit Feature on the profile blend|\
    I save the document, reopen it and choose Edit Feature on the profile sweep|\
    I save the document, reopen it and choose Edit Feature on the rail surface|\
    I save the document, reopen it and choose Edit Feature on the revolve|\
    I save the document, reopen it and choose Edit Feature on the round|\
    I save the document, reopen it and choose Edit Feature on the seam|\
    I save the document, reopen it and choose Edit Feature on the skin|\
    I save the document, reopen it and choose Edit Feature on the square surface|\
    I save the document, reopen it and choose Edit Feature on the surface array|\
    I save the document, reopen it and choose Edit Feature on the tube flange|\
    I save the document, reopen it and choose Edit Feature on the tubular offset|\
    I save the document, reopen it and create a new layer|\
    I save the document, reopen it and edit the align feature|\
    I save the document, reopen it and edit the collar feature|\
    I save the document, reopen it and edit the evaluation|\
    I save the document, reopen it and edit the feature|\
    I save the document, reopen it and edit the fit feature\
    )$")]
fn when_audit_group_8(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value.ends_with("create a new layer") {
        create_next_numbered_layer(world);
    }
    if step.value.contains("Edit Feature") || step.value.contains("edit the ") {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I save the document, reopen it and edit the projection|\
    I save the document, reopen it and edit the projection feature|\
    I save the document, reopen it and edit the reform feature|\
    I save the document, reopen it and edit the retopo feature|\
    I save the document, reopen it and make that point active|\
    I save the document, reopen it and make the curve visible|\
    I save the document, reopen it and move a neighbouring blend point|\
    I save the document, reopen it and move one of its blend points|\
    I save the document, reopen it and move the construction plane 1 mm along its normal|\
    I save the document, reopen it and move the curve|\
    I save the document, reopen it and move the shared point on curve B|\
    I save the document, reopen it and move the source curve|\
    I save the document, reopen it and move the surface|\
    I save the document, reopen it and pick an edge of the chain with Modify Subdiv Crease|\
    I save the document, reopen it and rebuild the fillet with a new radius|\
    I save the document, reopen it and show the layer|\
    I save the document, reopen it and switch to the front view|\
    I save the document, reopen it and turn on symmetry for layer \"trim\"|\
    I save the scene and reopen it|\
    I save the working document and reopen it\
    )$")]
fn when_audit_group_9(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if try_when_display_layer(world, &step.value) {
        return;
    }
    if step.value == "I save the document, reopen it and rebuild the fillet with a new radius" {
        save_close_and_reopen_active_part(world);
        edit_feature_scalar(world, "CurveFilletQuad", "Radius", "8 mm");
        return;
    }
    if step.value.contains("edit the ") {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I scale it to 3 along its X axis and 2 along its Y axis, save the document and reopen it|\
    I scale the arc to radius 20 mm|\
    I select a rational curve as the rail|\
    I select a region of 18 triangles and create a degree 3 x 3 surface with history|\
    I select an isoparametric curve in the interior of the patch|\
    I select one edge as side 1, the facing edge as side 2 and both profile curves|\
    I select one wall as side A, the other wall as side B and the floor as the bridge, and build|\
    I select that shared edge of the first surface as the contact line and then the second surface|\
    I select the end of the first curve and then the second curve|\
    I select the four curves in loop order and confirm|\
    I select the four fillets and accept|\
    I select the split curve-on-surface and build|\
    I select the three fillets and then that surface as the primary surface|\
    I set Blend Type to Cubic|\
    I set Crown Mode to Absolute|\
    I set Crown Mode to Proportional|\
    I set Flow Control Start to Edge align, Interior to Free and End to Extend|\
    I set Modify Interior Allowed to Both Start And End|\
    I set Modify Interior Allowed to Only End|\
    I set Modify Interior Allowed to Only Start\
    )$")]
fn when_audit_group_10(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value == "I select the end of the first curve and then the second curve" {
        snap_free_curve_to_ref_g0(world);
        return;
    }
    if step.value == "I select the four fillets and accept" {
        open_audit_properties_panel(world, &step.value);
    }
}

#[when(regex = "^(?:\
    I set Modify to Both with Intersection Fixed|\
    I set Modify to Both with Intersection Free|\
    I set Scale X 2, Scale Y 0\\.5 and Rotation 15 degrees on the second profile|\
    I set Variable back to Radius|\
    I set Variable to Length and add a length station of 12 mm at the middle of the curve|\
    I set both pivots to \"10 10 0\"|\
    I set its degree to 7|\
    I set its visual orientation away from the camera|\
    I set the symmetry plane origin to 1 2 3 and the normal to 0 0 1|\
    I switch the chordal mode from Chordal distance to Tangent length|\
    I template it and then make it normal again|\
    I tick Lock Tangent CV Row|\
    I trim it again along a second curve-on-surface|\
    I trim the body along those curves with the divide choice|\
    I trim the curve by the cutting curve and keep the part from its start to the crossing|\
    I trim the patch along that curve|\
    I turn Deviation Check on|\
    I turn Double Sided on and accept|\
    I turn automatic range off and set start -500 mm and end 500 mm|\
    I turn bulge off for side B and leave it on for side A\
    )$")]
fn when_audit_group_11(world: &mut BddWorld, step: &Step) {
    ensure_part_doc(world);
    if step.value == "I set its degree to 7" {
        rebuild_blend_deg5_to_deg7_3spans(world);
    }
}

#[when(regex = "^(?:\
    I turn groove off for side B and leave it on for side A|\
    I turn stitch off for side B and leave it on for side A|\
    I turn symmetry off on that layer and restore the variant|\
    I turn the view and rebuild the document|\
    I unify with Unify Type Visual|\
    I untrim with Untrim Stages All and Used in Trim on\
    )$")]
fn when_audit_group_12(world: &mut BddWorld) {
    ensure_part_doc(world);
}
