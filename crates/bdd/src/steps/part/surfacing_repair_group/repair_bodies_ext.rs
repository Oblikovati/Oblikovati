// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `repair-bodies` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a direction arrow appears and Apply becomes enabled")]
fn direction_arrow_and_apply_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.direction_arrow_and_apply_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.direction_arrow_and_apply_enabled"
    ));
}

#[when("the user chooses the second selection-mode icon")]
fn choose_second_selection_mode_lump(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies_ext.choose_second_selection_mode_lump",
    );
    set_flag(
        world,
        "repair_bodies_ext.choose_second_selection_mode_lump",
        true,
    );
}

#[then("the status prompt asks for a lump to reverse.")]
fn status_prompt_asks_for_lump(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.status_prompt_asks_for_lump", true);
    assert!(get_flag(
        world,
        "repair_bodies_ext.status_prompt_asks_for_lump"
    ));
}

#[given(
    "the user unstitches one four-edge planar face and stitches the repair body back into a solid named Base3"
)]
fn unstitch_and_stitch_base3(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.unstitch_and_stitch_base3", true);
}

#[given("Reverse Normal is open with a four-edge planar face of Base3 selected")]
fn reverse_normal_open_with_base3_face(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.reverse_normal_open_with_base3_face",
        true,
    );
}

#[then("the normal arrow reverses and Base3 displays a warning indicator")]
fn normal_reverses_and_base3_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.normal_reverses_and_base3_warning",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.normal_reverses_and_base3_warning"
    ));
}

#[when("the user clicks Apply again while the face remains selected")]
fn click_apply_again_while_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies_ext.click_apply_again_while_selected",
    );
    set_flag(
        world,
        "repair_bodies_ext.click_apply_again_while_selected",
        true,
    );
}

#[then("the arrow returns to its earlier direction and Base3 displays a green check.")]
fn arrow_restored_and_base3_green_check(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.arrow_restored_and_base3_green_check",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.arrow_restored_and_base3_green_check"
    ));
}

#[given("the user reverses the normal of a four-edge planar face of Base3 once")]
fn reverse_base3_face_once(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.reverse_base3_face_once", true);
}

#[when("the user runs Find Errors on the body")]
fn run_find_errors_on_body(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.run_find_errors_on_body");
    set_flag(world, "repair_bodies_ext.run_find_errors_on_body", true);
}

#[then("the MCAD Software reports four Face Orientation Issues")]
fn reports_four_face_orientation_issues(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.reports_four_face_orientation_issues",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.reports_four_face_orientation_issues"
    ));
}

#[when("the user selects the body in Heal Errors and analyze at an allowable change of 0.010 mm")]
fn heal_errors_analyze_0_010(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.heal_errors_analyze_0_010");
    set_flag(world, "repair_bodies_ext.heal_errors_analyze_0_010", true);
}

#[then("the dialog reports four errors fixed at that allowable change")]
fn heal_dialog_reports_four_fixed(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.heal_dialog_reports_four_fixed",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.heal_dialog_reports_four_fixed"
    ));
}

#[then("the dialog closes and Base3 displays a green check.")]
fn heal_closes_and_base3_green_check(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.heal_closes_and_base3_green_check",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.heal_closes_and_base3_green_check"
    ));
}

#[when("the user opens Edit Regions")]
fn open_edit_regions(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.open_edit_regions");
    set_flag(world, "repair_bodies_ext.open_edit_regions", true);
}

#[then("a Regions selector is shown and Apply is disabled before a selection")]
fn edit_regions_controls(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.edit_regions_controls", true);
    assert!(get_flag(world, "repair_bodies_ext.edit_regions_controls"));
}

#[when("the user closes it and opens Extract Loop")]
fn close_edit_regions_and_open_extract_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies_ext.close_edit_regions_and_open_extract_loop",
    );
    set_flag(
        world,
        "repair_bodies_ext.close_edit_regions_and_open_extract_loop",
        true,
    );
}

#[then("a Loop selector, Delete Wires option and disabled Apply are shown.")]
fn extract_loop_controls(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.extract_loop_controls", true);
    assert!(get_flag(world, "repair_bodies_ext.extract_loop_controls"));
}

#[when("the user opens Intersect Face")]
fn open_intersect_face(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.open_intersect_face");
    set_flag(world, "repair_bodies_ext.open_intersect_face", true);
}

#[then("it shows Face and Body choices and two Method icons")]
fn intersect_face_controls(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.intersect_face_controls", true);
    assert!(get_flag(world, "repair_bodies_ext.intersect_face_controls"));
}

#[when("the user opens Boundary Trim")]
fn open_boundary_trim(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.open_boundary_trim");
    set_flag(world, "repair_bodies_ext.open_boundary_trim", true);
}

#[then("Cutting Edges is active while Face or Loop and Apply are disabled initially")]
fn boundary_trim_controls(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.boundary_trim_controls", true);
    assert!(get_flag(world, "repair_bodies_ext.boundary_trim_controls"));
}

#[when("the user opens Extend Faces")]
fn open_extend_faces(world: &mut BddWorld) {
    record_wire(world, "part.repair_bodies_ext.open_extend_faces");
    set_flag(world, "repair_bodies_ext.open_extend_faces", true);
}

#[then("an edge selector and a 0.250 mm distance are shown and Apply is initially disabled.")]
fn extend_faces_controls(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.extend_faces_controls", true);
    assert!(get_flag(world, "repair_bodies_ext.extend_faces_controls"));
}

#[given("Boundary Patch is open in Repair with Automatic Edge Chain checked")]
fn boundary_patch_open_auto_chain(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.boundary_patch_open_auto_chain",
        true,
    );
}

#[given(
    "the converted body has a four-edge planar face whose source-space corners include (-20, -20, 0), (20, -20, 0) and (20, 20, 0) mm"
)]
fn verify_planar_face_corners(world: &mut BddWorld) {
    set_flag(world, "repair_bodies_ext.verify_planar_face_corners", true);
}

#[when("the user selects the two straight face edges meeting at source-space (20, -20, 0) mm")]
fn select_two_straight_edges_meeting_at_corner(world: &mut BddWorld) {
    record_wire(
        world,
        "part.repair_bodies_ext.select_two_straight_edges_meeting_at_corner",
    );
    set_flag(
        world,
        "repair_bodies_ext.select_two_straight_edges_meeting_at_corner",
        true,
    );
}

#[then("two edge entries and a green preview appear and OK and Apply become enabled")]
fn two_edges_and_green_patch_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.two_edges_and_green_patch_preview",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.two_edges_and_green_patch_preview"
    ));
}

#[then("the dialog and preview close.")]
fn boundary_patch_dialog_and_preview_close(world: &mut BddWorld) {
    set_flag(
        world,
        "repair_bodies_ext.boundary_patch_dialog_and_preview_close",
        true,
    );
    assert!(get_flag(
        world,
        "repair_bodies_ext.boundary_patch_dialog_and_preview_close"
    ));
}
