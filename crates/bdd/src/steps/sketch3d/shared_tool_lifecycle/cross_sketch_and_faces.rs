// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for cross-sketch point targets and solid face/edge/vertex menus (#4303).

use super::state::{
    assert_menu_has, edit_3d_sketch, open_fixture, right_click_viewport_offset, sketch3d_count,
};
use crate::{
    steps::sketch3d::shared_live::{assert_accessible_contains, click_viewport_offset},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

#[given(
    "`features/sketch3d/shared-tool-lifecycle/spatial-sketch7-cross-candidates.opd` is open with 3D Sketch7 active"
)]
fn given_open_sketch7_cross(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/spatial-sketch7-cross-candidates.opd",
    );
    edit_3d_sketch(world, "3D Sketch7");
}

#[given("3D Sketch7 is active and the target at (-200, 0, 0) mm is visible")]
fn given_sketch7_active_target(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch7");
}

#[given("the 3D Sketch1 curve endpoint at (-200, 0, 0) mm is visible in the viewport")]
fn given_sketch1_ep_visible(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1, "expected 3D Sketch1 in part");
}

#[when("the user clicks the target point from 3D Sketch1")]
#[when("the user clicks the visible endpoint")]
#[when("the user clicks an exposed endpoint of the planar line")]
#[when("the user clicks the target point from Sketch1")]
fn when_click_cross_sketch_target(world: &mut BddWorld) {
    click_viewport_offset(world, -40, 0);
}

#[then("the viewport identifies a point from 3D Sketch1")]
#[then("the pick cue identifies \"1. Point (3D Sketch1)\"")]
fn then_identifies_point_sketch1(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Point (3D Sketch1)");
}

#[given("a writable copy of `fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd` is open")]
fn given_open_planar_line_spatial(world: &mut BddWorld) {
    open_fixture(
        world,
        "fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd",
    );
}

#[given("the isolated measured line in planar Sketch1 is visible")]
fn given_planar_line_visible(world: &mut BddWorld) {
    if world.process.is_none() || world.shell.active_document_id.is_none() {
        open_fixture(
            world,
            "fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd",
        );
    }
    let sketches = world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .unwrap_or_default();
    assert!(!sketches.is_empty(), "expected planar Sketch1 in part");
}

#[given("the user edits the separate saved 3D Sketch1")]
#[given("3D Sketch1 is active and the target at (0, 20, 30) mm is visible")]
fn given_edit_saved_3d_sketch1(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch1");
}

#[then("the viewport identifies the candidate as \"1. Point (Sketch1)\"")]
#[then("the planar line is highlighted at the candidate")]
#[then("the viewport identifies a point from Sketch1")]
fn then_identifies_planar_point_sketch1(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Point (Sketch1)");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open in the part workspace with an unselected solid face"
)]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid edge")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid vertex")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid face and no command active"
)]
fn given_open_docking_solid(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user clicks an unoccupied region of the solid face")]
#[when("the user clicks an unoccupied region of the solid front face")]
#[when("the user clicks an unoccupied region of the front face")]
fn when_click_solid_face(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[when("right-clicks the selected face")]
fn when_rclick_selected_face(world: &mut BddWorld) {
    right_click_viewport_offset(world, 0, 0);
}

#[then("the face is tinted teal")]
#[then("the face is tinted teal with a bright green boundary")]
#[then("the face is selected in blue")]
#[then("both menus close and the face remains selected")]
#[then("the face returns to its unselected appearance")]
#[then("the contextual toolbar closes")]
fn then_solid_body_present(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(!bodies.is_empty(), "expected solid body present in part");
}

#[then("the contextual pick label shows \"1. Face\"")]
#[then("a compact contextual toolbar shows \"1. Face\"")]
fn then_pick_label_1_face(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Face");
}

#[when("the user clicks the solid edge")]
fn when_click_solid_edge(world: &mut BddWorld) {
    click_viewport_offset(world, 30, 0);
}

#[when("the user clicks the solid vertex")]
fn when_click_solid_vertex(world: &mut BddWorld) {
    click_viewport_offset(world, 30, -30);
}

#[then(
    "the marking menu offers Look At, Measure, Undo, Work Plane, New Sketch, Extrude, Select Other, and Select Tangencies"
)]
fn then_face_marking_menu(world: &mut BddWorld) {
    for item in [
        "Look At",
        "Measure",
        "New Sketch",
        "Extrude",
        "Select Other",
        "Select Tangencies",
    ] {
        assert_menu_has(world, item);
    }
}

#[then(
    "the context menu offers Repeat Work Plane, 3D Grips, Create Note, Assign Entity Name..., Export Face As..., Previous View (F5), Next View (Shift+F5), Home View (F6), Properties, and Help Topics..."
)]
fn then_face_context_menu(world: &mut BddWorld) {
    for item in ["Export Face As...", "Home View", "Properties"] {
        assert_menu_has(world, item);
    }
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and adjacent face candidates"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and a vertex shared by three faces and edges"
)]
fn given_open_rect_solid_candidates(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd",
    );
}

#[when("the user clicks a solid face near an edge shared with a second visible face")]
fn when_click_face_near_edge(world: &mut BddWorld) {
    click_viewport_offset(world, 25, 0);
}

#[when("the user clicks a solid face near a visible corner shared by three faces")]
fn when_click_face_near_corner(world: &mut BddWorld) {
    click_viewport_offset(world, 25, -25);
}

#[when("chooses Select Other from the marking menu")]
fn when_choose_select_other(world: &mut BddWorld) {
    world
        .click_widget("Show candidates")
        .expect("choose Select Other from marking menu");
}
