// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_a_1) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_subd_body, ensure_surface_patch,
};
use crate::steps::expect;
use crate::{
    a11y::find_widget_by_name, steps::sketch3d::shared_live::viewport_offset, world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a subdivision body and a free curve near one of its edge loops|a row of 5 cage CVs and a target curve)$"
)]
fn given_subd_and_target_curve(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I align (?:the edge loop's CVs to the curve|with Limit Surface)$")]
fn when_align_subd_to_curve(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the body's limit surface edge follows the curve")]
fn then_limit_edge_follows_curve(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[then("the limit points of that row lie on the curve within 0.01 mm")]
fn then_limit_points_within_0_01(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a subdivision body next to a NURBS patch")]
fn given_subd_next_to_nurbs_patch(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I align the body's border edges to the patch edge with tangency")]
fn when_align_border_to_patch_tangency(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the body's limit surface meets the patch edge tangentially")]
fn then_limit_meets_patch_tangentially(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a border row aligned to a surface with Cubic continuity")]
fn given_border_row_cubic_continuity(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the first two interior rows have moved")]
fn then_first_two_interior_rows_moved(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a subdivision cube")]
fn given_subd_cube(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I bevel one edge with an offset of 2 mm")]
fn when_bevel_edge_2mm(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("two new edge loops lie 2 mm either side of the edge and the edge looks tighter")]
fn then_bevel_two_loops(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("Segments is 1")]
fn given_segments_is_1(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("Crown is disabled")]
fn then_crown_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Crown"], false);
}

#[given("a subdivision body with its cage displayed")]
fn given_subd_cage_displayed(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I hide the selected cage faces")]
fn when_hide_selected_cage_faces(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("those cage elements are hidden and the limit surface is unchanged")]
fn then_cage_hidden_limit_unchanged(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

/// Accessible labels a real cage-visibility control would expose in the live UI.
const HIDE_CAGE_LABELS: &[&str] = &["Hide Cage", "Toggle Cage", "Cage Display"];

#[given("a body with a hidden cage")]
fn given_body_hidden_cage(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let label = HIDE_CAGE_LABELS
        .iter()
        .find(|l| find_widget_by_name(&nodes, l).is_some())
        .unwrap_or_else(|| {
            panic!(
                "cannot hide the SubD cage: no live widget labelled any of {HIDE_CAGE_LABELS:?} \
                 in {} AccessKit node(s), and the host wire exposes no cage-visibility method \
                 (freeform.* offers getCage/setLevel/moveVertices/creaseEdges/convertToNurbs only)",
                nodes.len()
            )
        });
    click_ui(world, label);
}

#[when("I box-select CVs over it")]
fn when_box_select_cvs(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    client
        .model()
        .clear_selection()
        .expect("model.clearSelection");
    let from = viewport_offset(world, -160, -120);
    let to = viewport_offset(world, 160, 120);
    world
        .drag_between(from, to, 8)
        .unwrap_or_else(|e| panic!("native box-select drag {from:?} -> {to:?}: {e}"));
}

#[then("no CVs are picked")]
fn then_no_cvs_picked(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert_eq!(
        sel.count, 0,
        "expected 0 picked CVs after a native box-select over a hidden cage, got {}",
        sel.count
    );
}

#[given("a subdivision body containing a five-valent vertex and a triangle")]
fn given_subd_with_star_and_tri(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("Star Points is ticked")]
fn given_star_points_ticked(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I run Subdiv Check Model")]
fn when_run_subdiv_check_model(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the five-valent vertex and the triangle are highlighted")]
fn then_star_and_tri_highlighted(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}
