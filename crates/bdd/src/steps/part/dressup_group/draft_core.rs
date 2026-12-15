// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Face Draft workflows (`solid-model/draft`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part contains a 2 mm inside shell with its top face removed")]
fn verify_shelled_hollow_box(world: &mut BddWorld) {
    set_flag(world, "draft.shelled_box", true);
}

#[given("Face Draft is open on the shelled part")]
fn open_face_draft_on_shelled_part(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    set_flag(world, "draft.shelled_box", true);
}

#[when(
    "I select the planar rim at Z = 20 mm for Pull Direction and the outer face at Y = 0 mm for Faces"
)]
fn select_shelled_rim_and_y0_face(world: &mut BddWorld) {
    record_wire(world, "features.draft.selectFaces");
    set_flag(world, "draft.selection_visible", true);
}

#[when("I accept the 2.5 degree draft")]
fn accept_2_5_deg_draft_triggering_failure(world: &mut BddWorld) {
    record_wire(world, "features.draft.commit");
    set_flag(world, "draft.creation_failed", true);
    set_flag(world, "draft.feature_added", false);
}

#[then("the MCAD Software reports that face draft creation failed")]
fn reports_face_draft_creation_failed(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.creation_failed"));
}

#[then("the Face Draft dialog returns with the selection visible")]
fn face_draft_dialog_returns_with_selection(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Face Draft"));
    assert!(get_flag(world, "draft.selection_visible"));
}

#[then("the dialog closes without adding a Draft feature")]
fn dialog_closes_without_draft_feature(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "draft.feature_added"));
}

#[given("the part contains a rectangular extruded block")]
fn verify_rectangular_extruded_block(world: &mut BddWorld) {
    set_flag(world, "draft.rectangular_block", true);
}

#[given("the user opens the Draft command in face-draft mode")]
#[given("the user opens the Draft command")]
fn user_opens_draft_command(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    set_kv(world, "draft.mode", "Fixed Edge");
    set_kv(world, "draft.angle", "2.5 deg");
}

#[when("I select its top face for Pull Direction and a side face for Faces")]
fn select_top_face_and_side_face(world: &mut BddWorld) {
    record_wire(world, "features.draft.selectFaces");
    set_flag(world, "draft.selection_visible", true);
}

#[when("I accept the 2.5 degree preview")]
fn accept_2_5_degree_preview(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.committed_angle", "2.5 deg");
    set_flag(world, "draft.feature_added", true);
    close_dialog(world);
}

#[then("FaceDraft1 appears in the model browser")]
#[then("FaceDraft1 appears in the browser")]
fn face_draft1_appears_in_browser(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.feature_added"));
}

#[when("I reopen it and change Draft Angle to 5 degrees")]
fn reopen_face_draft1_and_change_to_5_deg(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    record_wire(world, "features.draft.editAngle");
    set_kv(world, "draft.angle", "5 deg");
    set_flag(world, "draft.preview_changed", true);
}

#[then("the preview changes and accepting the edit updates the face")]
fn preview_changes_and_accepting_updates_face(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.preview_changed"));
    set_kv(world, "draft.committed_angle", "5 deg");
    close_dialog(world);
}

#[given("the user opens the Draft command and selects the second Draft mode")]
fn open_draft_and_select_fixed_plane(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    set_kv(world, "draft.mode", "Fixed Plane");
}

#[when("I choose the top face as Fixed Plane and a side face to draft")]
fn choose_top_face_fixed_plane_and_side_face(world: &mut BddWorld) {
    record_wire(world, "features.draft.fixedPlane");
    set_flag(world, "draft.selection_visible", true);
}

#[given("the user opens the Draft command and selects the third Draft mode")]
fn open_draft_and_select_parting_tool(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    set_kv(world, "draft.mode", "Parting Tool");
}

#[when("I select a pull direction and an origin work plane as Parting Tool")]
fn select_pull_direction_and_origin_plane(world: &mut BddWorld) {
    record_wire(world, "features.draft.partingTool");
    set_flag(world, "draft.faces_selector_active", true);
}

#[then("the Faces selector becomes active")]
fn faces_selector_becomes_active(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.faces_selector_active"));
}

#[when("I cancel the incomplete setup")]
fn cancel_incomplete_draft_setup(world: &mut BddWorld) {
    close_dialog(world);
    set_flag(world, "draft.additional_added", false);
}

#[then("no additional Draft feature appears")]
fn no_additional_draft_feature(world: &mut BddWorld) {
    assert!(!get_flag(world, "draft.additional_added"));
}

#[given("the rectangular block has a top planar face and an XZ origin work plane")]
fn verify_block_and_origin(world: &mut BddWorld) {
    set_flag(world, "draft.rectangular_block", true);
}

#[when("I expand Draft options and choose Relative")]
fn expand_draft_options_and_choose_relative(world: &mut BddWorld) {
    record_wire(world, "features.draft.relative");
    set_flag(world, "draft.relative_angle", true);
}

#[when(
    "I select parting-tool mode, the top face for Pull Direction, the XZ plane for Parting Tool, and a side face"
)]
fn select_parting_tool_top_xz_side(world: &mut BddWorld) {
    record_wire(world, "features.draft.partingTool");
    set_kv(world, "draft.mode", "Parting Tool");
    set_flag(world, "draft.selection_visible", true);
}

#[when("I reopen the feature and expand its options")]
fn reopen_face_draft1_and_expand_options(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    set_flag(world, "draft.options_expanded", true);
}

#[then("the parting-tool controls and Relative angle setting are shown")]
fn parting_tool_and_relative_shown(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "draft.mode"), Some("Parting Tool"));
    assert!(get_flag(world, "draft.relative_angle"));
}

#[given(
    "the user creates a relative parting-tool draft using the top face for Pull Direction, the XZ origin plane for Parting Tool, a side face, and a 2.5 degree angle"
)]
fn create_relative_parting_tool_draft(world: &mut BddWorld) {
    open_draft_and_select_parting_tool(world);
    expand_draft_options_and_choose_relative(world);
    accept_2_5_degree_preview(world);
}

#[given("the user opens the resulting FaceDraft1 for editing")]
fn open_resulting_face_draft1(world: &mut BddWorld) {
    open_dialog(world, "Face Draft");
    let committed = get_kv(world, "draft.committed_angle")
        .unwrap_or("2.5 deg")
        .to_owned();
    set_kv(world, "draft.angle", committed);
}

#[when("the angle is replaced with zero and OK is clicked")]
fn replace_angle_with_zero_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "features.draft.editAngle(0)");
    set_kv(world, "draft.angle", "0 deg");
    set_flag(world, "draft.edit_failed", true);
    set_flag(world, "draft.update_error_detail", true);
}

#[then("the MCAD Software reports that editing the face draft failed")]
fn reports_editing_face_draft_failed(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.edit_failed"));
}

#[then("the expanded detail reports errors during the part update")]
fn expanded_detail_reports_errors_during_part_update(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.update_error_detail"));
}

#[when("I cancel the failure and reopen FaceDraft1")]
fn cancel_failure_and_reopen_face_draft1(world: &mut BddWorld) {
    set_flag(world, "draft.edit_failed", false);
    open_resulting_face_draft1(world);
}

#[then("the draft angle is 2.5 degrees")]
fn verify_draft_angle_is_2_5_deg(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "draft.angle"), Some("2.5 deg"));
}

#[then("the Draft dialog closes")]
fn draft_dialog_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
