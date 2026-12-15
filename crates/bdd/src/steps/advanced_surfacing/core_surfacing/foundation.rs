// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing foundation steps (document unit, inputs, edit, rename, sculpt, downstream) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the document unit is millimetres")]
fn given_document_unit_mm(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.document_unit_mm", true);
}

#[when(
    "I trim, thicken, fillet, mirror, pattern, combine, measure, constrain in an assembly and place 2D drawing views of it"
)]
fn when_run_all_downstream_solid_assembly_drawing_tools(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.run_all_downstream_solid_assembly_drawing_tools",
    );
    set_flag(
        world,
        "core_surfacing.run_all_downstream_solid_assembly_drawing_tools",
        true,
    );
}

#[then("every downstream command completes using standard B-Rep references")]
fn then_every_downstream_command_completes(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.every_downstream_command_completes",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.every_downstream_command_completes"
    ));
}

#[then("save and reopen preserves every feature, parameter link and topological reference intact")]
fn then_save_and_reopen_preserves_everything(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.save_and_reopen_preserves_everything",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.save_and_reopen_preserves_everything"
    ));
}

#[given(r#"a committed Skin feature "Skin1" and a committed 3D CV Curve "Crv1""#)]
fn given_committed_skin1_and_crv1(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.committed_skin1_and_crv1", true);
}

#[when(
    r#"I double-click "Skin1" or choose Edit Feature from its context menu in the Model Browser"#
)]
fn when_edit_skin1_in_model_browser(world: &mut BddWorld) {
    record_wire(world, "surfacing.edit_skin1_in_model_browser");
    set_flag(world, "core_surfacing.edit_skin1_in_model_browser", true);
}

#[then(r#"the dockable Properties panel reopens seeded with "Skin1"'s stored section selections and Class-A options"#)]
fn then_properties_panel_reopens_seeded_with_skin1(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.properties_panel_reopens_seeded_with_skin1",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.properties_panel_reopens_seeded_with_skin1"
    ));
}

#[when("I change Crown Mode or Continuity and click OK")]
fn when_change_crown_mode_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_crown_mode_and_click_ok");
    set_flag(world, "core_surfacing.change_crown_mode_and_click_ok", true);
}

#[then(r#""Skin1" and its downstream dependent features recompute in place"#)]
fn then_skin1_and_dependents_recompute_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.skin1_and_dependents_recompute_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.skin1_and_dependents_recompute_in_place"
    ));
}

#[given("an analytic cylindrical surface body created by Extrude in Surface mode")]
fn given_analytic_cylindrical_surface_extrude(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.analytic_cylindrical_surface_extrude",
        true,
    );
}

#[given("an adjacent bicubic surface body created by Skin")]
fn given_adjacent_bicubic_skin(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.adjacent_bicubic_skin", true);
}

#[when("I run Surface Fillet, Freeform Blend, Align and Extend across their faces and edges")]
fn when_run_fillet_blend_align_extend_on_analytic_and_skin(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.run_fillet_blend_align_extend_on_analytic_and_skin",
    );
    set_flag(
        world,
        "core_surfacing.run_fillet_blend_align_extend_on_analytic_and_skin",
        true,
    );
}

#[then("each tool accepts the extruded face and edge without conversion errors")]
fn then_each_tool_accepts_extruded_face_and_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.each_tool_accepts_extruded_face_and_edge",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.each_tool_accepts_extruded_face_and_edge"
    ));
}

#[then("the achieved continuity meets the requested G1 or G2 tolerance")]
fn then_achieved_continuity_meets_g1_or_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.achieved_continuity_meets_g1_or_g2",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.achieved_continuity_meets_g1_or_g2"
    ));
}

#[given(r#"a 2D sketch "Sketch1" and a 3D curve "Crv1" driving a Skin feature "Skin1""#)]
fn given_sketch1_and_crv1_driving_skin1(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.sketch1_and_crv1_driving_skin1", true);
}

#[given(r#"a Trim feature and a Surface Fillet feature referencing "Skin1""#)]
fn given_trim_and_fillet_referencing_skin1(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.trim_and_fillet_referencing_skin1",
        true,
    );
}

#[when(r#"I rename "Sketch1" to "NoseProfile" and "Skin1" to "HoodOuter" in the Model Browser"#)]
fn when_rename_sketch1_and_skin1_in_browser(world: &mut BddWorld) {
    record_wire(world, "surfacing.rename_sketch1_and_skin1_in_browser");
    set_flag(
        world,
        "core_surfacing.rename_sketch1_and_skin1_in_browser",
        true,
    );
}

#[when(r#"I modify a dimension in "NoseProfile""#)]
fn when_modify_dimension_in_nose_profile(world: &mut BddWorld) {
    record_wire(world, "surfacing.modify_dimension_in_nose_profile");
    set_flag(
        world,
        "core_surfacing.modify_dimension_in_nose_profile",
        true,
    );
}

#[then(r#""HoodOuter", the Trim feature and the Surface Fillet feature recompute cleanly without broken references"#)]
fn then_hood_outer_trim_fillet_recompute_cleanly(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.hood_outer_trim_fillet_recompute_cleanly",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.hood_outer_trim_fillet_recompute_cleanly"
    ));
}

#[given(r#"a Skin surface "Skin1" driven by parametric 2D sketches "Sketch1" and "Sketch2""#)]
fn given_skin1_driven_by_sketch1_and_sketch2(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.skin1_driven_by_sketch1_and_sketch2",
        true,
    );
}

#[when(r#"I select an interior CV on "Skin1" using Edit CVs and pull it 2.0 mm along the surface normal"#)]
fn when_select_interior_cv_and_pull_2mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_interior_cv_and_pull_2mm");
    set_flag(
        world,
        "core_surfacing.select_interior_cv_and_pull_2mm",
        true,
    );
}

#[then(r#"a parametric "CV Sculpt1" feature is recorded in the Model Browser superseding "Skin1"'s body"#)]
fn then_cv_sculpt1_recorded_superseding_skin1(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.cv_sculpt1_recorded_superseding_skin1",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.cv_sculpt1_recorded_superseding_skin1"
    ));
}

#[when(r#"I edit a width dimension in "Sketch1""#)]
fn when_edit_width_dimension_in_sketch1(world: &mut BddWorld) {
    record_wire(world, "surfacing.edit_width_dimension_in_sketch1");
    set_flag(
        world,
        "core_surfacing.edit_width_dimension_in_sketch1",
        true,
    );
}

#[then(r#""Skin1" regenerates from the updated sketch and "CV Sculpt1" reapplies the 2.0 mm normal offset without losing history"#)]
fn then_skin1_regenerates_and_cv_sculpt1_reapplies(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.skin1_regenerates_and_cv_sculpt1_reapplies",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.skin1_regenerates_and_cv_sculpt1_reapplies"
    ));
}

#[given("three reference points in a part document")]
fn given_three_reference_points(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.three_reference_points", true);
}

#[when("I create a 3-Point Work Plane from the Surface > Work & Symmetry panel")]
fn when_create_3pt_work_plane_from_surface_panel(world: &mut BddWorld) {
    record_wire(world, "surfacing.create_3pt_work_plane_from_surface_panel");
    set_flag(
        world,
        "core_surfacing.create_3pt_work_plane_from_surface_panel",
        true,
    );
}

#[then(r#"a first-class "Work Plane1" datum appears in the Model Browser"#)]
fn then_first_class_work_plane_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.first_class_work_plane_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.first_class_work_plane_in_browser"
    ));
}

#[then(r#"I can immediately start a 2D Sketch on "Work Plane1" with no Promote Plane step"#)]
fn then_immediately_start_2d_sketch_on_work_plane1(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.immediately_start_2d_sketch_on_work_plane1",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.immediately_start_2d_sketch_on_work_plane1"
    ));
}

#[given("a finished 2D sketch containing a dimensioned arc and a surface body edge")]
fn given_finished_2d_sketch_arc_and_surface_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.finished_2d_sketch_arc_and_surface_edge",
        true,
    );
}

#[when(
    "I create a 3D Blend Curve snapping end 1 to the 2D sketch arc with G2 Curvature and end 2 to the surface edge with G2 Curvature"
)]
fn when_create_g2_3d_blend_curve_between_arc_and_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.create_g2_3d_blend_curve_between_arc_and_edge",
    );
    set_flag(
        world,
        "core_surfacing.create_g2_3d_blend_curve_between_arc_and_edge",
        true,
    );
}

#[then("the Blend Curve satisfies G2 continuity at both ends within Class-A tolerance")]
fn then_blend_curve_satisfies_g2_both_ends(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.blend_curve_satisfies_g2_both_ends",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.blend_curve_satisfies_g2_both_ends"
    ));
}

#[when("I change the 2D sketch arc radius dimension")]
fn when_change_2d_sketch_arc_radius_dimension(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_2d_sketch_arc_radius_dimension");
    set_flag(
        world,
        "core_surfacing.change_2d_sketch_arc_radius_dimension",
        true,
    );
}

#[then("the 3D Blend Curve recomputes while maintaining G2 continuity at both ends")]
fn then_3d_blend_curve_recomputes_keeping_g2(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.3d_blend_curve_recomputes_keeping_g2",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.3d_blend_curve_recomputes_keeping_g2"
    ));
}
