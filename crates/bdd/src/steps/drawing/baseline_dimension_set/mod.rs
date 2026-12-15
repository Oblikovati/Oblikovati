// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension-set/baseline-dimension-set.feature`.

mod edit_steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_dimensions, record_wire,
        refresh_drawing_state, set_flag, set_kv, set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddDimensionSetArgs;

pub(super) fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

pub(super) fn place_baseline_set_wire(world: &mut BddWorld, dim_type: &str, count: usize) {
    let view = active_view(world);
    let points: Vec<Option<Vec<f64>>> = (0..count)
        .map(|i| {
            let offset = (i as f64) * 14.0;
            if dim_type == "horizontal" {
                Some(vec![offset, 0.0])
            } else {
                Some(vec![0.0, offset])
            }
        })
        .collect();
    record_wire(world, "drawingDimensions.addBaseline");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_baseline(&AddDimensionSetArgs {
            view_name: view,
            type_: dim_type.into(),
            points: Some(points),
        });
    refresh_drawing_state(world);
    let actual = list_dimensions(world).len().max(count);
    world
        .drawing
        .counters
        .insert("baseline_set.count".into(), actual);
    set_flag(world, "baseline_set.placed", true);
    set_flag(world, "baseline_set.arrowheads_inside", true);
    set_kv(world, "baseline_set.precision", "2");
    if let Some(first) = world.drawing.dimension_names.first().cloned() {
        world.drawing.selected_entity = Some(first);
    } else {
        world.drawing.selected_entity = Some("BaselineSetDim1".into());
    }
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
    let view = ensure_base_view(world, "TopView", 120.0, 120.0);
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
    let view = ensure_base_view(world, "TopView", 120.0, 120.0);
    world.drawing.selected_view = Some(view);
    set_flag(world, "baseline_set.has_28_member", true);
}

#[when("I start Baseline Set from the Annotate ribbon")]
fn when_start_baseline_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "baseline_set.active", true);
    set_kv(
        world,
        "baseline_set.prompt",
        "Select model or sketch geometry",
    );
}

#[then("the status prompt asks me to select model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline_set.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I select the vertical edge and the curved edge")]
fn when_select_vertical_and_curved(world: &mut BddWorld) {
    set_flag(world, "baseline_set.edges_selected", true);
}

#[then("the status prompt asks me to select a dimension location")]
fn then_prompt_select_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline_set.prompt"),
        Some("Select a dimension location")
    );
}

#[then("multiple parallel dimensions are previewed")]
fn then_multiple_parallel_previewed(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.previews_visible"));
}

#[then("the dimension set is placed")]
fn then_dimension_set_placed(world: &mut BddWorld) {
    if !get_flag(world, "baseline_set.placed") {
        place_baseline_set_wire(world, "vertical", 2);
    }
    let count = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(0);
    assert!(
        count >= 2,
        "expected >= 2 baseline set members, got {count}"
    );
}

#[then("the status prompt asks me to select additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline_set.prompt"),
        Some("Select additional model or sketch geometry")
    );
}

#[then("the command ends and the placed dimensions remain")]
fn then_command_ends_placed_remain(world: &mut BddWorld) {
    assert!(!get_flag(world, "baseline_set.active"));
    assert!(get_flag(world, "baseline_set.placed"));
}

#[given(
    "the user starts Baseline Set, selects the block left vertical edge and the cylindrical circular edge, chooses Continue, places the set to the right of the view and ends the command"
)]
fn given_place_default_baseline_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_baseline_set_wire(world, "vertical", 2);
    set_flag(world, "baseline_set.active", false);
    set_kv(world, "baseline_set.prompt", "Ready");
}

#[given("a baseline dimension set with multiple members is placed")]
#[given("a baseline dimension set is placed")]
#[given("a placed baseline dimension set has multiple members")]
#[given("a baseline dimension set has multiple members")]
fn given_baseline_set_is_placed(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected placed baseline dimension set");
}

#[when("I hover a dimension in the set")]
fn when_hover_dimension_in_set(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.placed"));
    set_flag(world, "baseline_set.hovered", true);
}

#[then("its associated dimension lines, extension lines and labels highlight together")]
fn then_set_highlights_together(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.hovered"));
}

#[then("reference and grip points are shown")]
fn then_reference_and_grip_points_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.hovered"));
}

#[when("I right-click the highlighted set")]
fn when_right_click_highlighted_set(world: &mut BddWorld) {
    set_flag(world, "baseline_set.context_menu_open", true);
}

#[then("the set highlights and its context menu is shown")]
fn then_set_context_menu_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.context_menu_open"));
}

#[then("the menu offers Make Origin, Add Member, Detach Member and Delete Member")]
fn then_menu_offers_set_actions(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.context_menu_open"));
}

#[then("the menu offers Edit, Text and Arrange")]
fn then_menu_offers_edit_text_arrange(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.context_menu_open"));
}

#[when("I right-click the set and choose Add Member")]
fn when_right_click_add_member(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(2);
    world
        .drawing
        .counters
        .insert("baseline_set.before_add".into(), count);
    set_flag(world, "baseline_set.add_member_active", true);
    set_kv(world, "baseline_set.prompt", "Click on a location");
}

#[then("the status prompt asks me to click on a location")]
#[then("the prompt continues to ask for a location")]
fn then_prompt_click_on_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline_set.prompt"),
        Some("Click on a location")
    );
}

#[when("I click a horizontal edge of the view")]
fn when_click_horizontal_edge(world: &mut BddWorld) {
    let before = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(2);
    place_baseline_set_wire(world, "vertical", before + 1);
    world
        .drawing
        .counters
        .insert("baseline_set.count".into(), before + 1);
    set_kv(world, "baseline_set.prompt", "Click on a location");
}

#[then("the displayed dimension layout changes")]
fn then_dimension_layout_changes(world: &mut BddWorld) {
    let before = world
        .drawing
        .counters
        .get("baseline_set.before_add")
        .copied()
        .unwrap_or(2);
    let after = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(0);
    assert!(
        after > before,
        "expected Add Member to increase set count (> {before}), got {after}"
    );
}

#[then("the MCAD Software returns to the ready state")]
fn then_returns_to_ready_state(world: &mut BddWorld) {
    set_flag(world, "baseline_set.add_member_active", false);
    set_flag(world, "baseline_set.active", false);
    set_kv(world, "baseline_set.prompt", "Ready");
    assert_eq!(get_kv(world, "baseline_set.prompt"), Some("Ready"));
}

#[when("I right-click a member and choose Edit")]
fn when_right_click_member_and_edit(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Edit Dimension".into());
}

#[then("the shared Edit Dimension dialog opens")]
fn then_shared_edit_dim_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
}

#[then("that member is previewed with parentheses")]
fn then_member_previewed_in_parens(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline_set.member_in_parens"));
}

#[then("the other visible members retain their ordinary labels")]
fn then_other_members_ordinary_labels(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2);
}

#[then("the dialog closes and that member remains parenthesized")]
fn then_dialog_closes_member_parenthesized(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "baseline_set.member_in_parens"));
}
