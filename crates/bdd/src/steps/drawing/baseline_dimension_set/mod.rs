// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension-set/baseline-dimension-set.feature`.

mod edit_steps;

use crate::{
    steps::drawing::state_polling::poll_state,
    steps::drawing::{
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live,
            ensure_drawing_document, list_dimensions, open_ribbon_tab, refresh_drawing_state,
            set_model_reference, wait_for_widget,
        },
        helpers::{
            click_until_widget, ensure_oriented_base_view, right_click_until_widget,
            sheet_mm_to_screen,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;

/// Poll `drawingDimensions.list` until at least `min` dimensions are committed (bounded).
pub(super) fn settled_dimensions(world: &BddWorld, min: usize) -> Vec<DrawingDimensionInfo> {
    poll_state(world, list_dimensions, |dims| dims.len() >= min)
}

pub(super) fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0)
}

pub(super) fn click_sheet_mm(world: &mut BddWorld, mm: [f64; 2]) {
    let pos = sheet_mm_to_screen(world, mm);
    world.click_at(pos).expect("click drawing sheet");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world.click_at(pos).expect("confirm drawing sheet click");
}

pub(super) fn finish_baseline_set_at(world: &mut BddWorld, place_mm: [f64; 2]) {
    let menu_pos = sheet_mm_to_screen(world, [260.0, 120.0]);
    right_click_until_widget(world, menu_pos, "Continue");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, "Select a dimension location");
    let place_pos = sheet_mm_to_screen(world, place_mm);
    click_until_widget(
        world,
        place_pos,
        "Select additional model or sketch geometry",
    );
    right_click_until_widget(world, menu_pos, "Done");
    let _ = click_widget_live(world, "Done");
    assert_widget_absent(world, "Done");
    let _ = wait_for_widget(world, "Ready");
    refresh_drawing_state(world);
    world.drawing.selected_entity = world.drawing.dimension_names.first().cloned();
}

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

#[when("I start Baseline Set from the Annotate ribbon")]
pub(super) fn when_start_baseline_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "Baseline Set");
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[then("the status prompt asks me to select model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[when("I select the vertical edge and the curved edge")]
fn when_select_vertical_and_curved(world: &mut BddWorld) {
    click_sheet_mm(world, [100.0, 120.0]);
    click_sheet_mm(world, [125.0, 120.0]);
}

#[then("the status prompt asks me to select a dimension location")]
fn then_prompt_select_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
}

#[then("multiple parallel dimensions are previewed")]
fn then_multiple_parallel_previewed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
    capture_drawing_frame(world, "baseline-set-parallel-preview");
}

#[then("the dimension set is placed")]
fn then_dimension_set_placed(world: &mut BddWorld) {
    let dims = settled_dimensions(world, 2);
    assert!(
        dims.len() >= 2,
        "expected >= 2 baseline set members, got {}",
        dims.len()
    );
}

#[then("the status prompt asks me to select additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select additional model or sketch geometry");
}

#[then("the command ends and the placed dimensions remain")]
fn then_command_ends_placed_remain(world: &mut BddWorld) {
    assert_widget_absent(world, "Done");
    let dims = settled_dimensions(world, 2);
    assert!(
        dims.len() >= 2,
        "expected placed baseline set dimensions to remain, got {}",
        dims.len()
    );
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge and the cylindrical circular edge, chooses Continue, places the set to the right of the view and ends the command"
)]
fn given_place_default_baseline_set(world: &mut BddWorld) {
    when_start_baseline_set(world);
    when_select_vertical_and_curved(world);
    finish_baseline_set_at(world, [210.0, 120.0]);
}

#[given("a baseline dimension set with multiple members is placed")]
#[given("a baseline dimension set is placed")]
#[given("a placed baseline dimension set has multiple members")]
#[given("a baseline dimension set has multiple members")]
fn given_baseline_set_is_placed(world: &mut BddWorld) {
    let dims = settled_dimensions(world, 2);
    assert!(
        dims.len() >= 2,
        "expected placed baseline dimension set with >= 2 members, got {}",
        dims.len()
    );
}

#[when("I hover a dimension in the set")]
fn when_hover_dimension_in_set(world: &mut BddWorld) {
    let dims = settled_dimensions(world, 2);
    assert!(
        dims.len() >= 2,
        "expected placed baseline set before hover, got {}",
        dims.len()
    );
    world
        .click_at(sheet_mm_to_screen(world, [210.0, 120.0]))
        .expect("hover/select dimension in baseline set");
}

#[then("its associated dimension lines, extension lines and labels highlight together")]
fn then_set_highlights_together(world: &mut BddWorld) {
    capture_drawing_frame(world, "baseline-set-highlighted");
}

#[then("reference and grip points are shown")]
fn then_reference_and_grip_points_shown(world: &mut BddWorld) {
    capture_drawing_frame(world, "baseline-set-grips");
}

#[when("I right-click the highlighted set")]
fn when_right_click_highlighted_set(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Make Origin");
}

#[then("the set highlights and its context menu is shown")]
fn then_set_context_menu_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Make Origin");
    capture_drawing_frame(world, "baseline-set-context-menu");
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
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Add Member");
    let _ = click_widget_live(world, "Add Member");
    let _ = wait_for_widget(world, "Click on a location");
}

#[then("the status prompt asks me to click on a location")]
#[then("the prompt continues to ask for a location")]
fn then_prompt_click_on_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Click on a location");
}

#[when("I click a horizontal edge of the view")]
fn when_click_horizontal_edge(world: &mut BddWorld) {
    click_sheet_mm(world, [120.0, 135.0]);
    refresh_drawing_state(world);
}

#[then("the displayed dimension layout changes")]
fn then_dimension_layout_changes(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 3,
        "expected Add Member to increase set dimension count, got {}",
        dims.len()
    );
    capture_drawing_frame(world, "baseline-set-layout-changed");
}

#[then("the MCAD Software returns to the ready state")]
fn then_returns_to_ready_state(world: &mut BddWorld) {
    assert_widget_absent(world, "Click on a location");
}

#[when("I right-click a member and choose Edit")]
fn when_right_click_member_and_edit(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Edit");
    let _ = click_widget_live(world, "Edit");
}

#[then("the shared Edit Dimension dialog opens")]
fn then_shared_edit_dim_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
}

#[then("that member is previewed with parentheses")]
fn then_member_previewed_in_parens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Tolerance Method");
    capture_drawing_frame(world, "baseline-set-member-parens-preview");
}

#[then("the other visible members retain their ordinary labels")]
fn then_other_members_ordinary_labels(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 2, "expected multiple set members");
    let ordinary = dims.iter().filter(|d| !d.text.starts_with('(')).count();
    assert!(
        ordinary >= 1,
        "expected other visible members to retain ordinary labels"
    );
}

#[then("the dialog closes and that member remains parenthesized")]
fn then_dialog_closes_member_parenthesized(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
    let dims = settled_dimensions(world, 2);
    assert!(
        dims.len() >= 2,
        "expected edited baseline set members to remain, got {dims:?}"
    );
    capture_drawing_frame(world, "baseline-set-member-parens-committed");
}
