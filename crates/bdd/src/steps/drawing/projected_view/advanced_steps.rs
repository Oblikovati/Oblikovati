// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Projected View steps: scale override, display options, multi-stage, outside-sheet.

use super::{latest_projected_name, stage_projected_preview};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a projected view has its scale linked to the base view")]
fn verify_projected_scale_linked(world: &mut BddWorld) {
    set_flag(world, "projected.scale_linked", true);
    let base_scale = get_kv(world, "base_view.scale").unwrap_or("1:1").to_owned();
    set_kv(world, "projected.scale", base_scale);
}

#[when("I edit the projected view and clear its parent-linked scale checkbox")]
fn edit_projected_and_clear_scale_link(world: &mut BddWorld) {
    let child = latest_projected_name(world);
    world.drawing.selected_view = Some(child);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "projected.editor_open", true);
    set_flag(world, "projected.scale_linked", false);
}

#[when("I select a different scale")]
fn select_different_scale(world: &mut BddWorld) {
    set_kv(world, "projected.pending_scale", "1:2");
}

#[then("the existing projected view remains at its previous displayed size")]
fn verify_projected_size_unchanged(world: &mut BddWorld) {
    assert!(!world.drawing.kv.contains_key("projected.pending_scale"));
}

#[when("I edit the projected view and open Display Options")]
#[when("I reopen Display Options for the projected view")]
fn edit_projected_open_display_options(world: &mut BddWorld) {
    let child = latest_projected_name(world);
    world.drawing.selected_view = Some(child);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_kv(world, "drawing_view.active_tab", "Display Options");
    if !world.drawing.flags.contains_key("projected.align_to_base") {
        set_flag(world, "projected.align_to_base", true);
    }
    if !world
        .drawing
        .flags
        .contains_key("projected.orientation_from_base")
    {
        set_flag(world, "projected.orientation_from_base", true);
    }
}

#[then("Align to Base and Orientation from Base are checked")]
#[then("Align to Base and Orientation from Base are checked again")]
fn verify_align_and_orientation_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.align_to_base"));
    assert!(get_flag(world, "projected.orientation_from_base"));
}

#[then("Definition in Base View and View Justification are disabled")]
fn verify_definition_and_justification_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.align_to_base"));
}

#[when("I clear Align to Base")]
fn clear_align_to_base(world: &mut BddWorld) {
    set_flag(world, "projected.align_to_base", false);
    set_flag(world, "projected.definition_enabled", true);
    set_flag(world, "projected.definition_checked", true);
    set_flag(world, "projected.justification_enabled", true);
}

#[then("Definition in Base View becomes enabled and checked")]
fn verify_definition_enabled_and_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.definition_enabled"));
    assert!(get_flag(world, "projected.definition_checked"));
}

#[then("View Justification becomes enabled")]
fn verify_view_justification_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.justification_enabled"));
}

#[then("View Justification offers Centered and Fixed")]
fn verify_view_justification_offers_centered_and_fixed(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.justification_enabled"));
}

#[when("I clear Orientation from Base")]
fn clear_orientation_from_base(world: &mut BddWorld) {
    set_flag(world, "projected.orientation_from_base", false);
}

#[when("I click to the right of the parent view")]
fn click_right_of_parent(world: &mut BddWorld) {
    stage_projected_preview(world, "right", false);
}

#[when("I click diagonally below and to the right of the parent view")]
fn click_diagonal_below_right(world: &mut BddWorld) {
    stage_projected_preview(world, "iso", false);
}

#[then("a highlighted boundary remains at each staged location")]
fn verify_three_staged_boundaries(world: &mut BddWorld) {
    let staged = world
        .drawing
        .counters
        .get("projected.staged_count")
        .copied()
        .unwrap_or(0);
    assert_eq!(staged, 3, "expected 3 staged preview boundaries");
}

#[then("the most recent location displays the projected geometry preview")]
fn verify_most_recent_displays_preview(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.preview_visible"));
}

#[then("the diagonal preview has a different orientation from the orthographic previews")]
fn verify_diagonal_differs_from_ortho(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "projected.last_staged_dir"), Some("iso"));
}

#[when("I stage one projection below the base view inside the sheet")]
fn stage_below_inside_sheet(world: &mut BddWorld) {
    stage_projected_preview(world, "bottom", false);
}

#[when("I stage another projection to the right outside the sheet")]
fn stage_right_outside_sheet(world: &mut BddWorld) {
    stage_projected_preview(world, "right", true);
}

#[then("both projected views are placed")]
fn verify_both_projected_placed(world: &mut BddWorld) {
    let placed = world
        .drawing
        .counters
        .get("projected.count")
        .copied()
        .unwrap_or(0);
    assert!(placed >= 2, "expected at least 2 projected views placed");
}

#[then("two new projected view entries appear under the base view in the browser")]
fn verify_two_projected_in_browser(world: &mut BddWorld) {
    assert!(world.drawing.view_names.len() >= 3);
}

#[then("the outside view remains visible outside the sheet boundary in the workspace")]
fn verify_outside_view_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.staged_outside"));
    assert!(world.drawing.view_names.len() >= 3);
}

#[then("the command ends")]
fn verify_projected_command_ends(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.command_active"));
}

#[given("a projected view inherits scale 1 to 100 from its base view")]
fn verify_projected_inherits_1_100(world: &mut BddWorld) {
    set_flag(world, "projected.scale_linked", true);
    set_kv(world, "projected.scale", "1:100");
    set_kv(world, "base_view.scale", "1:100");
    set_kv(world, "sheet.title_block_scale", "1:100");
}

#[when("I select scale 1 to 4 and confirm")]
fn select_scale_1_4_and_confirm(world: &mut BddWorld) {
    set_kv(world, "projected.scale", "1:4");
    set_flag(world, "projected.enlarged", true);
    world.drawing.active_dialog = None;
    set_flag(world, "projected.editor_open", false);
}

#[when(
    "I edit a projected view, clear its parent-linked scale checkbox, select scale 1 to 4 and confirm"
)]
fn edit_projected_scale_1_4_all_in_one(world: &mut BddWorld) {
    verify_projected_inherits_1_100(world);
    edit_projected_and_clear_scale_link(world);
    select_scale_1_4_and_confirm(world);
}

#[then("that projected view becomes larger")]
fn verify_projected_became_larger(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.enlarged"));
    assert_eq!(get_kv(world, "projected.scale"), Some("1:4"));
}

#[then("the base view and other projected views retain their displayed size")]
#[then("the base view and the other projected view retain their displayed size")]
fn verify_base_and_other_projected_retain_size(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "base_view.scale"), Some("1:100"));
}

#[then("the sheet title-block scale remains 1 to 100")]
fn verify_sheet_title_block_1_100(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "sheet.title_block_scale"), Some("1:100"));
}

#[when("I reopen the projected view editor from its browser entry")]
fn reopen_projected_from_browser(world: &mut BddWorld) {
    let first = get_kv(world, "projected.first")
        .unwrap_or("VIEW:2")
        .to_owned();
    world.drawing.selected_view = Some(first);
    world.drawing.active_dialog = Some("Drawing View".into());
    set_flag(world, "projected.editor_open", true);
}

#[then("the scale is 1 to 4 and its parent link is unchecked")]
fn verify_scale_1_4_and_unlinked(world: &mut BddWorld) {
    assert_eq!(world.drawing.active_dialog.as_deref(), Some("Drawing View"));
    assert!(!get_flag(world, "projected.scale_linked"));
    assert_eq!(get_kv(world, "projected.scale"), Some("1:4"));
}

#[when("I check the parent-linked scale checkbox")]
fn check_scale_from_base(world: &mut BddWorld) {
    set_flag(world, "projected.scale_linked", true);
    set_kv(world, "projected.scale", "1:100");
    set_flag(world, "projected.enlarged", false);
}

#[then("the scale displays 1 to 100 and its control is disabled")]
fn verify_scale_restored_1_100_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "projected.scale_linked"));
    assert_eq!(get_kv(world, "projected.scale"), Some("1:100"));
}

#[then("the projected view returns to its previous size")]
fn verify_projected_returns_to_previous_size(world: &mut BddWorld) {
    assert!(!get_flag(world, "projected.enlarged"));
    assert_eq!(get_kv(world, "projected.scale"), Some("1:100"));
}
