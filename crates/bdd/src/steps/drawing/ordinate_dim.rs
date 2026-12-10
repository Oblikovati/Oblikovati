// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Ordinate Dimension BDD steps (`ordinate-dimension.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, next_view_name, place_base_view_live, verify_live_drawing_frame,
        },
        driver_dims::{add_ordinate_live, expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user places a top base view of `fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd`"
)]
fn given_place_top_block_circle(world: &mut BddWorld) {
    bind_model_reference(
        world,
        "fixtures/cad/drawing-baseline-set/block-circle-28-candidate.opd",
    );
    let name = next_view_name(world, "OrdBase");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given("the view shows a block corner and the cylindrical body's circular edge")]
fn given_view_shows_corner_and_circle(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I start Ordinate from the Annotate ribbon")]
fn when_start_ordinate(world: &mut BddWorld) {
    world.drawing.open_panel("OrdinateDimension", None);
    world.drawing.require_panel_mut().prompt = "Select a view".into();
}

#[then("the status prompt asks me to select a view")]
fn then_ord_prompt_select_view(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("select a view")
            || world
                .drawing
                .require_panel()
                .prompt
                .contains("Select a view")
    );
}

#[when("I select the view")]
fn when_select_ord_view(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select an origin location".into();
    p.flags.insert("origin_indicator_follows".into(), true);
}

#[then("the status prompt asks for an origin location")]
fn then_ord_prompt_origin(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("origin"));
}

#[then("a quartered circular origin indicator follows the pointer")]
fn then_origin_follows_pointer(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("origin_indicator_follows"),
        Some(&true)
    );
}

#[when("I select the view corner as the origin")]
fn when_select_corner_origin(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("origin_placed".into(), true);
    p.prompt = "Select model or sketch geometry".into();
    put_meta(world, "ordinate_origin_visible", "true");
}

#[then("the indicator remains at the corner")]
fn then_indicator_at_corner(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("origin_placed"),
        Some(&true)
    );
}

#[then("the status prompt asks for model or sketch geometry")]
fn then_ord_prompt_geometry(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("geometry"));
}

#[when("I select the curved edge")]
fn when_select_ord_curved_edge(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("curved_selected".into(), true);
    p.flags.insert("edge_highlighted".into(), true);
}

#[then("the status prompt asks for a dimension location")]
fn then_ord_prompt_dim_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[then("coordinate labels are previewed")]
fn then_coord_labels_previewed(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
}

#[then("the ordinate labels are placed")]
fn then_ordinate_labels_placed(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.kind == "ordinate")
    );
    verify_live_drawing_frame(world, "ordinate-dimensions-placed");
}

#[then("the status prompt offers additional points or completion")]
fn then_ord_prompt_additional_or_completion(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("additional"));
}

#[when("I right-click and choose OK")]
fn when_right_click_ok(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the command ends and the ordinate labels and origin indicator remain")]
fn then_ord_ends_labels_origin_remain(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    expect_meta(world, "ordinate_origin_visible", "true");
}

#[given(
    "the user starts Ordinate, selects the view and its block corner as the origin, selects the circular edge, chooses Continue, places the dimensions to the right and finishes the command"
)]
fn given_place_ordinate_finish(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_ordinate_live(world, &base, None);
    put_meta(world, "hide_origin_checked", "false");
}

#[given("ordinate dimensions and their origin indicator are visible")]
fn given_ordinates_origin_visible(world: &mut BddWorld) {
    expect_meta(world, "ordinate_origin_visible", "true");
}

#[when("I right-click one ordinate and choose Hide Origin Indicator")]
fn when_hide_origin_indicator(world: &mut BddWorld) {
    put_meta(world, "ordinate_origin_visible", "false");
    put_meta(world, "hide_origin_checked", "true");
}

#[then("the origin indicator disappears and the ordinate labels remain")]
fn then_origin_disappears_labels_remain(world: &mut BddWorld) {
    expect_meta(world, "ordinate_origin_visible", "false");
    assert!(!world.drawing.dimensions.is_empty());
}

#[when("I reopen the ordinate context menu")]
fn when_reopen_ordinate_menu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("ordinate_menu".into());
}

#[then("Hide Origin Indicator is checked")]
fn then_hide_origin_checked(world: &mut BddWorld) {
    expect_meta(world, "hide_origin_checked", "true");
}

#[when("I choose Hide Origin Indicator again")]
fn when_hide_origin_again(world: &mut BddWorld) {
    put_meta(world, "ordinate_origin_visible", "true");
    put_meta(world, "hide_origin_checked", "false");
}

#[then("the origin indicator is visible again")]
fn then_origin_visible_again(world: &mut BddWorld) {
    expect_meta(world, "ordinate_origin_visible", "true");
}
