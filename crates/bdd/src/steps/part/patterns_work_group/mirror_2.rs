// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Mirror (part 2: plane editing, mode switching) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_feature_exists, select_refs},
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[then("the MCAD Software returns to the part display")]
fn returns_to_part_display(world: &mut BddWorld) {
    assert_panel_closed(world, "Mirror");
}

#[given("the user creates Mirror1 from Chamfer1 across the YZ origin plane")]
fn create_mirror1_from_chamfer1_yz(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "mirror",
        json!({ "sourceFeatures": ["Chamfer1"], "workPlaneRef": "origin/plane/yz" }),
    );
    assert_feature_exists(world, "Mirror1");
}

#[given("Mirror1 is open and its YZ Plane is highlighted")]
fn mirror1_open_with_yz_highlighted(world: &mut BddWorld) {
    right_click_part_widget(world, "Mirror1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Mirror");
}

#[when("the user chooses the XZ Plane shortcut")]
fn choose_xz_plane_shortcut(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xz"]);
}

#[then("the plane highlight and mirror preview change")]
fn plane_highlight_and_preview_change(_world: &mut BddWorld) {
    expect::not_implemented("the plane highlight and mirror preview change");
}

#[when("the user accepts and reopens Mirror1")]
fn accept_and_reopen_mirror1(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    right_click_part_widget(world, "Mirror1");
    click_part_widget(world, "Edit Feature");
}

#[then("XZ Plane is highlighted and its plane preview is displayed")]
fn xz_highlighted_and_preview_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "XZ");
}

#[given("a new Mirror dialog is open in feature mode with no selections")]
fn new_mirror_dialog_open_no_selections(world: &mut BddWorld) {
    execute_part_command(world, "Part.Mirror");
    assert_widget_visible(world, "Mirror");
}

#[then("the plane is highlighted and OK remains disabled")]
#[then("the plane remains highlighted and OK is disabled")]
fn plane_highlighted_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects Chamfer1")]
fn select_chamfer1_in_browser(world: &mut BddWorld) {
    select_refs(world, &["feature/Chamfer1"]);
}

#[when("the user switches to solid-body mode and then back to feature mode")]
fn switch_solid_and_back_to_feature_mode(world: &mut BddWorld) {
    click_part_widget(world, "Mirror a solid");
    click_part_widget(world, "Mirror individual features");
}
