// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension-set/baseline-dimension-set.feature`.

mod edit_steps;

use super::baseline_ui::{
    LOCATE, SELECT, SELECT_MORE, Side, assert_selected, circle_chords, click_edge, is_reference,
    left_edge, member_text, members, place_and_end, point_at_place, top_edge,
};
use crate::{
    steps::{
        drawing::{
            helpers::{
                capture_drawing_frame, click_menu_item_live, ensure_drawing_document,
                ensure_oriented_base_view, list_dimensions, open_ribbon_tab,
                right_click_until_widget, set_model_reference, wait_for_widget,
            },
            view_ui::wait_for_marks,
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_block_circle_top_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(
        world,
        "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd",
    );
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_explicit_28_top_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(
        world,
        "fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd",
    );
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

/// Open the menu of a member; row 0 is the shortest one.
pub(super) fn open_member_menu(world: &mut BddWorld, row: usize) {
    let at = member_text(world, Side::Right, row);
    right_click_until_widget(world, at, "Make Origin");
}

#[when("I start Baseline Set from the Annotate ribbon")]
pub(super) fn when_start_baseline_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    click_control(world, "Baseline Set");
    expect::status(world, &[SELECT]);
}

#[then("the status prompt asks me to select model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
}

#[when("I select the vertical edge and the curved edge")]
fn when_select_vertical_and_curved(world: &mut BddWorld) {
    let (edge, [circle, _]) = (left_edge(world), circle_chords(world));
    click_edge(world, edge);
    assert_selected(world, 1);
    click_edge(world, circle);
    assert_selected(world, 2);
}

#[then("the status prompt asks me to select a dimension location")]
fn then_prompt_select_location(world: &mut BddWorld) {
    expect::status(world, &[LOCATE]);
}

#[then("multiple parallel dimensions are previewed")]
fn then_multiple_parallel_previewed(world: &mut BddWorld) {
    point_at_place(world, Side::Right);
    let _ = wait_for_marks(world, "Dimension Preview", 2);
}

#[then("the dimension set is placed")]
fn then_dimension_set_placed(world: &mut BddWorld) {
    let _ = members(world, 2);
}

#[then("the status prompt asks me to select additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT_MORE]);
}

#[then("the command ends and the placed dimensions remain")]
fn then_command_ends_placed_remain(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let _ = members(world, 2);
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge and the cylindrical circular edge, chooses Continue, places the set to the right of the view and ends the command"
)]
fn given_place_default_baseline_set(world: &mut BddWorld) {
    when_start_baseline_set(world);
    when_select_vertical_and_curved(world);
    place_and_end(world, Side::Right);
}

#[given("a baseline dimension set with multiple members is placed")]
#[given("a baseline dimension set is placed")]
#[given("a placed baseline dimension set has multiple members")]
#[given("a baseline dimension set has multiple members")]
fn given_baseline_set_is_placed(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() > 1, "the members of a set: {dims:?}");
}

#[when("I hover a dimension in the set")]
fn when_hover_dimension_in_set(world: &mut BddWorld) {
    let at = member_text(world, Side::Right, 0);
    let moved = world.hover_at(at);
    moved.unwrap_or_else(|cause| panic!("move the pointer to {at:?}: {cause}"));
}

#[then("its associated dimension lines, extension lines and labels highlight together")]
fn then_set_highlights_together(world: &mut BddWorld) {
    let _ = wait_for_marks(world, "Selected Dimension", 2);
    capture_drawing_frame(world, "baseline-set-highlighted");
}

#[then("reference and grip points are shown")]
fn then_reference_and_grip_points_shown(world: &mut BddWorld) {
    // Two dimensions with four grips each; they have the grip at the origin in common.
    let _ = wait_for_marks(world, "Dimension Grip", 7);
}

#[when("I right-click the highlighted set")]
fn when_right_click_highlighted_set(world: &mut BddWorld) {
    open_member_menu(world, 0);
}

#[then("the set highlights and its context menu is shown")]
fn then_set_context_menu_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Make Origin");
    let _ = wait_for_marks(world, "Selected Dimension", 2);
}

#[then("the menu offers Make Origin, Add Member, Detach Member and Delete Member")]
fn then_menu_offers_set_actions(world: &mut BddWorld) {
    for item in [
        "Make Origin",
        "Add Member",
        "Detach Member",
        "Delete Member",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("the menu offers Edit, Text and Arrange")]
fn then_menu_offers_edit_text_arrange(world: &mut BddWorld) {
    for item in ["Edit", "Text", "Arrange"] {
        let _ = wait_for_widget(world, item);
    }
}

#[when("I right-click the set and choose Add Member")]
fn when_right_click_add_member(world: &mut BddWorld) {
    open_member_menu(world, 0);
    click_menu_item_live(world, "Add Member");
}

#[then("the status prompt asks me to click on a location")]
#[then("the prompt continues to ask for a location")]
fn then_prompt_click_on_location(world: &mut BddWorld) {
    expect::status(world, &["Click on a location"]);
}

#[when("I click a horizontal edge of the view")]
fn when_click_horizontal_edge(world: &mut BddWorld) {
    let edge = top_edge(world);
    click_edge(world, edge);
}

#[then("the displayed dimension layout changes")]
fn then_dimension_layout_changes(world: &mut BddWorld) {
    let _ = members(world, 3);
    capture_drawing_frame(world, "baseline-set-layout-changed");
}

#[then("the MCAD Software returns to the ready state")]
fn then_returns_to_ready_state(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("I right-click a member and choose Edit")]
fn when_right_click_member_and_edit(world: &mut BddWorld) {
    open_member_menu(world, 0);
    click_menu_item_live(world, "Edit");
}

#[then("the shared Edit Dimension dialog opens")]
fn then_shared_edit_dim_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
}

#[then("that member is previewed with parentheses")]
fn then_member_previewed_in_parens(world: &mut BddWorld) {
    expect::text_shown(world, &["Reference"]);
    capture_drawing_frame(world, "baseline-set-member-parens-preview");
}

#[then("the other visible members retain their ordinary labels")]
fn then_other_members_ordinary_labels(world: &mut BddWorld) {
    let dims = members(world, 2);
    assert!(!is_reference(&dims[1]), "the other member: {dims:?}");
}

#[then("the dialog closes and that member remains parenthesized")]
fn then_dialog_closes_member_parenthesized(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], false);
    let dims = members(world, 2);
    assert!(is_reference(&dims[0]), "the edited member: {dims:?}");
}
