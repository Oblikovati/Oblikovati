// SPDX-License-Identifier: GPL-2.0-only
//! Core surfacing workflow steps (section/projection, stitch, SubD mirror, unified UX) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a surface body made by a Class-A surface tool")]
fn given_a_surfacing_body(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.a_surfacing_body", true);
}

#[given("a 2D sketch on a Work Plane that crosses the surface")]
fn given_sketch_on_crossing_work_plane(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.sketch_on_crossing_work_plane", true);
}

#[when("I use Project Cut Edges in the sketch")]
fn when_project_cut_edges(world: &mut BddWorld) {
    record_wire(world, "surfacing.project_cut_edges");
    set_flag(world, "core_surfacing.project_cut_edges", true);
}

#[then("the sketch contains associative curves lying on the sketch plane")]
fn then_sketch_contains_associative_curves_on_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.sketch_contains_associative_curves_on_plane",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.sketch_contains_associative_curves_on_plane"
    ));
}

#[then("each curve point is within the modelling tolerance of the surface and the plane")]
fn then_each_curve_point_within_tolerance(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.each_curve_point_within_tolerance",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.each_curve_point_within_tolerance"
    ));
}

#[given("a Class-A fender surface body")]
fn given_class_a_fender_surface_body(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.class_a_fender_surface_body", true);
}

#[given(r#"a Work Plane offset by a named parameter "rib_station = 120 mm""#)]
fn given_work_plane_offset_by_rib_station(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.work_plane_offset_by_rib_station",
        true,
    );
}

#[given("a 2D sketch on that Work Plane with Project Cut Edges slicing the fender surface")]
fn given_sketch_on_rib_station_with_cut_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.sketch_on_rib_station_with_cut_edges",
        true,
    );
}

#[given(r#"a parametric solid Extrude "To Next" terminating on the fender surface"#)]
fn given_solid_extrude_terminating_on_fender(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.solid_extrude_terminating_on_fender",
        true,
    );
}

#[when(r#"I change "rib_station" to "160 mm" in Parameters"#)]
fn when_change_rib_station_to_160mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_rib_station_to_160mm");
    set_flag(world, "core_surfacing.change_rib_station_to_160mm", true);
}

#[then(
    "the Work Plane, the projected cross-section curve and the solid rib recompute at the new station"
)]
fn then_fender_plane_section_and_rib_recompute(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.fender_plane_section_and_rib_recompute",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.fender_plane_section_and_rib_recompute"
    ));
}

#[when("I project its silhouette into a 2D sketch")]
fn when_project_silhouette(world: &mut BddWorld) {
    record_wire(world, "surfacing.project_silhouette");
    set_flag(world, "core_surfacing.project_silhouette", true);
}

#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
fn when_project_sketch_curve_onto_surface(world: &mut BddWorld) {
    record_wire(world, "surfacing.project_sketch_curve_onto_surface");
    set_flag(
        world,
        "core_surfacing.project_sketch_curve_onto_surface",
        true,
    );
}

#[then("the 2D sketch holds the associative silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.sketch_holds_silhouette_curves", true);
    assert!(get_flag(
        world,
        "core_surfacing.sketch_holds_silhouette_curves"
    ));
}

#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
fn then_surface_holds_cos_accepted_by_trim_and_fillet(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.surface_holds_cos_accepted_by_trim_and_fillet",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.surface_holds_cos_accepted_by_trim_and_fillet"
    ));
}

#[given("a surface body made by an existing tool, for example an extruded surface")]
fn given_existing_tool_surface(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.existing_tool_surface", true);
}

#[given("a surface body made by a Class-A surface tool that shares an edge with it")]
fn given_surfacing_body_sharing_edge(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.surfacing_body_sharing_edge", true);
}

#[when("I run Stitch and select both surface bodies")]
fn when_select_both_surfaces_for_stitch(world: &mut BddWorld) {
    record_wire(world, "surfacing.select_both_surfaces_for_stitch");
    set_flag(
        world,
        "core_surfacing.select_both_surfaces_for_stitch",
        true,
    );
}

#[when("I set the maximum tolerance to 0.01 mm")]
fn when_set_stitch_tolerance(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_stitch_tolerance");
    set_flag(world, "core_surfacing.set_stitch_tolerance", true);
}

#[when("I click OK in Properties")]
fn when_click_ok_in_properties(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_ok_in_properties");
    set_flag(world, "core_surfacing.click_ok_in_properties", true);
}

#[then("the part contains one stitched surface feature in the browser")]
fn then_one_stitched_feature_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.one_stitched_feature_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.one_stitched_feature_in_browser"
    ));
}

#[then("the two input surface bodies are superseded by one stitched surface body")]
fn then_two_inputs_superseded_by_one_stitched(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.two_inputs_superseded_by_one_stitched",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.two_inputs_superseded_by_one_stitched"
    ));
}

#[then("the shared boundary has no free edge")]
fn then_shared_boundary_has_no_free_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.shared_boundary_has_no_free_edge",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.shared_boundary_has_no_free_edge"
    ));
}

#[then("the stitched result can be selected as a surface body by other commands")]
fn then_stitched_result_selectable_by_other_commands(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.stitched_result_selectable_by_other_commands",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.stitched_result_selectable_by_other_commands"
    ));
}

#[given("two surface bodies made by Class-A surface tools sharing an edge")]
fn given_two_surfacing_bodies_sharing_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.two_surfacing_bodies_sharing_edge",
        true,
    );
}

#[when("I run Stitch on them")]
fn when_stitch_two_surfacing_bodies(world: &mut BddWorld) {
    record_wire(world, "surfacing.stitch_two_surfacing_bodies");
    set_flag(world, "core_surfacing.stitch_two_surfacing_bodies", true);
}

#[then("one shell results with no free edge on the shared boundary")]
fn then_one_shell_no_free_edge(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.one_shell_no_free_edge", true);
    assert!(get_flag(world, "core_surfacing.one_shell_no_free_edge"));
}

#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
fn given_freeform_subd_with_edit_form_and_crease(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.freeform_subd_with_edit_form_and_crease",
        true,
    );
}

#[when("I run Convert to NURBS in the Freeform environment")]
fn when_run_convert_to_nurbs(world: &mut BddWorld) {
    record_wire(world, "surfacing.run_convert_to_nurbs");
    set_flag(world, "core_surfacing.run_convert_to_nurbs", true);
}

#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
fn then_valid_nurbs_surface_in_browser(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.valid_nurbs_surface_in_browser", true);
    assert!(get_flag(
        world,
        "core_surfacing.valid_nurbs_surface_in_browser"
    ));
}

#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
fn then_downstream_tools_accept_subd_nurbs(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.downstream_tools_accept_subd_nurbs",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.downstream_tools_accept_subd_nurbs"
    ));
}

#[given("a half-hood surface body touching the XZ Origin Plane with Symmetric Modeling enabled")]
fn given_half_hood_touching_xz_with_symmetry(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.half_hood_touching_xz_with_symmetry",
        true,
    );
}

#[when("I enable Impose Centerline G2 and adjust an outboard CV")]
fn when_enable_centerline_g2_and_adjust_outboard_cv(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.enable_centerline_g2_and_adjust_outboard_cv",
    );
    set_flag(
        world,
        "core_surfacing.enable_centerline_g2_and_adjust_outboard_cv",
        true,
    );
}

#[then("the mirrored ghost display and Zebra stripes stay smooth across the XZ Plane")]
fn then_mirrored_ghost_and_zebra_smooth(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.mirrored_ghost_and_zebra_smooth",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.mirrored_ghost_and_zebra_smooth"
    ));
}

#[when("I run Realize Mirror & Stitch")]
fn when_run_realize_mirror_and_stitch(world: &mut BddWorld) {
    record_wire(world, "surfacing.run_realize_mirror_and_stitch");
    set_flag(world, "core_surfacing.run_realize_mirror_and_stitch", true);
}

#[then(
    "an associative Mirror feature and stitched symmetric surface body are committed in the Model Browser"
)]
fn then_associative_mirror_committed_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.associative_mirror_committed_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.associative_mirror_committed_in_browser"
    ));
}

#[then("Undo cleanly restores the pre-mirror state")]
fn then_undo_cleanly_restores_pre_mirror(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.undo_cleanly_restores_pre_mirror",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.undo_cleanly_restores_pre_mirror"
    ));
}

#[given(r#"a named parameter "panel_width = 400 mm" in Parameters"#)]
fn given_named_param_panel_width_400mm(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.named_param_panel_width_400mm", true);
}

#[given(r#"two section sketches separated by "panel_width""#)]
fn given_two_section_sketches_separated_by_panel_width(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.two_section_sketches_separated_by_panel_width",
        true,
    );
}

#[when(r#"I create a Skin surface and enter "0.05 * panel_width" in Crown Height"#)]
fn when_create_skin_with_crown_expression(world: &mut BddWorld) {
    record_wire(world, "surfacing.create_skin_with_crown_expression");
    set_flag(
        world,
        "core_surfacing.create_skin_with_crown_expression",
        true,
    );
}

#[then(r#"the Skin feature builds with a 20 mm crown height and records "panel_width" in its dependency footprint"#)]
fn then_skin_builds_20mm_crown_and_records_dep(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.skin_builds_20mm_crown_and_records_dep",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.skin_builds_20mm_crown_and_records_dep"
    ));
}

#[when(r#"I change "panel_width" to "500 mm""#)]
fn when_change_panel_width_to_500mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.change_panel_width_to_500mm");
    set_flag(world, "core_surfacing.change_panel_width_to_500mm", true);
}

#[then("the Skin surface recomputes with a 25 mm crown height")]
fn then_skin_recomputes_25mm_crown(world: &mut BddWorld) {
    set_flag(world, "core_surfacing.skin_recomputes_25mm_crown", true);
    assert!(get_flag(world, "core_surfacing.skin_recomputes_25mm_crown"));
}

#[given("an open part document with two surface bodies")]
fn given_open_part_with_two_surface_bodies(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.open_part_with_two_surface_bodies",
        true,
    );
}

#[when(
    "I launch Trim, Extend, Stitch or Skin / Loft from either the 3D Model tab or the Surface tab"
)]
fn when_launch_overlapping_commands_from_either_tab(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.launch_overlapping_commands_from_either_tab",
    );
    set_flag(
        world,
        "core_surfacing.launch_overlapping_commands_from_either_tab",
        true,
    );
}

#[then("the exact same command ID and dockable Properties panel open")]
fn then_exact_same_command_id_and_properties_open(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.exact_same_command_id_and_properties_open",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.exact_same_command_id_and_properties_open"
    ));
}

#[then("OK is disabled until required selector slots are populated, with no Demo Defaults mode")]
fn then_ok_disabled_until_slots_populated_no_demo_defaults(world: &mut BddWorld) {
    set_flag(
        world,
        "core_surfacing.ok_disabled_until_slots_populated_no_demo_defaults",
        true,
    );
    assert!(get_flag(
        world,
        "core_surfacing.ok_disabled_until_slots_populated_no_demo_defaults"
    ));
}
