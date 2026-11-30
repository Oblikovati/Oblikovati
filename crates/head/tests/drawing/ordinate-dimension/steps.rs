// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/drawing/ordinate-dimension/ordinate-dimension.feature`.
#[path = "helpers.rs"]
pub(super) mod helpers;
use super::drawing_base_view::helpers::click_text_wayland;
use super::*;
use cucumber::{given, then, when};
use helpers::*;

const BLOCK_CIRCLE_FIXTURE: &str =
    "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd";

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd`"
)]
fn given_place_top_block_circle_view(world: &mut ApplicationWorld) {
    let _ = place_top_fixture_view(world, BLOCK_CIRCLE_FIXTURE);
}

#[given("the view shows a block corner and the cylindrical body's circular edge")]
fn given_view_shows_corner_and_circle(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let _ = view_block_corner_mm(world, &view);
    let _ = find_circular_edge_mm(world, &view);
}

#[when("I start Ordinate from the Annotate ribbon")]
fn when_start_ordinate(world: &mut ApplicationWorld) {
    start_ordinate(world);
}

#[then("the status prompt asks me to select a view")]
fn then_prompt_select_view(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a view"),
        "expected 'Select a view' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the view")]
fn when_select_view(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let [bmin, bmax] = view_bounds(world, &view);
    click_sheet_mm(
        world,
        [0.5 * (bmin[0] + bmax[0]), 0.5 * (bmin[1] + bmax[1])],
    );
}

#[then("the status prompt asks for an origin location")]
fn then_prompt_origin_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select origin location"),
        "expected 'Select origin location' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("a quartered circular origin indicator follows the pointer")]
fn then_origin_indicator_follows_pointer(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let [bmin, bmax] = view_bounds(world, &view);
    let probe = [
        0.5 * (bmin[0] + bmax[0]) + 5.0,
        0.5 * (bmin[1] + bmax[1]) + 5.0,
    ];
    hover_sheet_mm(world, probe);
    assert!(
        status_contains(world, "Select origin location"),
        "expected origin-placement stage with pointer-following indicator"
    );
}

#[when("I select the view corner as the origin")]
fn when_select_view_corner_origin(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let corner = view_block_corner_mm(world, &view);
    click_sheet_mm(world, corner);
}

#[then("the indicator remains at the corner")]
fn then_indicator_remains_at_corner(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let [_, bmax] = view_bounds(world, &view);
    hover_sheet_mm(world, [bmax[0] + 15.0, bmax[1] + 15.0]);
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected fixed origin indicator and geometry-selection stage"
    );
}

#[then("the status prompt asks for model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected 'Select model or sketch geometry' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the curved edge")]
fn when_select_curved_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let circle_pt = find_circular_edge_mm(world, &view);
    click_sheet_mm(world, circle_pt);
}

#[then("the status prompt asks for a dimension location")]
fn then_prompt_dimension_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a dimension location"),
        "expected 'Select a dimension location' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("coordinate labels are previewed")]
fn then_coordinate_labels_previewed(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let [bmin, bmax] = view_bounds(world, &view);
    hover_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    let numeric_runs = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text.contains('.') && r.text.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .count();
    assert!(
        numeric_runs >= 2,
        "expected previewed coordinate labels, found {numeric_runs} in {:?}",
        world.text()
    );
}

#[then("the ordinate labels are placed")]
fn then_ordinate_labels_placed(world: &mut ApplicationWorld) {
    let ords = active_ordinates(world);
    let origins = active_ordinate_origins(world);
    assert!(
        ords.len() >= 2,
        "expected placed ordinate labels, got {}",
        ords.len()
    );
    assert_eq!(origins.len(), 1, "expected one placed ordinate origin");
    assert!(origins[0].indicator_visible);
}

#[then("the status prompt offers additional points or completion")]
fn then_prompt_additional_or_completion(world: &mut ApplicationWorld) {
    assert!(
        status_contains(
            world,
            "Select additional geometry or right-click and choose OK"
        ),
        "expected additional points/completion prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I right-click and choose OK")]
fn when_right_click_ok(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the command ends and the ordinate labels and origin indicator remain")]
fn then_command_ends_and_ordinates_remain(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "Select additional geometry")
            && !status_contains(world, "Select a view")
            && !status_contains(world, "Select origin location"),
        "expected Ordinate command to have ended, status: {:?}",
        world.window_text("##status-bar")
    );
    let ords = active_ordinates(world);
    let origins = active_ordinate_origins(world);
    assert!(ords.len() >= 2, "expected ordinate labels to remain");
    assert_eq!(origins.len(), 1, "expected origin to remain");
    assert!(
        origins[0].indicator_visible,
        "expected origin indicator visible"
    );
}

#[given(
    "the user starts Ordinate, selects the view and its block corner as the origin, selects the circular edge, chooses Continue, places the dimensions to the right and finishes the command"
)]
fn given_place_ordinate_and_finish(world: &mut ApplicationWorld) {
    place_default_ordinate_dimensions(world);
}

#[given("ordinate dimensions and their origin indicator are visible")]
fn given_ordinates_and_origin_visible(world: &mut ApplicationWorld) {
    let ords = active_ordinates(world);
    let origins = active_ordinate_origins(world);
    assert!(ords.len() >= 2, "expected visible ordinate dimensions");
    assert_eq!(origins.len(), 1, "expected one ordinate origin");
    assert!(
        origins[0].indicator_visible,
        "expected visible origin indicator"
    );
}

#[when("I right-click one ordinate and choose Hide Origin Indicator")]
fn when_right_click_ordinate_hide_origin(world: &mut ApplicationWorld) {
    let ords = active_ordinates(world);
    assert!(!ords.is_empty(), "expected at least one ordinate");
    right_click_sheet_mm(world, ords[0].text_position_mm);
    world.expect_text("Hide Origin Indicator");
    click_text_wayland(world, "Hide Origin Indicator");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the origin indicator disappears and the ordinate labels remain")]
fn then_origin_disappears_labels_remain(world: &mut ApplicationWorld) {
    let ords = active_ordinates(world);
    let origins = active_ordinate_origins(world);
    assert!(ords.len() >= 2, "expected ordinate labels to remain");
    assert_eq!(origins.len(), 1, "expected origin reference preserved");
    assert!(
        !origins[0].indicator_visible,
        "expected origin indicator hidden"
    );
}

#[when("I reopen the ordinate context menu")]
fn when_reopen_ordinate_context_menu(world: &mut ApplicationWorld) {
    let ords = active_ordinates(world);
    assert!(!ords.is_empty(), "expected at least one ordinate");
    right_click_sheet_mm(world, ords[0].text_position_mm);
    world.expect_text("Hide Origin Indicator");
}

#[then("Hide Origin Indicator is checked")]
fn then_hide_origin_indicator_checked(world: &mut ApplicationWorld) {
    assert!(
        world.checked("Hide Origin Indicator"),
        "expected 'Hide Origin Indicator' to be checked"
    );
}

#[when("I choose Hide Origin Indicator again")]
fn when_choose_hide_origin_indicator_again(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Hide Origin Indicator");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the origin indicator is visible again")]
fn then_origin_indicator_visible_again(world: &mut ApplicationWorld) {
    let origins = active_ordinate_origins(world);
    assert_eq!(origins.len(), 1, "expected origin reference preserved");
    assert!(
        origins[0].indicator_visible,
        "expected origin indicator visible again"
    );
}
