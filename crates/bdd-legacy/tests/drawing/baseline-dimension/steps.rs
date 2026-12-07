// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/baseline-dimension/baseline-dimension.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DrawingDimensionKind;

mod helpers;
use helpers::*;

#[given("the user places a top base view of `fixtures/cad/combine/three-bodies.opd`")]
fn background_place_three_bodies_top(world: &mut ApplicationWorld) {
    place_top_three_bodies_view(world);
}

#[given(
    "the view shows the block's left vertical edge and two separate cylindrical circular edges"
)]
fn background_verify_three_bodies_edges(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let _ = find_left_vertical_edge_mid_mm(world, &view);
    let circles = find_circular_edges_sorted_mm(world, &view);
    assert!(
        circles.len() >= 2,
        "expected two separate cylindrical circular edges in {view:?}, found {}",
        circles.len()
    );
}

#[when("I choose Baseline Dimension from the Annotate ribbon")]
fn when_choose_baseline_dimension(world: &mut ApplicationWorld) {
    start_baseline_dimension(world);
}

#[then("the Baseline control is highlighted")]
fn then_baseline_control_highlighted(world: &mut ApplicationWorld) {
    world.expect_text("Baseline");
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected Baseline Dimension active, status: {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the block left vertical edge and the left circular edge")]
fn when_select_left_vertical_and_left_circle(world: &mut ApplicationWorld) {
    select_left_vertical_and_left_circle(world);
}

#[then("the status prompt still requests model or sketch geometry")]
fn then_status_still_requests_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected geometry prompt to remain active, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the marking menu offers Continue and Cancel")]
fn then_marking_menu_continue_cancel(world: &mut ApplicationWorld) {
    world.expect_text("Continue");
    world.expect_text("Cancel");
}

#[then("the context menu offers Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut ApplicationWorld) {
    for item in ["Zoom", "Pan", "Previous View", "How To"] {
        world.expect_text(item);
    }
}

#[given(
    "the user starts Baseline Dimension and selects the block left vertical edge and the left circular edge"
)]
fn given_start_baseline_and_select_edges(world: &mut ApplicationWorld) {
    start_baseline_dimension(world);
    select_left_vertical_and_left_circle(world);
}

#[given("Baseline Dimension is active")]
fn given_baseline_active(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected Baseline Dimension active, status: {:?}",
        world.window_text("##status-bar")
    );
}

#[given("the vertical and opposite curved view edges are selected")]
fn given_vertical_and_curved_selected(world: &mut ApplicationWorld) {
    assert!(status_contains(world, "Select model or sketch geometry"));
}

#[when("I right-click and choose Continue")]
fn when_right_click_and_continue(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status prompt requests a dimension location")]
fn then_status_requests_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a dimension location"),
        "expected dimension location prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("multiple vertical dimension previews appear beside the view")]
fn then_multiple_vertical_previews_appear(world: &mut ApplicationWorld) {
    assert!(status_contains(world, "Select a dimension location"));
    let numeric_runs = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text.contains('.') && r.text.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .count();
    assert!(
        numeric_runs >= 2,
        "expected multiple vertical dimension previews, found {numeric_runs} in {:?}",
        world.text()
    );
}

#[when("I click a location to the right of the view")]
fn when_click_location_right_of_view(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    world.pump(Vec::new());
}

#[then("the dimensions remain visible on the sheet")]
fn then_dimensions_remain_visible(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(
        dims.len() >= 2
            && dims
                .iter()
                .all(|d| d.kind == DrawingDimensionKind::LinearVertical),
        "expected >= 2 placed vertical baseline dimensions, got {}",
        dims.len()
    );
}

#[then("the status prompt requests additional model or sketch geometry")]
#[given("the command requests additional model or sketch geometry")]
#[then("the command still requests additional model or sketch geometry")]
fn status_requests_additional_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select additional model or sketch geometry"),
        "expected additional geometry prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I right-click and choose Done")]
fn when_right_click_and_done(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Done");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the placed annotations remain visible")]
fn then_placed_annotations_remain_visible(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(dims.len() >= 2, "expected placed baseline annotations");
    assert!(
        !status_contains(world, "Select additional model or sketch geometry")
            && !status_contains(world, "Select model or sketch geometry"),
        "expected Baseline Dimension command to have ended"
    );
}

#[given(
    "the user chooses Continue, places the dimensions to the right of the view and ends the command"
)]
fn given_continue_place_and_end(world: &mut ApplicationWorld) {
    choose_continue_and_place_right(world);
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Done");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("several baseline dimensions are placed on a drawing view")]
fn given_several_baseline_dims_placed(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected several placed baseline dimensions"
    );
}

#[when("I right-click one baseline annotation")]
fn when_right_click_one_baseline_annotation(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    let first = dims.first().expect("first baseline dimension");
    right_click_sheet_mm(world, first.text_position_mm);
}

#[then("that annotation is highlighted with grips")]
fn then_annotation_highlighted_with_grips(world: &mut ApplicationWorld) {
    world.expect_text("Edit");
    let first = active_dimensions(world)
        .into_iter()
        .next()
        .expect("selected baseline dimension");
    let grip_points = [
        first.anchor_start_mm,
        first.anchor_end_mm,
        first.text_position_mm,
    ];
    let has_green_grip = grip_points.iter().any(|&mm| {
        let [cx, cy] = sheet_mm_to_pixels(world, mm);
        (-3..=3).any(|dy| {
            (-3..=3).any(|dx| {
                let x = (cx + dx).max(0) as usize;
                let y = (cy + dy).max(0) as usize;
                let [r, g, b, _] = world.pixel_at([x, y]);
                g > r.saturating_add(40) && g > b.saturating_add(40)
            })
        })
    });
    assert!(
        has_green_grip,
        "expected green selection highlight and grips on selected baseline dimension"
    );
}

#[then("its context menu offers Edit, Text, Options, Precision and Move Dimension")]
fn then_context_menu_offers_edit_items(world: &mut ApplicationWorld) {
    for item in ["Edit", "Text", "Options", "Precision", "Move Dimension"] {
        world.expect_text(item);
    }
}

#[then("the Edit Dimension dialog opens for the selected annotation")]
fn then_edit_dimension_dialog_opens(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry(EDIT_DIM_WIN).is_some(),
        "expected Edit Dimension dialog to open"
    );
}

#[when("I choose Reference on Precision and Tolerance")]
fn when_choose_reference_on_precision_and_tolerance(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
    world.pump(Vec::new());
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Reference");
}

#[then("the selected annotation previews its value in parentheses")]
fn then_selected_previews_in_parens(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    let first = dims.first().expect("first baseline dim");
    let expected = format!("({:.2})", first.model_value_mm);
    world.expect_text(&expected);
}

#[then("the neighboring dimensions remain unchanged")]
fn then_neighboring_dimensions_unchanged(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(dims.len() >= 2);
    for neighbor in &dims[1..] {
        let plain = format!("{:.2}", neighbor.model_value_mm);
        let parens = format!("({plain})");
        world.expect_text(&plain);
        assert!(
            !world.shows(&parens),
            "expected neighbor {} to remain unparenthesized",
            neighbor.name
        );
    }
}

#[then("the dialog closes and the selected annotation retains the parentheses")]
fn then_dialog_closes_retains_parens(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    let dims = active_dimensions(world);
    let first = dims.first().expect("first baseline dim");
    let expected = format!("({:.2})", first.model_value_mm);
    world.expect_text(&expected);
}

#[given(
    "the user chooses Continue and places the dimensions to the right of the view without ending the command"
)]
fn given_continue_place_without_ending(world: &mut ApplicationWorld) {
    choose_continue_and_place_right(world);
    let count = active_dimensions(world).len();
    world.observed_counts.push(count);
}

#[given("Baseline Dimension has placed its initial dimensions from selected view edges")]
fn given_initial_baseline_placed(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(dims.len() >= 2, "expected initial baseline dimensions");
}

#[given("the same view has the separate right circular edge")]
fn given_same_view_has_right_circle(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let circles = find_circular_edges_sorted_mm(world, &view);
    assert!(circles.len() >= 2, "expected separate right circular edge");
}

#[when("I click the right circular edge")]
fn when_click_right_circular_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let circles = find_circular_edges_sorted_mm(world, &view);
    click_sheet_mm(world, *circles.last().expect("right circular edge"));
    world.pump(Vec::new());
}

#[then("another vertical dimension appears alongside the existing dimensions")]
fn then_another_vertical_dim_appears(world: &mut ApplicationWorld) {
    let before = world.observed_counts.last().copied().unwrap_or(2);
    let dims = active_dimensions(world);
    assert!(
        dims.len() > before,
        "expected additional vertical dimension (> {before}), got {}",
        dims.len()
    );
}

#[then("the existing dimensions remain visible")]
fn then_existing_dims_remain_visible(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(dims.len() >= 3, "expected existing + added dimensions");
}

#[then("the command ends and the additional annotation remains visible")]
fn then_command_ends_additional_visible(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "Select additional model or sketch geometry")
            && !status_contains(world, "Select model or sketch geometry"),
        "expected Baseline Dimension to end on Escape, status: {:?}",
        world.window_text("##status-bar")
    );
    let dims = active_dimensions(world);
    assert!(dims.len() >= 3, "expected additional annotation to remain");
}
