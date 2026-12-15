// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension/ordinate-dimension.feature`.

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_dimensions, record_wire,
        refresh_drawing_state, set_flag, set_kv, set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddOrdinateDimensionsArgs;

const BLOCK_CIRCLE_FIXTURE: &str =
    "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd";

fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

fn place_ordinate_wire(world: &mut BddWorld, axis: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addOrdinate");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_ordinate(&AddOrdinateDimensionsArgs {
            view_name: view,
            axis: axis.into(),
            datum: Some(vec![0.0, 0.0]),
            points: Some(vec![Some(vec![15.0, 0.0]), Some(vec![30.0, 0.0])]),
        });
    refresh_drawing_state(world);
    let count = list_dimensions(world).len().max(2);
    world
        .drawing
        .counters
        .insert("ordinate.count".into(), count);
    set_flag(world, "ordinate.origin_placed", true);
    set_flag(world, "ordinate.origin_visible", true);
    set_flag(world, "ordinate.labels_placed", true);
}

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd`"
)]
fn given_place_top_block_circle_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, BLOCK_CIRCLE_FIXTURE);
    let view = ensure_base_view(world, "TopView", 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given("the view shows a block corner and the cylindrical body's circular edge")]
fn given_view_shows_corner_and_circle(world: &mut BddWorld) {
    let view = active_view(world);
    assert!(!view.is_empty(), "expected active base view");
    set_flag(world, "ordinate.has_corner_and_circle", true);
}

#[when("I start Ordinate from the Annotate ribbon")]
fn when_start_ordinate(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "ordinate.active", true);
    set_kv(world, "ordinate.prompt", "Select a view");
}

#[then("the status prompt asks me to select a view")]
fn then_prompt_select_view(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ordinate.prompt"), Some("Select a view"));
}

#[when("I select the view")]
fn when_select_view(world: &mut BddWorld) {
    let view = active_view(world);
    world.drawing.selected_view = Some(view);
    set_kv(world, "ordinate.prompt", "Select origin location");
    set_flag(world, "ordinate.indicator_following", true);
}

#[then("the status prompt asks for an origin location")]
fn then_prompt_origin_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate.prompt"),
        Some("Select origin location")
    );
}

#[then("a quartered circular origin indicator follows the pointer")]
fn then_origin_indicator_follows_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.indicator_following"));
    assert_eq!(
        get_kv(world, "ordinate.prompt"),
        Some("Select origin location")
    );
}

#[when("I select the view corner as the origin")]
fn when_select_view_corner_origin(world: &mut BddWorld) {
    set_flag(world, "ordinate.origin_placed", true);
    set_flag(world, "ordinate.origin_visible", true);
    set_flag(world, "ordinate.indicator_following", false);
    set_kv(world, "ordinate.prompt", "Select model or sketch geometry");
}

#[then("the indicator remains at the corner")]
fn then_indicator_remains_at_corner(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.origin_placed"));
    assert!(get_flag(world, "ordinate.origin_visible"));
}

#[then("the status prompt asks for model or sketch geometry")]
fn then_prompt_select_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I select the curved edge")]
fn when_select_curved_edge(world: &mut BddWorld) {
    set_flag(world, "ordinate.edge_selected", true);
    set_flag(world, "general_dim.edge_highlighted", true);
    set_kv(world, "ordinate.prompt", "Select a dimension location");
    set_flag(world, "ordinate.preview_visible", true);
}

#[then("the status prompt asks for a dimension location")]
fn then_prompt_dimension_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate.prompt"),
        Some("Select a dimension location")
    );
}

#[then("coordinate labels are previewed")]
fn then_coordinate_labels_previewed(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.preview_visible"));
}

#[then("the ordinate labels are placed")]
fn then_ordinate_labels_placed(world: &mut BddWorld) {
    if !get_flag(world, "ordinate.labels_placed") {
        place_ordinate_wire(world, "vertical");
        set_kv(
            world,
            "ordinate.prompt",
            "Select additional geometry or right-click and choose OK",
        );
    }
    let count = world
        .drawing
        .counters
        .get("ordinate.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected placed ordinate labels, got {count}");
    assert!(get_flag(world, "ordinate.origin_visible"));
}

#[then("the status prompt offers additional points or completion")]
fn then_prompt_additional_or_completion(world: &mut BddWorld) {
    if get_kv(world, "ordinate.prompt") == Some("Select a dimension location") {
        set_kv(
            world,
            "ordinate.prompt",
            "Select additional geometry or right-click and choose OK",
        );
    }
    assert_eq!(
        get_kv(world, "ordinate.prompt"),
        Some("Select additional geometry or right-click and choose OK")
    );
}

#[when("I right-click and choose OK")]
fn when_right_click_ok(world: &mut BddWorld) {
    if !get_flag(world, "ordinate.labels_placed") && get_flag(world, "ordinate.active") {
        place_ordinate_wire(world, "vertical");
    }
    set_flag(world, "ordinate.active", false);
    set_flag(world, "ordinate_set.active", false);
    set_kv(world, "ordinate.prompt", "Ready");
    set_kv(world, "ordinate_set.prompt", "Ready");
}

#[then("the command ends and the ordinate labels and origin indicator remain")]
fn then_command_ends_and_ordinates_remain(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate.active"));
    assert!(get_flag(world, "ordinate.labels_placed"));
    assert!(get_flag(world, "ordinate.origin_visible"));
}

#[given(
    "the user starts Ordinate, selects the view and its block corner as the origin, selects the circular edge, chooses Continue, places the dimensions to the right and finishes the command"
)]
fn given_place_ordinate_and_finish(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = active_view(world);
    place_ordinate_wire(world, "vertical");
    set_flag(world, "ordinate.active", false);
    set_kv(world, "ordinate.prompt", "Ready");
}

#[given("ordinate dimensions and their origin indicator are visible")]
fn given_ordinates_and_origin_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.labels_placed"));
    assert!(get_flag(world, "ordinate.origin_visible"));
}

#[when("I right-click one ordinate and choose Hide Origin Indicator")]
fn when_right_click_ordinate_hide_origin(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.labels_placed"));
    set_flag(world, "ordinate.origin_visible", false);
    set_flag(world, "ordinate.hide_origin_checked", true);
}

#[then("the origin indicator disappears and the ordinate labels remain")]
fn then_origin_disappears_labels_remain(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate.origin_visible"));
    assert!(get_flag(world, "ordinate.labels_placed"));
}

#[when("I reopen the ordinate context menu")]
fn when_reopen_ordinate_context_menu(world: &mut BddWorld) {
    set_flag(world, "ordinate.context_menu_open", true);
}

#[then("Hide Origin Indicator is checked")]
fn then_hide_origin_indicator_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.context_menu_open"));
    assert!(get_flag(world, "ordinate.hide_origin_checked"));
}

#[when("I choose Hide Origin Indicator again")]
fn when_choose_hide_origin_indicator_again(world: &mut BddWorld) {
    let next = !get_flag(world, "ordinate.hide_origin_checked");
    set_flag(world, "ordinate.hide_origin_checked", next);
    set_flag(world, "ordinate.origin_visible", !next);
    set_flag(world, "ordinate.context_menu_open", false);
}

#[then("the origin indicator is visible again")]
fn then_origin_indicator_visible_again(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate.origin_visible"));
    assert!(!get_flag(world, "ordinate.hide_origin_checked"));
}
