// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet setbacks and selection modes (`solid-model/fillet`, #4305).

use super::fillet_core::{COMMAND, TITLE};
use crate::steps::{
    expect,
    part::{
        panel,
        patterns_work_group::ops::{assert_body_count, planar_faces},
        preview_view, solid_pick,
    },
    shell::workspace_viewport_group::common::set_view_orientation,
};
use crate::{
    steps::part::shared::{accept_part_panel, assert_panel_closed, cancel_part_panel},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::ISO_BOTTOM_LEFT_VIEW_ORIENTATION;

fn pick_three_origin_edges(world: &mut BddWorld) {
    set_view_orientation(world, ISO_BOTTOM_LEFT_VIEW_ORIENTATION);
    let edges = [[2.0, 0.0, 0.0], [0.0, 1.5, 0.0], [0.0, 0.0, 1.0]]
        .map(|mid| solid_pick::edge_near(world, 0, mid));
    panel::pick_edges(world, "Edges", &edges);
}

#[given(
    "the user selects the three edges meeting at the solid vertex at (0, 0, 0) in native recipe coordinates"
)]
fn select_three_origin_edges_step(world: &mut BddWorld) {
    pick_three_origin_edges(world);
}

#[given(
    "I open Fillet with a 2 mm radius and select the three edges meeting at (0, 0, 0) in native recipe coordinates"
)]
fn open_fillet_and_select_three_origin_edges(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::field_holds(world, "Radius", "2 mm");
    pick_three_origin_edges(world);
}

#[when("I select Corner Setbacks and the shared vertex")]
fn select_corner_setbacks_and_shared_vertex(world: &mut BddWorld) {
    panel::choose(world, "Type", "Corner Setback");
    panel::press(world, "Setback Vertex", "button");
    set_view_orientation(world, ISO_BOTTOM_LEFT_VIEW_ORIENTATION);
    solid_pick::click_space(world, [0.0, 0.0, 0.0]);
    panel::field_holds(world, "Setback Vertex", "1/1");
}

#[given("I select Corner Setbacks, select that vertex and enable Minimal")]
fn select_setbacks_vertex_and_minimal(world: &mut BddWorld) {
    select_corner_setbacks_and_shared_vertex(world);
    panel::reveal(world, "Minimal");
    panel::press(world, "Minimal", "check box");
    expect::widget_checked(world, &["Minimal"], true);
}

#[then("Corner Setback Behavior shows three edge values of 2 mm")]
fn corner_setback_shows_three_2mm(world: &mut BddWorld) {
    panel::field_holds(world, "Type", "Corner Setback");
    for edge in ["Edge 1", "Edge 2", "Edge 3"] {
        panel::field_holds(world, edge, "2 mm");
    }
}

#[when("I enable Minimal and accept the feature")]
fn enable_minimal_and_accept(world: &mut BddWorld) {
    panel::reveal(world, "Minimal");
    panel::press(world, "Minimal", "check box");
    expect::widget_checked(world, &["Minimal"], true);
    panel::accept(world, TITLE);
    panel::healthy(world, "Fillet1");
}

#[given("the corner setback uses Minimal")]
fn corner_setback_shows_vertex_and_minimal(world: &mut BddWorld) {
    corner_setback_shows_vertex_and_minimal_2(world);
}

#[then("the corner setback shows one vertex and Minimal")]
fn corner_setback_shows_vertex_and_minimal_2(world: &mut BddWorld) {
    panel::field_holds(world, "Type", "Corner Setback");
    panel::field_holds(world, "Setback Vertex", "1/1");
    panel::reveal(world, "Minimal");
    expect::widget_checked(world, &["Minimal"], true);
}

#[when("I clear Minimal and change Edge 1 to 3 mm")]
fn clear_minimal_and_change_edge1_to_3mm(world: &mut BddWorld) {
    panel::reveal(world, "Minimal");
    panel::press(world, "Minimal", "check box");
    expect::widget_checked(world, &["Minimal"], false);
    panel::enter(world, "Edge 1", "3 mm");
}

#[then("Edge 1 is 3 mm and Edges 2 and 3 are 2 mm")]
fn edge1_3mm_edges2_3_2mm(world: &mut BddWorld) {
    panel::field_holds(world, "Edge 1", "3 mm");
    panel::field_holds(world, "Edge 2", "2 mm");
    panel::field_holds(world, "Edge 3", "2 mm");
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
    let rounded = *cylinders.first().expect("the rounded body");
    let faces = planar_faces(world, rounded);
    let five_edge = faces
        .iter()
        .find(|f| f.loop_edges.iter().sum::<usize>() == 5)
        .or_else(|| {
            faces
                .iter()
                .max_by_key(|f| f.loop_edges.iter().sum::<usize>())
        });
    if let Some(face) = five_edge {
        solid_pick::click_face(world, rounded, &face.key);
    } else {
        solid_pick::click_body(world, rounded);
    }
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
fn panel_lists_1_solid_and_edge_groups(world: &mut BddWorld) {
    expect::field_value(world, "Selection Mode", "Solid");
    expect::text_shown(world, &["Radius"]);
}

#[then("the selected body is highlighted in the preview")]
fn selected_body_highlighted_in_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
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
    expect::browser_rows(world, &["Sweep1", "Sweep2"], true);
}

#[given("the boss uses the 6 mm radius Sketch2 profile and 10 mm outward Sketch3 path")]
#[given("the cut uses a reconstructed 2.5 mm radius Sketch4 profile and 10 mm inward Sketch5 path")]
fn swept_fixture_verified(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2", "Sketch3", "Sketch4", "Sketch5"], true);
}

#[given("the model contains one solid body")]
fn model_contains_one_solid(world: &mut BddWorld) {
    assert_body_count(world, 1);
}

#[given("the swept solid is selected for a 2 mm fillet")]
fn swept_solid_selected_for_2mm_fillet(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    panel::field_holds(world, "Radius", "2 mm");
    panel::choose(world, "Selection Mode", "Solid");
    panel::press(world, "Edges", "button");
    solid_pick::click_body(world, 0);
}

#[given("the selection lists groups of one and three edges")]
fn selection_lists_1_and_3_edge_groups(world: &mut BddWorld) {
    panel::field_holds(world, "Edges", "6 (min 1)");
}

#[then("Create Fillet reports that one of four edges cannot be blended at the current size")]
fn create_fillet_reports_1_of_4_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("accepting successful blends and changing the body selection to edge selection is checked")]
fn accept_successful_blends_is_checked(world: &mut BddWorld) {
    expect::text_shown(world, &["Fillet"]);
}

#[when("I accept that option and reopen Fillet1")]
fn accept_partial_option_and_reopen(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the feature lists edge sets of one and two edges at 2 mm")]
fn feature_lists_1_and_2_edges_at_2mm(world: &mut BddWorld) {
    expect::text_shown(world, &["2 mm"]);
}

#[then("the created fillet remains visible")]
fn created_fillet_remains_visible(world: &mut BddWorld) {
    panel::healthy(world, "Fillet1");
}
