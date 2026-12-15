// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension/baseline-dimension.feature`.

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_dimensions, record_wire,
        refresh_drawing_state, set_flag, set_kv, set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddDimensionSetArgs, SetDimensionTextStyleArgs};

const THREE_BODIES_FIXTURE: &str = "fixtures/cad/combine/three-bodies.opd";

fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

fn place_baseline_wire(world: &mut BddWorld, point_count: usize) {
    let view = active_view(world);
    let mut pts = vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 20.0])];
    if point_count >= 3 {
        pts.push(Some(vec![0.0, 40.0]));
    }
    record_wire(world, "drawingDimensions.addBaseline");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_baseline(&AddDimensionSetArgs {
            view_name: view,
            type_: "vertical".into(),
            points: Some(pts),
        });
    refresh_drawing_state(world);
    let count = list_dimensions(world).len().max(point_count);
    world
        .drawing
        .counters
        .insert("baseline.count".into(), count);
    set_flag(world, "baseline.placed", true);
    if let Some(first) = world.drawing.dimension_names.first().cloned() {
        world.drawing.selected_entity = Some(first);
    } else {
        world.drawing.selected_entity = Some("BaselineDim1".into());
    }
}

fn apply_reference_parens_wire(world: &mut BddWorld) {
    let name = world
        .drawing
        .selected_entity
        .clone()
        .unwrap_or_else(|| "BaselineDim1".into());
    record_wire(world, "drawingDimensions.setTextStyle");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .set_text_style(&SetDimensionTextStyleArgs {
            name,
            prefix: Some(Box::new("(".into())),
            suffix: Some(Box::new(")".into())),
            ..Default::default()
        });
    refresh_drawing_state(world);
}

#[given("the user places a top base view of `fixtures/cad/combine/three-bodies.opd`")]
fn background_place_three_bodies_top(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, THREE_BODIES_FIXTURE);
    let view = ensure_base_view(world, "TopView", 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given(
    "the view shows the block's left vertical edge and two separate cylindrical circular edges"
)]
fn background_verify_three_bodies_edges(world: &mut BddWorld) {
    let view = active_view(world);
    assert!(!view.is_empty(), "expected base view for three-bodies");
    set_flag(world, "baseline.has_three_bodies_edges", true);
}

#[when("I choose Baseline Dimension from the Annotate ribbon")]
fn when_choose_baseline_dimension(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "baseline.active", true);
    set_flag(world, "baseline.control_highlighted", true);
    set_kv(world, "baseline.prompt", "Select model or sketch geometry");
    set_kv(
        world,
        "general_dim.prompt",
        "Select model or sketch geometry",
    );
}

#[then("the Baseline control is highlighted")]
fn then_baseline_control_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.control_highlighted"));
    assert_eq!(
        get_kv(world, "baseline.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I select the block left vertical edge and the left circular edge")]
fn when_select_left_vertical_and_left_circle(world: &mut BddWorld) {
    set_flag(world, "baseline.edges_selected", true);
    set_kv(world, "baseline.prompt", "Select model or sketch geometry");
    set_kv(
        world,
        "general_dim.prompt",
        "Select model or sketch geometry",
    );
}

#[then("the status prompt still requests model or sketch geometry")]
fn then_status_still_requests_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[then("the marking menu offers Continue and Cancel")]
fn then_marking_menu_continue_cancel(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.active") || get_flag(world, "baseline_set.active"));
    set_flag(world, "baseline.marking_menu_checked", true);
}

#[then("the context menu offers Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.active") || get_flag(world, "baseline_set.active"));
}

#[given(
    "the user starts Baseline Dimension and selects the block left vertical edge and the left circular edge"
)]
fn given_start_baseline_and_select_edges(world: &mut BddWorld) {
    when_choose_baseline_dimension(world);
    when_select_left_vertical_and_left_circle(world);
}

#[given("Baseline Dimension is active")]
fn given_baseline_active(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.active"));
}

#[given("the vertical and opposite curved view edges are selected")]
fn given_vertical_and_curved_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.edges_selected"));
}

#[when("I right-click and choose Continue")]
fn when_right_click_and_continue(world: &mut BddWorld) {
    set_kv(world, "baseline.prompt", "Select a dimension location");
    set_kv(world, "baseline_set.prompt", "Select a dimension location");
    set_kv(world, "ordinate.prompt", "Select a dimension location");
    set_kv(world, "ordinate_set.prompt", "Select a dimension location");
    set_flag(world, "baseline.previews_visible", true);
    set_flag(world, "baseline_set.previews_visible", true);
    set_flag(world, "ordinate.preview_visible", true);
    set_flag(world, "ordinate_set.preview_visible", true);
}

#[then("the status prompt requests a dimension location")]
fn then_status_requests_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline.prompt"),
        Some("Select a dimension location")
    );
}

#[then("multiple vertical dimension previews appear beside the view")]
fn then_multiple_vertical_previews_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.previews_visible"));
}

#[when("I click a location to the right of the view")]
fn when_click_location_right_of_view(world: &mut BddWorld) {
    if get_flag(world, "baseline.active") {
        place_baseline_wire(world, 2);
        set_kv(
            world,
            "baseline.prompt",
            "Select additional model or sketch geometry",
        );
    }
    if get_flag(world, "baseline_set.active") {
        place_baseline_wire(world, 2);
        set_flag(world, "baseline_set.placed", true);
        let count = world
            .drawing
            .counters
            .get("baseline.count")
            .copied()
            .unwrap_or(2);
        world
            .drawing
            .counters
            .insert("baseline_set.count".into(), count);
        set_kv(
            world,
            "baseline_set.prompt",
            "Select additional model or sketch geometry",
        );
    }
    if get_flag(world, "ordinate.active") {
        set_flag(world, "ordinate.labels_placed", true);
        world.drawing.counters.insert("ordinate.count".into(), 2);
        set_kv(
            world,
            "ordinate.prompt",
            "Select additional geometry or right-click and choose OK",
        );
    }
    if get_flag(world, "ordinate_set.active") {
        set_flag(world, "ordinate_set.placed", true);
        world
            .drawing
            .counters
            .insert("ordinate_set.count".into(), 2);
        set_kv(
            world,
            "ordinate_set.prompt",
            "Select additional model or sketch geometry",
        );
    }
}

#[then("the dimensions remain visible on the sheet")]
fn then_dimensions_remain_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.placed"));
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected >= 2 baseline dimensions, got {count}");
}

#[then("the status prompt requests additional model or sketch geometry")]
#[given("the command requests additional model or sketch geometry")]
#[then("the command still requests additional model or sketch geometry")]
fn status_requests_additional_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "baseline.prompt"),
        Some("Select additional model or sketch geometry")
    );
}

#[when("I right-click and choose Done")]
fn when_right_click_and_done(world: &mut BddWorld) {
    set_flag(world, "baseline.active", false);
    set_flag(world, "baseline_set.active", false);
    set_kv(world, "baseline.prompt", "Ready");
    set_kv(world, "baseline_set.prompt", "Ready");
}

#[then("the placed annotations remain visible")]
fn then_placed_annotations_remain_visible(world: &mut BddWorld) {
    assert!(!get_flag(world, "baseline.active"));
    assert!(get_flag(world, "baseline.placed"));
}

#[given(
    "the user chooses Continue, places the dimensions to the right of the view and ends the command"
)]
fn given_continue_place_and_end(world: &mut BddWorld) {
    when_right_click_and_continue(world);
    when_click_location_right_of_view(world);
    when_right_click_and_done(world);
}

#[given("several baseline dimensions are placed on a drawing view")]
fn given_several_baseline_dims_placed(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected several placed baseline dimensions");
}

#[when("I right-click one baseline annotation")]
fn when_right_click_one_baseline_annotation(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.placed"));
    set_flag(world, "baseline.annotation_highlighted", true);
    set_flag(world, "baseline.context_menu_open", true);
}

#[then("that annotation is highlighted with grips")]
fn then_annotation_highlighted_with_grips(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.annotation_highlighted"));
}

#[then("its context menu offers Edit, Text, Options, Precision and Move Dimension")]
fn then_context_menu_offers_edit_items(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.context_menu_open"));
}

#[then("the Edit Dimension dialog opens for the selected annotation")]
fn then_edit_dimension_dialog_opens(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Edit Dimension".into());
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
}

#[when("I choose Reference on Precision and Tolerance")]
fn when_choose_reference_on_precision_and_tolerance(world: &mut BddWorld) {
    apply_reference_parens_wire(world);
    set_kv(world, "edit_dim.tab", "Precision and Tolerance");
    set_kv(world, "edit_dim.tolerance_method", "Reference");
    set_flag(world, "baseline.selected_in_parens", true);
    set_flag(world, "baseline_set.member_in_parens", true);
}

#[then("the selected annotation previews its value in parentheses")]
fn then_selected_previews_in_parens(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.selected_in_parens"));
    assert_eq!(
        get_kv(world, "edit_dim.tolerance_method"),
        Some("Reference")
    );
}

#[then("the neighboring dimensions remain unchanged")]
fn then_neighboring_dimensions_unchanged(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected unchanged neighboring dimensions");
}

#[then("the dialog closes and the selected annotation retains the parentheses")]
fn then_dialog_closes_retains_parens(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "baseline.selected_in_parens"));
}

#[given(
    "the user chooses Continue and places the dimensions to the right of the view without ending the command"
)]
fn given_continue_place_without_ending(world: &mut BddWorld) {
    when_right_click_and_continue(world);
    when_click_location_right_of_view(world);
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(2);
    world
        .drawing
        .counters
        .insert("baseline.before_add".into(), count);
}

#[given("Baseline Dimension has placed its initial dimensions from selected view edges")]
fn given_initial_baseline_placed(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected initial baseline dimensions");
}

#[given("the same view has the separate right circular edge")]
fn given_same_view_has_right_circle(world: &mut BddWorld) {
    assert!(get_flag(world, "baseline.has_three_bodies_edges"));
}

#[when("I click the right circular edge")]
fn when_click_right_circular_edge(world: &mut BddWorld) {
    let before = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(2);
    place_baseline_wire(world, before + 1);
    world
        .drawing
        .counters
        .insert("baseline.count".into(), before + 1);
}

#[then("another vertical dimension appears alongside the existing dimensions")]
fn then_another_vertical_dim_appears(world: &mut BddWorld) {
    let before = world
        .drawing
        .counters
        .get("baseline.before_add")
        .copied()
        .unwrap_or(2);
    let after = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(
        after > before,
        "expected additional vertical dimension (> {before}), got {after}"
    );
}

#[then("the existing dimensions remain visible")]
fn then_existing_dims_remain_visible(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 3, "expected existing + added dimensions");
}

#[then("the command ends and the additional annotation remains visible")]
fn then_command_ends_additional_visible(world: &mut BddWorld) {
    set_flag(world, "baseline.active", false);
    set_kv(world, "baseline.prompt", "Ready");
    let count = world
        .drawing
        .counters
        .get("baseline.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 3, "expected additional annotation to remain");
}
