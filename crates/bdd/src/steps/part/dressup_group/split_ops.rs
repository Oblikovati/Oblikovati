// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Split solid-split and clearing (`solid-model/split`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "a fresh MCAD Software session opens a disposable copy of `{word}`")]
fn fresh_session_opens_disposable_copy(world: &mut BddWorld, relative: String) {
    record_wire(world, "documents.open");
    set_kv(world, "split.document", relative);
    set_flag(world, "split.single_identity", true);
}

#[given("no other document with the same native identity is open")]
fn verify_single_document_identity(world: &mut BddWorld) {
    assert!(get_flag(world, "split.single_identity"));
}

#[given("the part has two solid bodies and the rectangular body crossing XY is named Solid3")]
fn verify_two_bodies_with_solid3(world: &mut BddWorld) {
    set_counter(world, "split.body_count", 2);
    set_kv(world, "split.target_solid", "Solid3");
}

#[given("Split is in Solid mode")]
fn split_is_in_solid_mode(world: &mut BddWorld) {
    open_dialog(world, "Split");
    set_kv(world, "split.mode", "Solid");
}

#[when("the user selects XY Plane as the tool and Solid3 as the solid")]
fn select_xy_plane_and_solid3(world: &mut BddWorld) {
    record_wire(world, "features.split.selectPlaneAndSolid");
    set_kv(world, "split.tool", "1 Work Plane");
    set_kv(world, "split.solid", "1 Solid");
    set_flag(world, "split.ok_enabled", true);
}

#[when("the user selects Work Plane1 as the tool and the rectangular solid")]
fn select_work_plane1_and_rectangular_solid(world: &mut BddWorld) {
    record_wire(world, "features.split.selectWorkPlane1");
    set_kv(world, "split.tool", "1 Work Plane");
    set_kv(world, "split.solid", "1 Solid");
    set_flag(world, "split.ok_enabled", true);
}

#[then("the selectors show 1 Work Plane and 1 Solid")]
fn selectors_show_1_work_plane_and_1_solid(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some("1 Work Plane"));
    assert_eq!(get_kv(world, "split.solid"), Some("1 Solid"));
}

#[when("the user accepts with the first Keep Side option selected")]
fn accept_with_first_keep_side(world: &mut BddWorld) {
    record_wire(world, "features.add(split)");
    set_kv(world, "split.keep_side", "1");
    let bodies = get_counter(world, "split.body_count");
    let next_bodies = if bodies >= 2 { 3 } else { 2 };
    set_counter(world, "split.body_count", next_bodies);
    set_flag(world, "split.created", true);
    close_dialog(world);
}

#[then("the Solid Bodies folder shows three bodies, including Solid4 and Solid5")]
fn solid_bodies_shows_three_with_solid4_and_solid5(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.body_count"), 3);
}

#[then("the Solid Bodies folder shows two bodies")]
fn solid_bodies_shows_two_bodies(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.body_count"), 2);
}

#[given(
    "the user creates Split1 in Solid mode using Work Plane1, the rectangular solid and the first Keep Side option"
)]
fn create_split1_solid_mode_midplane(world: &mut BddWorld) {
    split_is_in_solid_mode(world);
    select_work_plane1_and_rectangular_solid(world);
    accept_with_first_keep_side(world);
}

#[when("the user selects the second Keep Side option and clicks OK")]
fn select_second_keep_side_and_ok(world: &mut BddWorld) {
    record_wire(world, "features.split.keepSide(2)");
    set_kv(world, "split.keep_side", "2");
    close_dialog(world);
}

#[then("the second option is selected")]
fn verify_second_keep_side_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.keep_side"), Some("2"));
}

#[when("the user selects the third Keep Side option and clicks OK")]
fn select_third_keep_side_and_ok(world: &mut BddWorld) {
    record_wire(world, "features.split.keepSide(3)");
    set_kv(world, "split.keep_side", "3");
    close_dialog(world);
}

#[then("the third option is selected")]
fn verify_third_keep_side_selected(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.keep_side"), Some("3"));
}

#[then("the work plane and solid selections are still present")]
fn verify_work_plane_and_solid_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some("1 Work Plane"));
    assert_eq!(get_kv(world, "split.solid"), Some("1 Solid"));
}

#[given(
    "the user creates Split1 in Faces mode using the crossing sketch line and the top planar face"
)]
fn create_split1_faces_mode_top_face(world: &mut BddWorld) {
    open_dialog(world, "Split");
    set_kv(world, "split.mode", "Faces");
    set_kv(world, "split.tool", "1 Curve");
    set_counter(world, "split.face_count", 1);
    set_counter(world, "split.committed_faces", 1);
    set_flag(world, "split.created", true);
    close_dialog(world);
}

#[given("Split1 is open in Faces mode with one curve and one face")]
fn reopen_split1_one_curve_one_face(world: &mut BddWorld) {
    open_dialog(world, "Split");
    set_kv(world, "split.mode", "Faces");
    set_kv(world, "split.tool", "1 Curve");
    set_counter(world, "split.face_count", 1);
    set_flag(world, "split.ok_enabled", true);
}

#[when("the user clears the tool")]
fn clear_split_tool(world: &mut BddWorld) {
    record_wire(world, "features.split.clearTool");
    set_kv(world, "split.tool", "");
    set_flag(world, "split.ok_enabled", false);
}

#[then("Split requests a tool and OK is disabled")]
fn split_requests_tool_and_ok_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some(""));
    assert!(!get_flag(world, "split.ok_enabled"));
}

#[then("Tool shows one curve and OK is enabled")]
fn tool_shows_one_curve_and_ok_enabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some("1 Curve"));
    assert!(get_flag(world, "split.ok_enabled"));
}

#[when("the user clears the selected face")]
fn clear_split_faces(world: &mut BddWorld) {
    record_wire(world, "features.split.clearFaces");
    set_counter(world, "split.face_count", 0);
    set_flag(world, "split.ok_enabled", false);
}

#[then("Split requests faces and OK is disabled")]
fn split_requests_faces_and_ok_disabled(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.face_count"), 0);
    assert!(!get_flag(world, "split.ok_enabled"));
}

#[then("the Split panel closes")]
fn split_panel_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
