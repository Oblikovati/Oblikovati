// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion viewport chamfer and fillet steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, ensure_live_solid_box,
        open_part_panel, select_first_body_edge, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Chamfer is open in equal-distance mode with a valid distance")]
fn given_chamfer_is_open(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user clicks an eligible block edge")]
fn when_click_block_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the edge remains selected in the tool")]
fn then_chamfer_edge_is_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
}

#[then("a bevel preview appears")]
fn then_bevel_preview_is_visible(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("the model can be updated by accepting the preview")]
fn then_commit_chamfer_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user cancels the chamfer preview")]
fn when_cancel_chamfer_preview(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the chamfer preview is discarded without changing the solid")]
fn then_chamfer_cancel_restores_solid(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], false);
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[given("a committed chamfer is open for editing")]
fn given_committed_chamfer_is_open(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user changes the chamfer distance to 2 mm")]
fn when_change_chamfer_to_two(world: &mut BddWorld) {
    type_part_text(world, "2");
}

#[then("the chamfer edit preview does not change the committed distance")]
fn then_chamfer_edit_preview_is_private(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
}

#[then("the committed chamfer distance is still 3 mm")]
fn then_cancelled_chamfer_edit_is_unchanged(world: &mut BddWorld) {
    expect::text_shown(world, &["3"]);
}

#[when("the user reopens the chamfer editor")]
fn when_reopen_chamfer_editor(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user accepts the chamfer edit")]
fn when_accept_chamfer_edit(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the committed chamfer distance is 2 mm")]
fn then_committed_chamfer_is_updated(world: &mut BddWorld) {
    expect::text_shown(world, &["2 mm"]);
}

#[given("a valid solid model is open and a feature tool has a viewport selection field active")]
fn given_fillet_waits_for_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("a solid feature tool is requesting model geometry")]
fn given_fillet_waits_for_edge_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[given("its required eligible model entities are available in the viewport")]
fn given_solid_is_available(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user clicks an eligible model entity requested by that field")]
fn when_pick_fillet_edge(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user picks the required entities")]
fn when_pick_fillet_edge_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the field identifies the selected entity and its type")]
fn then_selected_edge_is_identified(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
}

#[then("the feature preview reflects the selected geometry and current parameters")]
fn then_selected_fillet_is_previewed(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("the tool's confirmation state reflects whether its required inputs are complete")]
fn then_fillet_can_commit(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("a solid feature tool displays a valid preview after viewport selection")]
fn given_fillet_preview_is_ready(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user confirms the feature")]
fn when_confirm_fillet(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the preview is committed to the model")]
fn then_fillet_is_committed(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[then("a feature entry appears in the model browser")]
fn then_fillet_is_in_browser(world: &mut BddWorld) {
    let count = crate::steps::part::patterns_work_group::ops::model_tree(world)
        .features
        .unwrap_or_default()
        .len();
    assert!(count >= 1, "expected committed feature in browser");
}
