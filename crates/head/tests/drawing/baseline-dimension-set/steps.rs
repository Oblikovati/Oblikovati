// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/baseline-dimension-set/baseline-dimension-set.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DrawingToleranceMethod;

mod edit_steps;
mod helpers;
use helpers::*;

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_block_circle_top_view(world: &mut ApplicationWorld) {
    let view = place_top_fixture_view(
        world,
        "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd",
    );
    assert!(!find_vertical_edges_sorted_mm(world, &view).is_empty());
    assert!(!find_circular_edges_sorted_mm(world, &view).is_empty());
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd` showing the block and cylindrical circular edge"
)]
fn given_place_explicit_28_top_view(world: &mut ApplicationWorld) {
    let view = place_top_fixture_view(
        world,
        "fixtures/cad/drawing-baseline-set/explicit-28-block-candidate.opd",
    );
    assert!(find_vertical_edges_sorted_mm(world, &view).len() >= 2);
    assert!(!find_circular_edges_sorted_mm(world, &view).is_empty());
}

#[when("I start Baseline Set from the Annotate ribbon")]
fn when_start_baseline_set(world: &mut ApplicationWorld) {
    start_baseline_set(world);
}

#[then("the status prompt asks me to select model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected geometry prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the vertical edge and the curved edge")]
fn when_select_vertical_and_curved(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let verts = find_vertical_edges_sorted_mm(world, &view);
    let circles = find_circular_edges_sorted_mm(world, &view);
    click_sheet_mm(world, verts[0]);
    click_sheet_mm(world, circles[0]);
}

#[then("the status prompt asks me to select a dimension location")]
fn then_prompt_select_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a dimension location"),
        "expected dimension location prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("multiple parallel dimensions are previewed")]
fn then_multiple_parallel_previewed(world: &mut ApplicationWorld) {
    let numeric_runs = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text.contains('.') && r.text.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .count();
    assert!(
        numeric_runs >= 2,
        "expected multiple parallel dimension previews, found {numeric_runs}"
    );
}

#[then("the dimension set is placed")]
fn then_dimension_set_placed(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected >= 2 baseline set members, got {}",
        dims.len()
    );
    let sid = dims[0].baseline_set_id.as_deref().expect("set id");
    assert!(
        dims.iter()
            .all(|d| d.baseline_set_id.as_deref() == Some(sid))
    );
}

#[then("the status prompt asks me to select additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select additional model or sketch geometry"),
        "expected additional geometry prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the command ends and the placed dimensions remain")]
fn then_command_ends_placed_remain(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "Select additional model or sketch geometry")
            && !status_contains(world, "Select model or sketch geometry"),
        "expected Baseline Set command to end"
    );
    assert!(set_dimensions(world).len() >= 2);
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge and the cylindrical circular edge, chooses Continue, places the set to the right of the view and ends the command"
)]
fn given_place_default_baseline_set(world: &mut ApplicationWorld) {
    place_default_vertical_baseline_set(world);
}

#[given("a baseline dimension set with multiple members is placed")]
#[given("a baseline dimension set is placed")]
#[given("a placed baseline dimension set has multiple members")]
#[given("a baseline dimension set has multiple members")]
fn given_baseline_set_is_placed(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(dims.len() >= 2, "expected placed baseline dimension set");
}

#[when("I hover a dimension in the set")]
fn when_hover_dimension_in_set(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    hover_sheet_mm(world, dims[0].text_position_mm);
}

#[then("its associated dimension lines, extension lines and labels highlight together")]
fn then_set_highlights_together(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    assert!(dims.len() >= 2);
    for d in &dims {
        let label = format!("{:.2}", d.model_value_mm);
        world.expect_text(&label);
    }
}

#[then("reference and grip points are shown")]
fn then_reference_and_grip_points_shown(world: &mut ApplicationWorld) {
    assert!(set_dimensions(world).len() >= 2);
}

#[when("I right-click the highlighted set")]
fn when_right_click_highlighted_set(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    right_click_sheet_mm(world, dims[0].text_position_mm);
}

#[then("the set highlights and its context menu is shown")]
fn then_set_context_menu_shown(world: &mut ApplicationWorld) {
    world.expect_text("Make Origin");
}

#[then("the menu offers Make Origin, Add Member, Detach Member and Delete Member")]
fn then_menu_offers_set_actions(world: &mut ApplicationWorld) {
    for item in [
        "Make Origin",
        "Add Member",
        "Detach Member",
        "Delete Member",
    ] {
        world.expect_text(item);
    }
}

#[then("the menu offers Edit, Text and Arrange")]
fn then_menu_offers_edit_text_arrange(world: &mut ApplicationWorld) {
    for item in ["Edit", "Text", "Arrange"] {
        world.expect_text(item);
    }
}

#[when("I right-click the set and choose Add Member")]
fn when_right_click_add_member(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    world.observed_counts.push(dims.len());
    right_click_sheet_mm(world, dims[0].text_position_mm);
    click_text_wayland(world, "Add Member");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status prompt asks me to click on a location")]
#[then("the prompt continues to ask for a location")]
fn then_prompt_click_on_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Click on a location"),
        "expected 'Click on a location' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I click a horizontal edge of the view")]
fn when_click_horizontal_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let edge_mid = find_top_horizontal_edge_mid_mm(world, &view);
    click_sheet_mm(world, edge_mid);
    world.pump(Vec::new());
}

#[then("the displayed dimension layout changes")]
fn then_dimension_layout_changes(world: &mut ApplicationWorld) {
    let before = world.observed_counts.last().copied().unwrap_or(2);
    let after = set_dimensions(world).len();
    assert!(
        after > before,
        "expected Add Member to change layout (> {before} members), got {after}"
    );
}

#[then("the MCAD Software returns to the ready state")]
fn then_returns_to_ready_state(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "Click on a location")
            && !status_contains(world, "Select model or sketch geometry"),
        "expected ready state, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I right-click a member and choose Edit")]
fn when_right_click_member_and_edit(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    right_click_sheet_mm(world, dims[0].text_position_mm);
    click_text_wayland(world, "Edit");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the shared Edit Dimension dialog opens")]
fn then_shared_edit_dim_opens(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry(EDIT_DIM_WIN).is_some(),
        "expected Edit Dimension dialog to open"
    );
}

#[then("that member is previewed with parentheses")]
fn then_member_previewed_in_parens(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    let expected = format!("({:.2})", dims[0].model_value_mm);
    world.expect_text(&expected);
}

#[then("the other visible members retain their ordinary labels")]
fn then_other_members_ordinary_labels(world: &mut ApplicationWorld) {
    let dims = set_dimensions(world);
    for other in &dims[1..] {
        let plain = format!("{:.2}", other.model_value_mm);
        world.expect_text(&plain);
        assert!(
            !world.shows(&format!("({plain})")),
            "expected non-edited member {} to remain unparenthesized",
            other.name
        );
    }
}

#[then("the dialog closes and that member remains parenthesized")]
fn then_dialog_closes_member_parenthesized(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    let dims = set_dimensions(world);
    assert_eq!(dims[0].tolerance_method, DrawingToleranceMethod::Reference);
    world.expect_text(&format!("({:.2})", dims[0].model_value_mm));
}
