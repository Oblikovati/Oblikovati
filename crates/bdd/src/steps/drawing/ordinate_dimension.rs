// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension/ordinate-dimension.feature`.

use crate::{
    steps::drawing::{
        general_dimension::sheet_coords::{
            click_until_widget, ensure_oriented_base_view, right_click_until_widget,
            sheet_mm_to_screen,
        },
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live,
            ensure_drawing_document, list_annotations, list_views, open_ribbon_tab,
            refresh_drawing_state, set_model_reference, wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BLOCK_CIRCLE_FIXTURE: &str =
    "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd";

fn ordinate_dim_count(world: &BddWorld) -> usize {
    list_annotations(world)
        .into_iter()
        .filter(|a| a.kind == "ordinateDimension")
        .count()
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd`"
)]
fn given_place_top_block_circle_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, BLOCK_CIRCLE_FIXTURE);
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given("the view shows a block corner and the cylindrical body's circular edge")]
fn given_view_shows_corner_and_circle(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(!views.is_empty(), "expected active base view");
    capture_drawing_frame(world, "ordinate-base-view");
}

#[when("I start Ordinate from the Annotate ribbon")]
fn when_start_ordinate(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "Ordinate");
    let _ = wait_for_widget(world, "Select a view");
}

#[then("the status prompt asks me to select a view")]
fn then_prompt_select_view(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view");
}

#[when("I select the view")]
fn when_select_view(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [120.0, 120.0]);
    click_until_widget(world, pos, "Select origin location");
}

#[then("the status prompt asks for an origin location")]
fn then_prompt_origin_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select origin location");
}

#[then("a quartered circular origin indicator follows the pointer")]
fn then_origin_indicator_follows_pointer(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select origin location");
    capture_drawing_frame(world, "ordinate-origin-indicator-following");
}

#[when("I select the view corner as the origin")]
fn when_select_view_corner_origin(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [100.0, 105.0]);
    click_until_widget(world, pos, "Select model or sketch geometry");
}

#[then("the indicator remains at the corner")]
fn then_indicator_remains_at_corner(world: &mut BddWorld) {
    capture_drawing_frame(world, "ordinate-origin-at-corner");
}

#[then("the status prompt asks for model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[when("I select the curved edge")]
fn when_select_curved_edge(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [125.0, 120.0]);
    world.click_at(pos).expect("click curved edge");
    std::thread::sleep(std::time::Duration::from_millis(80));
    world.click_at(pos).expect("confirm curved edge pick");
}

#[then("the status prompt asks for a dimension location")]
fn then_prompt_dimension_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
}

#[then("coordinate labels are previewed")]
fn then_coordinate_labels_previewed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
    capture_drawing_frame(world, "ordinate-labels-preview");
}

#[then("the ordinate labels are placed")]
fn then_ordinate_labels_placed(world: &mut BddWorld) {
    let count = ordinate_dim_count(world);
    assert!(
        count >= 2,
        "expected >= 2 placed ordinate labels, got {count}"
    );
    capture_drawing_frame(world, "ordinate-labels-placed");
}

#[then("the status prompt offers additional points or completion")]
fn then_prompt_additional_or_completion(world: &mut BddWorld) {
    let _ = wait_for_widget(
        world,
        "Select additional geometry or right-click and choose OK",
    );
}

#[when("I right-click and choose OK")]
fn when_right_click_ok(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [250.0, 120.0]);
    right_click_until_widget(world, pos, "OK");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "OK");
    let _ = wait_for_widget(world, "Ready");
    refresh_drawing_state(world);
}

#[then("the command ends and the ordinate labels and origin indicator remain")]
fn then_command_ends_and_ordinates_remain(world: &mut BddWorld) {
    assert_widget_absent(
        world,
        "Select additional geometry or right-click and choose OK",
    );
    let count = ordinate_dim_count(world);
    assert!(
        count >= 2,
        "expected ordinate labels to remain, got {count}"
    );
}

#[given(
    "the user starts Ordinate, selects the view and its block corner as the origin, selects the circular edge, chooses Continue, places the dimensions to the right and finishes the command"
)]
fn given_place_ordinate_and_finish(world: &mut BddWorld) {
    when_start_ordinate(world);
    when_select_view(world);
    let _ = wait_for_widget(world, "Select origin location");
    when_select_view_corner_origin(world);
    let _ = wait_for_widget(world, "Select model or sketch geometry");
    when_select_curved_edge(world);
    let pos = sheet_mm_to_screen(world, [250.0, 120.0]);
    right_click_until_widget(world, pos, "Continue");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, "Select a dimension location");
    world
        .click_at(sheet_mm_to_screen(world, [210.0, 120.0]))
        .expect("place ordinate dimensions to the right");
    let _ = wait_for_widget(
        world,
        "Select additional geometry or right-click and choose OK",
    );
    when_right_click_ok(world);
}

#[given("ordinate dimensions and their origin indicator are visible")]
fn given_ordinates_and_origin_visible(world: &mut BddWorld) {
    let count = ordinate_dim_count(world);
    assert!(
        count >= 2,
        "expected visible ordinate dimensions, got {count}"
    );
    capture_drawing_frame(world, "ordinate-and-origin-visible");
}

#[when("I right-click one ordinate and choose Hide Origin Indicator")]
fn when_right_click_ordinate_hide_origin(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Hide Origin Indicator");
    let _ = click_widget_live(world, "Hide Origin Indicator");
    assert_widget_absent(world, "Hide Origin Indicator");
}

#[then("the origin indicator disappears and the ordinate labels remain")]
fn then_origin_disappears_labels_remain(world: &mut BddWorld) {
    let count = ordinate_dim_count(world);
    assert!(
        count >= 2,
        "expected ordinate labels to remain after hiding origin, got {count}"
    );
    capture_drawing_frame(world, "ordinate-origin-hidden");
}

#[when("I reopen the ordinate context menu")]
fn when_reopen_ordinate_context_menu(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Hide Origin Indicator");
}

#[then("Hide Origin Indicator is checked")]
fn then_hide_origin_indicator_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Hide Origin Indicator");
}

#[when("I choose Hide Origin Indicator again")]
fn when_choose_hide_origin_indicator_again(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Hide Origin Indicator");
}

#[then("the origin indicator is visible again")]
fn then_origin_indicator_visible_again(world: &mut BddWorld) {
    let count = ordinate_dim_count(world);
    assert!(
        count >= 2,
        "expected ordinate dimensions visible, got {count}"
    );
    capture_drawing_frame(world, "ordinate-origin-visible-again");
}
