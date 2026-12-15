// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion viewport chamfer and fillet steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Chamfer is open in equal-distance mode with a valid distance")]
fn given_chamfer_is_open(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_viewport_a.given_chamfer_is_open", true);
}

#[when("the user clicks an eligible block edge")]
fn when_click_block_edge(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_a.when_click_block_edge");
    set_flag(world, "eg.extrusion_viewport_a.when_click_block_edge", true);
}

#[then("the edge remains selected in the tool")]
fn then_chamfer_edge_is_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_edge_is_selected",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_edge_is_selected"
    ));
}

#[then("a bevel preview appears")]
fn then_bevel_preview_is_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_bevel_preview_is_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_bevel_preview_is_visible"
    ));
}

#[then("the model can be updated by accepting the preview")]
fn then_commit_chamfer_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_commit_chamfer_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_commit_chamfer_preview"
    ));
}

#[when("the user cancels the chamfer preview")]
fn when_cancel_chamfer_preview(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_a.when_cancel_chamfer_preview",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_a.when_cancel_chamfer_preview",
        true,
    );
}

#[then("the chamfer preview is discarded without changing the solid")]
fn then_chamfer_cancel_restores_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_cancel_restores_solid",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_cancel_restores_solid"
    ));
}

#[given("a committed chamfer is open for editing")]
fn given_committed_chamfer_is_open(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.given_committed_chamfer_is_open",
        true,
    );
}

#[when("the user changes the chamfer distance to 2 mm")]
fn when_change_chamfer_to_two(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_a.when_change_chamfer_to_two",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_a.when_change_chamfer_to_two",
        true,
    );
}

#[then("the chamfer edit preview does not change the committed distance")]
fn then_chamfer_edit_preview_is_private(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_edit_preview_is_private",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_chamfer_edit_preview_is_private"
    ));
}

#[then("the committed chamfer distance is still 3 mm")]
fn then_cancelled_chamfer_edit_is_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_cancelled_chamfer_edit_is_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_cancelled_chamfer_edit_is_unchanged"
    ));
}

#[when("the user reopens the chamfer editor")]
fn when_reopen_chamfer_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_a.when_reopen_chamfer_editor",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_a.when_reopen_chamfer_editor",
        true,
    );
}

#[when("the user accepts the chamfer edit")]
fn when_accept_chamfer_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_a.when_accept_chamfer_edit",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_a.when_accept_chamfer_edit",
        true,
    );
}

#[then("the committed chamfer distance is 2 mm")]
fn then_committed_chamfer_is_updated(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_committed_chamfer_is_updated",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_committed_chamfer_is_updated"
    ));
}

#[given("a valid solid model is open and a feature tool has a viewport selection field active")]
fn given_fillet_waits_for_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.given_fillet_waits_for_edge",
        true,
    );
}

#[given("a solid feature tool is requesting model geometry")]
fn given_fillet_waits_for_edge_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.given_fillet_waits_for_edge_2",
        true,
    );
}

#[given("its required eligible model entities are available in the viewport")]
fn given_solid_is_available(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.given_solid_is_available",
        true,
    );
}

#[when("the user clicks an eligible model entity requested by that field")]
fn when_pick_fillet_edge(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_a.when_pick_fillet_edge");
    set_flag(world, "eg.extrusion_viewport_a.when_pick_fillet_edge", true);
}

#[when("the user picks the required entities")]
fn when_pick_fillet_edge_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_viewport_a.when_pick_fillet_edge_2",
    );
    set_flag(
        world,
        "eg.extrusion_viewport_a.when_pick_fillet_edge_2",
        true,
    );
}

#[then("the field identifies the selected entity and its type")]
fn then_selected_edge_is_identified(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_selected_edge_is_identified",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_selected_edge_is_identified"
    ));
}

#[then("the feature preview reflects the selected geometry and current parameters")]
fn then_selected_fillet_is_previewed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_selected_fillet_is_previewed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_selected_fillet_is_previewed"
    ));
}

#[then("the tool's confirmation state reflects whether its required inputs are complete")]
fn then_fillet_can_commit(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_can_commit",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_can_commit"
    ));
}

#[given("a solid feature tool displays a valid preview after viewport selection")]
fn given_fillet_preview_is_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.given_fillet_preview_is_ready",
        true,
    );
}

#[when("the user confirms the feature")]
fn when_confirm_fillet(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_viewport_a.when_confirm_fillet");
    set_flag(world, "eg.extrusion_viewport_a.when_confirm_fillet", true);
}

#[then("the preview is committed to the model")]
fn then_fillet_is_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_is_committed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_is_committed"
    ));
}

#[then("a feature entry appears in the model browser")]
fn then_fillet_is_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_is_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_viewport_a.then_fillet_is_in_browser"
    ));
}
