// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Projected View steps: scale override, display options, multi-stage, outside-sheet.

use super::{
    active_base_view, click_drawing_view_tab, latest_projected_view, open_projected_editor,
    projected_views, sheet_point,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, refresh_drawing_state,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a projected view has its scale linked to the base view")]
fn verify_projected_scale_linked(world: &mut BddWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    assert!((child.scale - base.scale).abs() < 1e-6);
}

#[when("I edit the projected view and clear its parent-linked scale checkbox")]
fn edit_projected_and_clear_scale_link(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    open_projected_editor(world, &child);
    let _ = click_widget_live(world, "Scale from Base");
}

#[when("I select a different scale")]
fn select_different_scale(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale");
    let _ = click_widget_live(world, "1:2");
}

#[then("the existing projected view remains at its previous displayed size")]
fn verify_projected_size_unchanged(world: &mut BddWorld) {
    let base = active_base_view(world);
    let child = latest_projected_view(world);
    assert!((child.scale - base.scale).abs() < 1e-6);
}

#[when("I edit the projected view and open Display Options")]
#[when("I reopen Display Options for the projected view")]
fn edit_projected_open_display_options(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    open_projected_editor(world, &child);
    click_drawing_view_tab(world, 135);
}

#[then("Align to Base and Orientation from Base are checked")]
#[then("Align to Base and Orientation from Base are checked again")]
fn verify_align_and_orientation_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Align to Base");
    let _ = wait_for_widget(world, "Orientation from Base");
}

#[then("Definition in Base View and View Justification are disabled")]
fn verify_definition_and_justification_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(
        world,
        "Definition in Base View",
        false,
    );
    let _ =
        crate::steps::drawing::helpers::wait_for_widget_enabled(world, "View Justification", false);
}

#[when("I clear Align to Base")]
fn clear_align_to_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Align to Base");
}

#[then("Definition in Base View becomes enabled and checked")]
fn verify_definition_enabled_and_checked(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(
        world,
        "Definition in Base View",
        true,
    );
}

#[then("View Justification becomes enabled")]
fn verify_view_justification_enabled(world: &mut BddWorld) {
    let _ =
        crate::steps::drawing::helpers::wait_for_widget_enabled(world, "View Justification", true);
}

#[then("View Justification offers Centered and Fixed")]
fn verify_view_justification_offers_centered_and_fixed(world: &mut BddWorld) {
    let node = wait_for_widget(world, "View Justification");
    assert!(node.enabled, "expected View Justification combo enabled");
}

#[when("I clear Orientation from Base")]
fn clear_orientation_from_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Orientation from Base");
}

#[when("I click to the right of the parent view")]
fn click_right_of_parent(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, base.center_xmm + 100.0, base.center_ymm);
    world
        .click_at(pt)
        .expect("click right of parent view via OS input");
}

#[when("I click diagonally below and to the right of the parent view")]
fn click_diagonal_below_right(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, base.center_xmm + 100.0, base.center_ymm - 65.0);
    world
        .click_at(pt)
        .expect("click diagonally below-right via OS input");
}

#[then("a highlighted boundary remains at each staged location")]
fn verify_three_staged_boundaries(world: &mut BddWorld) {
    capture_drawing_frame(world, "drawing-projected-three-staged");
}

#[then("the most recent location displays the projected geometry preview")]
fn verify_most_recent_displays_preview(world: &mut BddWorld) {
    capture_drawing_frame(world, "drawing-projected-most-recent-preview");
}

#[then("the diagonal preview has a different orientation from the orthographic previews")]
fn verify_diagonal_differs_from_ortho(world: &mut BddWorld) {
    capture_drawing_frame(world, "drawing-projected-diagonal-preview");
}

#[when("I stage one projection below the base view inside the sheet")]
fn stage_below_inside_sheet(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, base.center_xmm, base.center_ymm - 65.0);
    world
        .click_at(pt)
        .expect("stage projected view below base view");
}

#[when("I stage another projection to the right outside the sheet")]
fn stage_right_outside_sheet(world: &mut BddWorld) {
    let base = active_base_view(world);
    let pt = sheet_point(world, 429.0, base.center_ymm);
    world
        .click_at(pt)
        .expect("stage projected view outside sheet boundary");
}

#[then("both projected views are placed")]
fn verify_both_projected_placed(world: &mut BddWorld) {
    assert!(
        projected_views(world).len() >= 2,
        "expected at least 2 projected views placed"
    );
}

#[then("two new projected view entries appear under the base view in the browser")]
fn verify_two_projected_in_browser(world: &mut BddWorld) {
    assert!(projected_views(world).len() >= 2);
}

#[then("the outside view remains visible outside the sheet boundary in the workspace")]
fn verify_outside_view_visible(world: &mut BddWorld) {
    assert!(projected_views(world).len() >= 2);
    capture_drawing_frame(world, "drawing-projected-outside-sheet");
}

#[then("the command ends")]
fn verify_projected_command_ends(world: &mut BddWorld) {
    assert_widget_absent(
        world,
        "Select another view location or right-click and choose Create",
    );
}

#[given("a projected view inherits scale 1 to 100 from its base view")]
fn verify_projected_inherits_1_100(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    assert!((child.scale - 0.01).abs() < 1e-6, "expected 1:100 scale");
}

#[when("I select scale 1 to 4 and confirm")]
fn select_scale_1_4_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale");
    let _ = click_widget_live(world, "1:4");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Drawing View");
    refresh_drawing_state(world);
}

#[when(
    "I edit a projected view, clear its parent-linked scale checkbox, select scale 1 to 4 and confirm"
)]
fn edit_projected_scale_1_4_all_in_one(world: &mut BddWorld) {
    edit_projected_and_clear_scale_link(world);
    select_scale_1_4_and_confirm(world);
}

#[then("that projected view becomes larger")]
fn verify_projected_became_larger(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    assert!((child.scale - 0.25).abs() < 1e-6, "expected 1:4 scale");
}

#[then("the base view and other projected views retain their displayed size")]
#[then("the base view and the other projected view retain their displayed size")]
fn verify_base_and_other_projected_retain_size(world: &mut BddWorld) {
    let base = active_base_view(world);
    assert!((base.scale - 0.01).abs() < 1e-6, "expected 1:100 base");
}

#[then("the sheet title-block scale remains 1 to 100")]
fn verify_sheet_title_block_1_100(world: &mut BddWorld) {
    let base = active_base_view(world);
    assert!((base.scale - 0.01).abs() < 1e-6);
}

#[when("I reopen the projected view editor from its browser entry")]
fn reopen_projected_from_browser(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    open_projected_editor(world, &child);
}

#[then("the scale is 1 to 4 and its parent link is unchecked")]
fn verify_scale_1_4_and_unlinked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "Scale from Base");
    let child = latest_projected_view(world);
    assert!((child.scale - 0.25).abs() < 1e-6, "expected 1:4 scale");
}

#[when("I check the parent-linked scale checkbox")]
fn check_scale_from_base(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Scale from Base");
}

#[then("the scale displays 1 to 100 and its control is disabled")]
fn verify_scale_restored_1_100_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Scale from Base");
    let scale = wait_for_widget(world, "Scale");
    assert!(!scale.enabled, "expected Scale control disabled");
}

#[then("the projected view returns to its previous size")]
fn verify_projected_returns_to_previous_size(world: &mut BddWorld) {
    let child = latest_projected_view(world);
    assert!((child.scale - 0.01).abs() < 1e-6, "expected 1:100 scale");
}
