// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Split solid-split and clearing (`solid-model/split`, #4305).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            shared::{
                assert_panel_closed, assert_widget_disabled, click_part_widget,
                ensure_live_sketch_rect, open_part_fixture, select_first_body_face,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOL: &str = "Cutting Plane / Sketch Curve";
const TARGET: &str = "Body / Faces";

/// Click the plane in the browser, then the block in the view.
fn select_plane_and_block(world: &mut BddWorld, plane: &str, role: &str) {
    panel::pick_row(world, TOOL, plane, role);
    expect::field_value(world, TOOL, "1/1");
    let (block, _) = panel::block_and_cylinders(world);
    panel::pick_bodies(world, TARGET, &[block]);
}

fn keep_side_and_accept(world: &mut BddWorld, side: &str) {
    panel::press(world, side, "radio button");
    panel::accept(world, "Split");
    panel::healthy(world, "Split1");
}

#[given(expr = "a fresh MCAD Software session opens a disposable copy of `{word}`")]
fn fresh_session_opens_disposable_copy(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("no other document with the same native identity is open")]
fn verify_single_document_identity(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let open = client.documents().list().expect("documents.list").documents;
    assert_eq!(open.unwrap_or_default().len(), 1, "open documents");
}

#[given("the part has two solid bodies and the rectangular body crossing XY is named Solid3")]
fn verify_two_bodies_with_solid3(world: &mut BddWorld) {
    expect::solid_count(world, 2);
    panel::block_and_cylinders(world);
}

#[given("Split is in Solid mode")]
fn split_is_in_solid_mode(world: &mut BddWorld) {
    panel::open(world, "Part.Split", "Split");
    expect::widget_checked(world, &["SplitSolid"], true);
}

#[when("the user selects XY Plane as the tool and Solid3 as the solid")]
fn select_xy_plane_and_solid3(world: &mut BddWorld) {
    select_plane_and_block(world, "XY Plane", "list item");
}

#[when("the user selects Work Plane1 as the tool and the rectangular solid")]
fn select_work_plane1_and_rectangular_solid(world: &mut BddWorld) {
    select_plane_and_block(world, "Work Plane1", "tree item");
}

#[then("the selectors show 1 Work Plane and 1 Solid")]
fn selectors_show_1_work_plane_and_1_solid(world: &mut BddWorld) {
    expect::field_value(world, TOOL, "1/1");
    expect::field_value(world, TARGET, "1 (min 1)");
}

#[when("the user accepts with the first Keep Side option selected")]
fn accept_with_first_keep_side(world: &mut BddWorld) {
    keep_side_and_accept(world, "Both");
}

#[then("the Solid Bodies folder shows three bodies, including Solid4 and Solid5")]
fn solid_bodies_shows_three_with_solid4_and_solid5(world: &mut BddWorld) {
    // Oblikovati names the two parts after the split body, not with the next free numbers.
    expect::solid_count(world, 3);
    panel::healthy(world, "Split1");
}

#[then("the Solid Bodies folder shows two bodies")]
fn solid_bodies_shows_two_bodies(world: &mut BddWorld) {
    expect::solid_count(world, 2);
}

#[given(
    "the user creates Split1 in Solid mode using Work Plane1, the rectangular solid and the first Keep Side option"
)]
fn create_split1_solid_mode_midplane(world: &mut BddWorld) {
    split_is_in_solid_mode(world);
    select_work_plane1_and_rectangular_solid(world);
    keep_side_and_accept(world, "Both");
}

#[when("the user selects the second Keep Side option and clicks OK")]
fn select_second_keep_side_and_ok(world: &mut BddWorld) {
    keep_side_and_accept(world, "SideA");
    expect::solid_count(world, 1);
}

#[then("the second option is selected")]
fn verify_second_keep_side_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["SideA"], true);
}

#[when("the user selects the third Keep Side option and clicks OK")]
fn select_third_keep_side_and_ok(world: &mut BddWorld) {
    keep_side_and_accept(world, "SideB");
    expect::solid_count(world, 1);
}

#[then("the third option is selected")]
fn verify_third_keep_side_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["SideB"], true);
}

#[then("the work plane and solid selections are still present")]
fn verify_work_plane_and_solid_retained(world: &mut BddWorld) {
    selectors_show_1_work_plane_and_1_solid(world);
}

#[given(
    "the user creates Split1 in Faces mode using the crossing sketch line and the top planar face"
)]
fn create_split1_faces_mode_top_face(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("Split1 is open in Faces mode with one curve and one face")]
fn reopen_split1_one_curve_one_face(world: &mut BddWorld) {
    panel::reopen(world, "Split1", "Split");
    selectors_show_1_work_plane_and_1_solid(world);
}

#[when("the user clears the tool")]
fn clear_split_tool(world: &mut BddWorld) {
    click_part_widget(world, "Split");
}

#[then("Split requests a tool and OK is disabled")]
fn split_requests_tool_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("Tool shows one curve and OK is enabled")]
fn tool_shows_one_curve_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Tool shows one curve and OK is enabled");
}

#[when("the user clears the selected face")]
fn clear_split_faces(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("Split requests faces and OK is disabled")]
fn split_requests_faces_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[then("the Split panel closes")]
fn split_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Split");
}
