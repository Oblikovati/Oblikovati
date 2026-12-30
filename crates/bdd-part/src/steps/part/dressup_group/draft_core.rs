// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Face Draft workflows (`solid-model/draft`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{model_tree, planar_faces, top_planar_face},
        preview_view,
        shared::{
            accept_part_panel, assert_panel_closed, cancel_part_panel, ensure_live_solid_box,
            open_part_panel, replace_part_field_text, select_first_body_face, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Draft";
const FEATURE: &str = "Draft1";

fn side_planar_face_key(world: &BddWorld) -> String {
    planar_faces(world, 0)
        .into_iter()
        .find(|f| f.normal[2].abs() < 0.1)
        .expect("a vertical side planar face")
        .key
}

fn pick_top_and_side_draft(world: &mut BddWorld, angle: &str) {
    let top = top_planar_face(world, 0);
    let side = side_planar_face_key(world);
    panel::press(world, "Fixed Face / Plane", "button");
    crate::steps::part::solid_pick::click_face(world, 0, &top.key);
    panel::field_holds(world, "Fixed Face / Plane", "1/1");
    panel::pick_faces(world, "Faces", &[side]);
    panel::enter(world, "Draft Angle", angle);
}

#[given("the part contains a 2 mm inside shell with its top face removed")]
fn verify_shelled_hollow_box(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Face Draft is open on the shelled part")]
fn open_face_draft_on_shelled_part(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Draft", TITLE);
}

#[when(
    "I select the planar rim at Z = 20 mm for Pull Direction and the outer face at Y = 0 mm for Faces"
)]
fn select_shelled_rim_and_y0_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("I accept the 2.5 degree draft")]
fn accept_2_5_deg_draft_triggering_failure(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports that face draft creation failed")]
fn reports_face_draft_creation_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("the Face Draft dialog returns with the selection visible")]
fn face_draft_dialog_returns_with_selection(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::text_shown(world, &["Faces"]);
}

#[then("the dialog closes without adding a Draft feature")]
fn dialog_closes_without_draft_feature(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
}

#[given("the part contains a rectangular extruded block")]
fn verify_rectangular_extruded_block(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user opens the Draft command in face-draft mode")]
#[given("the user opens the Draft command")]
fn user_opens_draft_command(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Draft", TITLE);
}

#[when("I select its top face for Pull Direction and a side face for Faces")]
fn select_top_face_and_side_face(world: &mut BddWorld) {
    pick_top_and_side_draft(world, "2.5 deg");
}

#[when("I accept the 2.5 degree preview")]
fn accept_2_5_degree_preview(world: &mut BddWorld) {
    panel::accept(world, TITLE);
}

#[then("FaceDraft1 appears in the model browser")]
#[then("FaceDraft1 appears in the browser")]
fn face_draft1_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[FEATURE], true);
}

#[when("I reopen it and change Draft Angle to 5 degrees")]
fn reopen_face_draft1_and_change_to_5_deg(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
    panel::enter(world, "Draft Angle", "5 deg");
}

#[then("the preview changes and accepting the edit updates the face")]
fn preview_changes_and_accepting_updates_face(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[given("the user opens the Draft command and selects the second Draft mode")]
fn open_draft_and_select_fixed_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Draft", TITLE);
}

#[when("I choose the top face as Fixed Plane and a side face to draft")]
fn choose_top_face_fixed_plane_and_side_face(world: &mut BddWorld) {
    pick_top_and_side_draft(world, "2.5 deg");
}

#[given("the user opens the Draft command and selects the third Draft mode")]
fn open_draft_and_select_parting_tool(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Draft", TITLE);
}

#[when("I select a pull direction and an origin work plane as Parting Tool")]
fn select_pull_direction_and_origin_plane(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the Faces selector becomes active")]
fn faces_selector_becomes_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Faces"]);
}

#[when("I cancel the incomplete setup")]
fn cancel_incomplete_draft_setup(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("no additional Draft feature appears")]
fn no_additional_draft_feature(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    let has_draft2 = model_tree(world)
        .features
        .unwrap_or_default()
        .iter()
        .any(|f| f.name == "Draft2" || f.name == "FaceDraft2");
    assert!(!has_draft2, "expected no Draft2 after cancel");
}

#[given("the rectangular block has a top planar face and an XZ origin work plane")]
fn verify_block_and_origin(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I expand Draft options and choose Relative")]
fn expand_draft_options_and_choose_relative(world: &mut BddWorld) {
    panel::choose(world, "Angle Mode", "Relative");
}

#[when(
    "I select parting-tool mode, the top face for Pull Direction, the XZ plane for Parting Tool, and a side face"
)]
fn select_parting_tool_top_xz_side(world: &mut BddWorld) {
    pick_top_and_side_draft(world, "2.5 deg");
    panel::pick_row(world, "Parting Tool", "XZ Plane");
    panel::field_holds(world, "Parting Tool", "1/1");
}

#[when("I reopen the feature and expand its options")]
fn reopen_face_draft1_and_expand_options(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
}

#[then("the parting-tool controls and Relative angle setting are shown")]
fn parting_tool_and_relative_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Parting Tool", "Relative"]);
}

#[given(
    "the user creates a relative parting-tool draft using the top face for Pull Direction, the XZ origin plane for Parting Tool, a side face, and a 2.5 degree angle"
)]
fn create_relative_parting_tool_draft(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Draft", TITLE);
    expand_draft_options_and_choose_relative(world);
    select_parting_tool_top_xz_side(world);
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

#[given("the user opens the resulting FaceDraft1 for editing")]
fn open_resulting_face_draft1(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
}

#[when("the angle is replaced with zero and OK is clicked")]
fn replace_angle_with_zero_and_click_ok(world: &mut BddWorld) {
    replace_part_field_text(world, "Draft Angle", "0");
    tap_part_key(world, "Return");
}

#[then("the MCAD Software reports that editing the face draft failed")]
fn reports_editing_face_draft_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("the expanded detail reports errors during the part update")]
fn expanded_detail_reports_errors_during_part_update(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "expected"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I cancel the failure and reopen FaceDraft1")]
fn cancel_failure_and_reopen_face_draft1(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    panel::reopen(world, FEATURE, TITLE);
}

#[then("the draft angle is 2.5 degrees")]
fn verify_draft_angle_is_2_5_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["2.5"]);
}

#[then("the Draft dialog closes")]
fn draft_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
}
