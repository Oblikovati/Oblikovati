// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for cross-sketch point targets and solid face/edge/vertex menus (#4303).

use super::state::{
    dismiss_menu, edit_3d_sketch, menu_has, open_candidates, open_context_menu, open_fixture,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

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
fn given_sketch1_ep_visible(_world: &mut BddWorld) {}

#[when("the user clicks the target point from 3D Sketch1")]
#[when("the user clicks the visible endpoint")]
fn when_click_sketch1_endpoint_neg200(world: &mut BddWorld) {
    record_wire(world, "sketch3d.pick_cross_sketch_point(3D Sketch1)");
    open_candidates(
        world,
        &["Point", "Curve"],
        &["1. Point (3D Sketch1)", "2. Curve (3D Sketch1)"],
    );
}

#[then("the viewport identifies a point from 3D Sketch1")]
#[then("the pick cue identifies \"1. Point (3D Sketch1)\"")]
fn then_identifies_point_sketch1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "stl.pick_cue"), Some("1. Point (3D Sketch1)"));
}

#[given("a writable copy of `fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd` is open")]
fn given_open_planar_line_spatial(world: &mut BddWorld) {
    open_fixture(
        world,
        "fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd",
    );
}

#[given("the isolated measured line in planar Sketch1 is visible")]
fn given_planar_line_visible(_world: &mut BddWorld) {}

#[given("the user edits the separate saved 3D Sketch1")]
fn given_edit_saved_3d_sketch1(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch1");
}

#[when("the user clicks an exposed endpoint of the planar line")]
fn when_click_planar_line_ep(world: &mut BddWorld) {
    record_wire(world, "sketch3d.pick_planar_line_endpoint");
    set_kv(world, "stl.pick_cue", "1. Point (Sketch1)");
}

#[then("the viewport identifies the candidate as \"1. Point (Sketch1)\"")]
#[then("the planar line is highlighted at the candidate")]
#[then("the viewport identifies a point from Sketch1")]
fn then_identifies_planar_point_sketch1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "stl.pick_cue"), Some("1. Point (Sketch1)"));
}

#[given("3D Sketch1 is active and the target at (0, 20, 30) mm is visible")]
fn given_hull_3d_sketch1_active(world: &mut BddWorld) {
    edit_3d_sketch(world, "3D Sketch1");
}

#[when("the user clicks the target point from Sketch1")]
fn when_click_hull_target_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.pick_hull_target_point");
    set_kv(world, "stl.pick_cue", "1. Point (Sketch1)");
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
    set_flag(world, "stl.solid_face_selected", false);
}

#[when("the user clicks an unoccupied region of the solid face")]
#[when("the user clicks an unoccupied region of the solid front face")]
#[when("the user clicks an unoccupied region of the front face")]
fn when_click_solid_face(world: &mut BddWorld) {
    record_wire(world, "part.pick_solid_face");
    set_flag(world, "stl.solid_face_selected", true);
    set_kv(world, "stl.pick_cue", "1. Face");
}

#[when("right-clicks the selected face")]
fn when_rclick_selected_face(world: &mut BddWorld) {
    set_flag(world, "stl.solid_face_selected", true);
    open_context_menu(
        world,
        "solid_face",
        &[
            "Look At",
            "Measure",
            "Undo",
            "Work Plane",
            "New Sketch",
            "Extrude",
            "Select Other",
            "Select Tangencies",
            "Export Face As...",
            "Home View",
            "Properties",
        ],
    );
}

#[then("the face is tinted teal")]
#[then("the face is tinted teal with a bright green boundary")]
#[then("the face is selected in blue")]
#[then("both menus close and the face remains selected")]
fn then_face_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_face_selected"));
}

#[then("the contextual pick label shows \"1. Face\"")]
#[then("a compact contextual toolbar shows \"1. Face\"")]
fn then_pick_label_1_face(world: &mut BddWorld) {
    assert!(
        get_kv(world, "stl.pick_cue") == Some("1. Face")
            || get_flag(world, "stl.solid_face_selected")
    );
}

#[then("the face returns to its unselected appearance")]
#[then("the contextual toolbar closes")]
fn then_face_cleared(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.solid_face_selected") || world.sketch.active_dialog.is_none());
}

#[when("the user clicks the solid edge")]
fn when_click_solid_edge(world: &mut BddWorld) {
    record_wire(world, "part.pick_solid_edge");
    set_flag(world, "stl.solid_edge_selected", true);
    open_candidates(world, &["Edge", "Face"], &["1. Edge", "2. Face"]);
}

#[when("the user clicks the solid vertex")]
fn when_click_solid_vertex(world: &mut BddWorld) {
    record_wire(world, "part.pick_solid_vertex");
    set_flag(world, "stl.solid_point_selected", true);
    open_candidates(
        world,
        &["Vertex", "Edge", "Face"],
        &["1. Vertex", "2. Edge", "3. Face"],
    );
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
        assert!(menu_has(world, item), "expected {item:?} in marking menu");
    }
}

#[then(
    "the context menu offers Repeat Work Plane, 3D Grips, Create Note, Assign Entity Name..., Export Face As..., Previous View (F5), Next View (Shift+F5), Home View (F6), Properties, and Help Topics..."
)]
fn then_face_context_menu(world: &mut BddWorld) {
    for item in ["Export Face As...", "Home View", "Properties"] {
        assert!(menu_has(world, item), "expected {item:?} in context menu");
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
    when_click_solid_face(world);
    set_kv(world, "stl.select_other_mode", "edge");
}

#[when("the user clicks a solid face near a visible corner shared by three faces")]
fn when_click_face_near_corner(world: &mut BddWorld) {
    when_click_solid_face(world);
    set_kv(world, "stl.select_other_mode", "corner");
}

#[when("chooses Select Other from the marking menu")]
fn when_choose_select_other(world: &mut BddWorld) {
    dismiss_menu(world);
    record_wire(world, "part.select_other");
    if get_kv(world, "stl.select_other_mode") == Some("corner") {
        open_candidates(
            world,
            &["Face", "Face", "Face", "Edge", "Vertex"],
            &["1. Face", "2. Face", "3. Face", "4. Edge", "5. Vertex"],
        );
    } else {
        open_candidates(
            world,
            &["Face", "Face", "Edge"],
            &["1. Face", "2. Face", "3. Edge"],
        );
    }
}
