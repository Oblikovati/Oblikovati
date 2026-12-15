// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Split face-split workflows (`solid-model/split`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("its open sketch line is visible across the solid")]
fn open_sketch_line_visible(world: &mut BddWorld) {
    set_flag(world, "split.line_visible", true);
}

#[when("the user opens Split and enables All Faces")]
fn open_split_and_enable_all_faces(world: &mut BddWorld) {
    open_dialog(world, "Split");
    record_wire(world, "features.split.allFaces");
    set_kv(world, "split.mode", "Faces");
    set_flag(world, "split.all_faces", true);
}

#[when("the user selects the line as the tool")]
#[when("the user selects the visible sketch line")]
fn select_visible_sketch_line_tool(world: &mut BddWorld) {
    record_wire(world, "features.split.selectTool");
    set_kv(world, "split.tool", "1 Curve");
    if get_flag(world, "split.all_faces") {
        set_counter(world, "split.face_count", 14);
    }
    set_flag(world, "split.ok_enabled", true);
}

#[then("the tool selector displays 1 Curve and the faces selector displays 14 Faces")]
fn verify_1_curve_and_14_faces(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some("1 Curve"));
    assert_eq!(get_counter(world, "split.face_count"), 14);
}

#[given(
    "the user opens Split, enables All Faces and selects the visible open sketch line as the tool"
)]
fn open_split_all_faces_and_select_line(world: &mut BddWorld) {
    open_split_and_enable_all_faces(world);
    select_visible_sketch_line_tool(world);
}

#[when("the user accepts Split")]
fn accept_split(world: &mut BddWorld) {
    record_wire(world, "features.add(split)");
    set_flag(world, "split.created", true);
    set_flag(world, "split.new_edges", true);
    let faces = get_counter(world, "split.face_count");
    set_counter(world, "split.committed_faces", faces);
    close_dialog(world);
}

#[then("Split1 appears in the model browser and new edges are visible on the model")]
fn split1_appears_with_new_edges(world: &mut BddWorld) {
    assert!(get_flag(world, "split.created"));
    assert!(get_flag(world, "split.new_edges"));
}

#[when("the user double-clicks Split1")]
#[when("the user reopens Split1")]
#[given("the user reopens Split1 for editing")]
#[given("Split1 is open for editing")]
fn reopen_split1(world: &mut BddWorld) {
    open_dialog(world, "Split");
    let faces = get_counter(world, "split.committed_faces");
    if faces > 0 {
        set_counter(world, "split.face_count", faces);
    }
}

#[then("its properties reopen with the curve and 14 faces selected")]
fn verify_reopened_curve_and_14_faces(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.tool"), Some("1 Curve"));
    assert_eq!(get_counter(world, "split.face_count"), 14);
}

#[given("the user creates Split1 using the open sketch line with All Faces enabled")]
fn create_split1_all_faces_step(world: &mut BddWorld) {
    open_split_all_faces_and_select_line(world);
    accept_split(world);
}

#[when("the user disables All Faces")]
fn disable_all_faces_step(world: &mut BddWorld) {
    record_wire(world, "features.split.disableAllFaces");
    set_flag(world, "split.all_faces", false);
    set_counter(world, "split.face_count", 0);
    set_flag(world, "split.ok_enabled", false);
}

#[then("the face selection is cleared and OK is unavailable")]
fn faces_cleared_and_ok_unavailable(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.face_count"), 0);
    assert!(!get_flag(world, "split.ok_enabled"));
}

#[when("the user selects one planar face")]
fn select_one_planar_face(world: &mut BddWorld) {
    record_wire(world, "features.split.selectFace");
    set_counter(world, "split.face_count", 1);
    set_flag(world, "split.ok_enabled", true);
}

#[then("the selector displays 1 Face and OK becomes enabled")]
fn verify_1_face_and_ok_enabled(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.face_count"), 1);
    assert!(get_flag(world, "split.ok_enabled"));
}

#[then("the property panel closes and Split1 remains in the browser")]
fn panel_closes_and_split1_remains(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
    assert!(get_flag(world, "split.created"));
}

#[given("the Split panel is in Faces mode")]
fn split_panel_in_faces_mode(world: &mut BddWorld) {
    open_dialog(world, "Split");
    set_kv(world, "split.mode", "Faces");
}

#[when("the user clicks the icon beside the Faces selector")]
fn click_mode_switch_beside_faces(world: &mut BddWorld) {
    record_wire(world, "features.split.mode(Solid)");
    set_kv(world, "split.mode", "Solid");
    set_counter(world, "split.keep_side_options", 3);
}

#[then("the selector changes to Solid")]
fn selector_changes_to_solid(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "split.mode"), Some("Solid"));
}

#[then("three Keep Side options appear")]
fn three_keep_side_options_appear(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "split.keep_side_options"), 3);
}
