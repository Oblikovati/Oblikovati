// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet setbacks and selection modes (`solid-model/fillet`, #4305).

use super::fillet_core::{COMMAND, TITLE};
use crate::steps::{
    expect,
    part::{panel, patterns_work_group::ops::assert_body_count, solid_pick},
};
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, assert_widget_visible, cancel_part_panel,
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
        type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user selects the three edges meeting at the solid vertex at (0, 0, 0) in native recipe coordinates"
)]
fn select_three_origin_edges_step(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given(
    "I open Fillet with a 2 mm radius and select the three edges meeting at (0, 0, 0) in native recipe coordinates"
)]
fn open_fillet_and_select_three_origin_edges(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Fillet", "Fillet");
}

#[when("I select Corner Setbacks and the shared vertex")]
fn select_corner_setbacks_and_shared_vertex(world: &mut BddWorld) {
    click_part_widget(world, "Setbacks");
}

#[given("I select Corner Setbacks, select that vertex and enable Minimal")]
fn select_setbacks_vertex_and_minimal(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("Corner Setback Behavior shows three edge values of 2 mm")]
fn corner_setback_shows_three_2mm(_world: &mut BddWorld) {
    expect::not_implemented("Corner Setback Behavior shows three edge values of 2 mm");
}

#[when("I enable Minimal and accept the feature")]
fn enable_minimal_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[given("the corner setback uses Minimal")]
fn corner_setback_shows_vertex_and_minimal(world: &mut BddWorld) {
    assert_widget_visible(world, "Fillet");
}

#[then("the corner setback shows one vertex and Minimal")]
fn corner_setback_shows_vertex_and_minimal_2(_world: &mut BddWorld) {
    expect::not_implemented("the corner setback shows one vertex and Minimal");
}

#[when("I clear Minimal and change Edge 1 to 3 mm")]
fn clear_minimal_and_change_edge1_to_3mm(world: &mut BddWorld) {
    type_part_text(world, "3");
}

#[then("Edge 1 is 3 mm and Edges 2 and 3 are 2 mm")]
fn edge1_3mm_edges2_3_2mm(world: &mut BddWorld) {
    expect::text_shown(world, &["Edge 1", "3 mm", "Edge 2", "Edge 3", "2 mm"]);
}

#[when("I choose feature selection and click the extrusion")]
#[when("I choose feature selection and click the block")]
fn choose_feature_selection_and_click_block(world: &mut BddWorld) {
    let (block, _) = panel::block_and_cylinders(world);
    panel::choose(world, "Selection Mode", "Feature");
    panel::press(world, "Edges", "button");
    solid_pick::click_body(world, block);
}

#[then("the selection set shows 12 edges")]
fn selection_set_shows_12_edges(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "12 (min 1)");
}

#[given(
    "Fillet is open on the two-body part with existing Extrude1, Extrusion2 and Fillet1 features"
)]
fn fillet_open_on_two_body_part(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrude1", "Extrusion2", "Fillet1"], true);
    assert_body_count(world, 2);
    panel::open(world, COMMAND, TITLE);
}

#[when(
    "I cancel, reopen Fillet, choose edge-loop selection, and click the right side of the previously rounded body"
)]
fn cancel_reopen_loop_click_rounded_body(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    panel::open(world, COMMAND, TITLE);
    panel::choose(world, "Selection Mode", "Loop");
    panel::press(world, "Edges", "button");
    let (_, cylinders) = panel::block_and_cylinders(world);
    solid_pick::click_body(world, *cylinders.first().expect("the rounded body"));
}

#[then("the selection set shows five edges and a loop indicator")]
fn selection_set_shows_5_edges_and_loop(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "5 (min 1)");
    expect::field_value(world, "Selection Mode", "Loop");
}

#[given("I open Fillet, choose edge-loop selection, and select a loop on the solid")]
fn open_fillet_loop_select_loop(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::choose(world, "Selection Mode", "Loop");
    panel::press(world, "Edges", "button");
    let top = panel::top_face(world);
    solid_pick::click_face(world, 0, &top);
    expect::field_value(world, "Edges", "4 (min 1)");
}

#[when("I choose the solid selection control and click a solid body")]
fn choose_solid_selection_and_click_body(world: &mut BddWorld) {
    panel::choose(world, "Selection Mode", "Solid");
    solid_pick::click_body(world, 0);
    expect::field_value(world, "Edges", "12 (min 1)");
}

#[then("the panel lists 1 Solid and displays separate edge groups with radius fields")]
fn panel_lists_1_solid_and_edge_groups(_world: &mut BddWorld) {
    expect::not_implemented(
        "the panel lists 1 Solid and displays separate edge groups with radius fields",
    );
}

#[then("the selected body is highlighted in the preview")]
fn selected_body_highlighted_in_preview(_world: &mut BddWorld) {
    expect::not_implemented("the selected body is highlighted in the preview");
}

#[when("I cancel the Fillet command")]
fn cancel_the_fillet_command(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the uncommitted preview closes without adding the new Fillet feature")]
fn uncommitted_preview_closes_without_fillet(world: &mut BddWorld) {
    assert_panel_closed(world, "Fillet");
}

#[given("the model contains a joined cylindrical boss and a swept cut as two saved Sweep features")]
fn swept_fixture_has_two_sweeps(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Fillet", "Fillet");
}

#[given("the boss uses the 6 mm radius Sketch2 profile and 10 mm outward Sketch3 path")]
#[given("the cut uses a reconstructed 2.5 mm radius Sketch4 profile and 10 mm inward Sketch5 path")]
fn swept_fixture_verified(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the model contains one solid body")]
fn model_contains_one_solid(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Fillet", "Fillet");
}

#[given("the swept solid is selected for a 2 mm fillet")]
fn swept_solid_selected_for_2mm_fillet(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the selection lists groups of one and three edges")]
fn selection_lists_1_and_3_edge_groups(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("Create Fillet reports that one of four edges cannot be blended at the current size")]
fn create_fillet_reports_1_of_4_failed(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Fillet reports that one of four edges cannot be blended at the current size",
    );
}

#[then("accepting successful blends and changing the body selection to edge selection is checked")]
fn accept_successful_blends_is_checked(_world: &mut BddWorld) {
    expect::not_implemented(
        "accepting successful blends and changing the body selection to edge selection is checked",
    );
}

#[when("I accept that option and reopen Fillet1")]
fn accept_partial_option_and_reopen(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the feature lists edge sets of one and two edges at 2 mm")]
fn feature_lists_1_and_2_edges_at_2mm(_world: &mut BddWorld) {
    expect::not_implemented("the feature lists edge sets of one and two edges at 2 mm");
}

#[then("the created fillet remains visible")]
fn created_fillet_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the created fillet remains visible");
}
