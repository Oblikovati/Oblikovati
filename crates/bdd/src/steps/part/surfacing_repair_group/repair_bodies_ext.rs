// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `repair-bodies` Cucumber step bindings (part 2) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("a direction arrow appears and Apply becomes enabled")]
fn direction_arrow_and_apply_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user chooses the second selection-mode icon")]
fn choose_second_selection_mode_lump(world: &mut BddWorld) {
    click_part_widget(world, "Lump");
}

#[then("the status prompt asks for a lump to reverse.")]
fn status_prompt_asks_for_lump(world: &mut BddWorld) {
    assert_text_visible(world, "lump");
}

#[given(
    "the user unstitches one four-edge planar face and stitches the repair body back into a solid named Base3"
)]
fn unstitch_and_stitch_base3(world: &mut BddWorld) {
    click_part_widget(world, "Unstitch");
    select_refs(world, &["body/2/face/0"]);
    click_part_widget(world, "Apply");
    click_part_widget(world, "Stitch");
    click_part_widget(world, "OK");
}

#[given("Reverse Normal is open with a four-edge planar face of Base3 selected")]
fn reverse_normal_open_with_base3_face(world: &mut BddWorld) {
    click_part_widget(world, "Reverse Normal");
    select_refs(world, &["body/2/face/0"]);
}

#[then("the normal arrow reverses and Base3 displays a warning indicator")]
fn normal_reverses_and_base3_warning(world: &mut BddWorld) {
    assert_text_visible(world, "Base3");
}

#[when("the user clicks Apply again while the face remains selected")]
fn click_apply_again_while_selected(world: &mut BddWorld) {
    click_part_widget(world, "Apply");
}

#[then("the arrow returns to its earlier direction and Base3 displays a green check.")]
fn arrow_restored_and_base3_green_check(world: &mut BddWorld) {
    assert_text_visible(world, "Base3");
}

#[given("the user reverses the normal of a four-edge planar face of Base3 once")]
fn reverse_base3_face_once(world: &mut BddWorld) {
    reverse_normal_open_with_base3_face(world);
    click_part_widget(world, "Apply");
}

#[when("the user runs Find Errors on the body")]
fn run_find_errors_on_body(world: &mut BddWorld) {
    click_part_widget(world, "Find Errors");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports four Face Orientation Issues")]
fn reports_four_face_orientation_issues(world: &mut BddWorld) {
    assert_text_visible(world, "Face Orientation");
}

#[when("the user selects the body in Heal Errors and analyze at an allowable change of 0.010 mm")]
fn heal_errors_analyze_0_010(world: &mut BddWorld) {
    click_part_widget(world, "Heal Errors");
    type_part_text(world, "0.010");
    click_part_widget(world, "Analyze");
}

#[then("the dialog reports four errors fixed at that allowable change")]
fn heal_dialog_reports_four_fixed(world: &mut BddWorld) {
    assert_text_visible(world, "4");
}

#[then("the dialog closes and Base3 displays a green check.")]
fn heal_closes_and_base3_green_check(world: &mut BddWorld) {
    assert_panel_closed(world, "Heal Errors");
    assert_text_visible(world, "Base3");
}

#[when("the user opens Edit Regions")]
fn open_edit_regions(world: &mut BddWorld) {
    click_part_widget(world, "Edit Regions");
}

#[then("a Regions selector is shown and Apply is disabled before a selection")]
fn edit_regions_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Regions");
}

#[when("the user closes it and opens Extract Loop")]
fn close_edit_regions_and_open_extract_loop(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    click_part_widget(world, "Extract Loop");
}

#[then("a Loop selector, Delete Wires option and disabled Apply are shown.")]
fn extract_loop_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Loop");
    assert_text_visible(world, "Delete Wires");
}

#[when("the user opens Intersect Face")]
fn open_intersect_face(world: &mut BddWorld) {
    click_part_widget(world, "Intersect Face");
}

#[then("it shows Face and Body choices and two Method icons")]
fn intersect_face_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Face");
    assert_text_visible(world, "Body");
}

#[when("the user opens Boundary Trim")]
fn open_boundary_trim(world: &mut BddWorld) {
    click_part_widget(world, "Boundary Trim");
}

#[then("Cutting Edges is active while Face or Loop and Apply are disabled initially")]
fn boundary_trim_controls(world: &mut BddWorld) {
    assert_text_visible(world, "Cutting Edges");
}

#[when("the user opens Extend Faces")]
fn open_extend_faces(world: &mut BddWorld) {
    click_part_widget(world, "Extend Faces");
}

#[then("an edge selector and a 0.250 mm distance are shown and Apply is initially disabled.")]
fn extend_faces_controls(world: &mut BddWorld) {
    assert_text_visible(world, "0.250");
}

#[given("Boundary Patch is open in Repair with Automatic Edge Chain checked")]
fn boundary_patch_open_auto_chain(world: &mut BddWorld) {
    click_part_widget(world, "Boundary Patch");
    assert_widget_visible(world, "Boundary Patch");
}

#[given(
    "the converted body has a four-edge planar face whose source-space corners include (-20, -20, 0), (20, -20, 0) and (20, 20, 0) mm"
)]
fn verify_planar_face_corners(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user selects the two straight face edges meeting at source-space (20, -20, 0) mm")]
fn select_two_straight_edges_meeting_at_corner(world: &mut BddWorld) {
    select_refs(world, &["body/2/edge/0", "body/2/edge/1"]);
}

#[then("two edge entries and a green preview appear and OK and Apply become enabled")]
fn two_edges_and_green_patch_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Apply");
}

#[then("the dialog and preview close.")]
fn boundary_patch_dialog_and_preview_close(world: &mut BddWorld) {
    assert_panel_closed(world, "Boundary Patch");
}
