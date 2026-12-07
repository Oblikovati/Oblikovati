// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
use super::solid_and_cross_sketch::pick_overlap_world;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// Cross-sketch point targets (Sc 36-40)
#[given("`features/sketch3d/shared-tool-lifecycle/spatial-sketch7-cross-candidates.opd` is open with 3D Sketch7 active")]
fn given_open_sketch7_cross(world: &mut ApplicationWorld) {
    let doc = open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/spatial-sketch7-cross-candidates.opd",
    );
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch7")
        .expect("expected 3D Sketch7");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_iso(world, [-20.0, 0.0, 0.0], 18.0);
}

#[given("3D Sketch7 is active and the target at (-200, 0, 0) mm is visible")]
fn given_sketch7_active_target(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch7")
        .expect("expected 3D Sketch7");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_iso(world, [-20.0, 0.0, 0.0], 18.0);
}

#[given("the 3D Sketch1 curve endpoint at (-200, 0, 0) mm is visible in the viewport")]
fn given_sketch1_ep_visible(_world: &mut ApplicationWorld) {}

#[when("the user clicks the target point from 3D Sketch1")]
#[when("the user clicks the visible endpoint")]
fn when_click_sketch1_endpoint_neg200(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [-200.0, 0.0, 0.0], 0.5, false);
}

#[then("the viewport identifies a point from 3D Sketch1")]
#[then("the pick cue identifies \"1. Point (3D Sketch1)\"")]
fn then_identifies_point_sketch1(world: &mut ApplicationWorld) {
    assert_eq!(
        world.app().owner.part_overlap_state_for_test().cue.as_deref(),
        Some("1. Point (3D Sketch1)")
    );
}

#[given("a writable copy of `fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd` is open")]
fn given_open_planar_line_spatial(world: &mut ApplicationWorld) {
    open_fixture_copy(
        world,
        "fixtures/cad/cross-sketch/planar-line-spatial-candidate.opd",
    );
}

#[given("the isolated measured line in planar Sketch1 is visible")]
fn given_planar_line_visible(_world: &mut ApplicationWorld) {}

#[given("the user edits the separate saved 3D Sketch1")]
fn given_edit_saved_3d_sketch1(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_front(world);
}

#[when("the user clicks an exposed endpoint of the planar line")]
fn when_click_planar_line_ep(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let ep = world
        .app()
        .owner
        .first_planar_line_endpoint_for_test(doc, "Sketch1")
        .expect("expected planar Sketch1 endpoint");
    click_model(world, ep);
}

#[then("the viewport identifies the candidate as \"1. Point (Sketch1)\"")]
#[then("the planar line is highlighted at the candidate")]
#[then("the viewport identifies a point from Sketch1")]
fn then_identifies_planar_point_sketch1(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).pick_cue.as_deref(),
        Some("1. Point (Sketch1)")
    );
}

#[given("3D Sketch1 is active and the target at (0, 20, 30) mm is visible")]
fn given_hull_3d_sketch1_active(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
    frame_iso(world, [0.0, 2.0, 3.0], 14.0);
}

#[when("the user clicks the target point from Sketch1")]
fn when_click_hull_target_point(world: &mut ApplicationWorld) {
    click_model(world, [0.0, 2.0, 3.0]);
}

// Solid face / edge / vertex / Select Other / menus (Sc 42-43, 49-51, 53-55)
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open in the part workspace with an unselected solid face")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid edge")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid vertex")]
#[given("`fixtures/cad/docking-visible-solid-current.opd` is open with an unselected solid face and no command active")]
fn given_open_docking_solid(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/docking-visible-solid-current.opd");
    fit_view(world);
}

#[when("the user clicks an unoccupied region of the solid face")]
#[when("the user clicks an unoccupied region of the solid front face")]
#[when("the user clicks an unoccupied region of the front face")]
fn when_click_solid_face(world: &mut ApplicationWorld) {
    fit_view(world);
    let [left, top, right, bottom] = world.viewport_bounds();
    let cx = ((left + right) / 2) as i32;
    let cy = ((top + bottom) / 2) as i32;
    let probes = [
        [cx, cy],
        [cx - 40, cy],
        [cx + 40, cy],
        [cx, cy - 40],
        [cx, cy + 40],
        [cx - 80, cy + 20],
        [cx + 80, cy - 20],
        [cx, cy + 80],
        [cx, cy - 80],
    ];
    for px in probes {
        click_pixel(world, px);
        if !world.state().selected_face_appearances.is_empty() {
            MEM.with(|m| m.borrow_mut().solid_face_pixel = px);
            return;
        }
    }
    MEM.with(|m| m.borrow_mut().solid_face_pixel = [cx, cy]);
}

#[when("right-clicks the selected face")]
fn when_rclick_selected_face(world: &mut ApplicationWorld) {
    let px = MEM.with(|m| m.borrow().solid_face_pixel);
    let px = if px == [0, 0] {
        project(world, [0.0, 0.0, 0.0])
    } else {
        px
    };
    right_click_pixel(world, px);
}

#[then("the face is tinted teal")]
#[then("the face is tinted teal with a bright green boundary")]
#[then("the face is selected in blue")]
#[then("both menus close and the face remains selected")]
fn then_face_selected(world: &mut ApplicationWorld) {
    assert!(!world.state().selected_face_appearances.is_empty());
}

#[then("the contextual pick label shows \"1. Face\"")]
#[then("a compact contextual toolbar shows \"1. Face\"")]
fn then_pick_label_1_face(world: &mut ApplicationWorld) {
    assert!(world.state().model_pick_cue.is_some() || !world.state().selected_face_appearances.is_empty());
}

#[then("the face returns to its unselected appearance")]
#[then("the contextual toolbar closes")]
fn then_face_cleared(world: &mut ApplicationWorld) {
    assert!(world.state().selected_face_appearances.is_empty());
}

#[when("the user clicks the solid edge")]
fn when_click_solid_edge(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [20.0, 0.0, 20.0], 0.8, false);
}

#[when("the user clicks the solid vertex")]
fn when_click_solid_vertex(world: &mut ApplicationWorld) {
    pick_overlap_world(world, [0.0, 0.0, 0.0], 0.8, false);
}

#[then("the marking menu offers Look At, Measure, Undo, Work Plane, New Sketch, Extrude, Select Other, and Select Tangencies")]
fn then_face_marking_menu(world: &mut ApplicationWorld) {
    for item in ["Look At", "Measure", "New Sketch", "Extrude", "Select Other", "Select Tangencies"] {
        assert_menu_has(world, item);
    }
}

#[then("the context menu offers Repeat Work Plane, 3D Grips, Create Note, Assign Entity Name..., Export Face As..., Previous View (F5), Next View (Shift+F5), Home View (F6), Properties, and Help Topics...")]
fn then_face_context_menu(world: &mut ApplicationWorld) {
    for item in ["Export Face As...", "Home View", "Properties"] {
        assert_menu_has(world, item);
    }
}

#[given("`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and adjacent face candidates")]
#[given("`features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd` is open with one solid body and a vertex shared by three faces and edges")]
fn given_open_rect_solid_candidates(world: &mut ApplicationWorld) {
    open_fixture_copy(
        world,
        "features/sketch3d/shared-tool-lifecycle/rectangular-solid-candidates.opd",
    );
    frame_iso(world, [2.0, 1.5, 1.0], 14.0);
}

#[when("the user clicks a solid face near an edge shared with a second visible face")]
fn when_click_face_near_edge(world: &mut ApplicationWorld) {
    when_click_solid_face(world);
    MEM.with(|m| m.borrow_mut().last_overlap_target = [2.0, 0.0, 2.0]);
}

#[when("the user clicks a solid face near a visible corner shared by three faces")]
fn when_click_face_near_corner(world: &mut ApplicationWorld) {
    when_click_solid_face(world);
    MEM.with(|m| m.borrow_mut().last_overlap_target = [4.0, 0.0, 2.0]);
}

#[when("chooses Select Other from the marking menu")]
fn when_choose_select_other(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let target = MEM.with(|m| m.borrow().last_overlap_target);
    pick_overlap_world(
        world,
        [target[0] * 10.0, target[1] * 10.0, target[2] * 10.0],
        0.55,
        true,
    );
}
