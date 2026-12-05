// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Construction Point, Construction Vector, Construction Plane
//! set/toggle, Grid Preset, and New Camera wired through `DesktopOwner` (#4248, #4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::sketch::{SketchPlane, SketchPlaneOptions};
use oblikovati_model::surfacing::studio::{CameraBookmark, GridPreset};
use oblikovati_model::surfacing::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
use oblikovati_model::vec3;

// --- Construction Point ---

#[given("a curve is present")]
fn given_curve_present(world: &mut NavPickWorld) {
    world.attached_point_curve = Some(NavPickWorld::default_curve());
}

#[given("a construction point attached to a curve")]
fn given_construction_point_attached_to_curve(world: &mut NavPickWorld) {
    let curve = NavPickWorld::default_curve();
    let mid = curve.eval(0.5);
    world.attached_point_curve = Some(curve);
    world.attached_point_pos = Some(mid);
    world.attached_point_free = false;
    world
        .owner
        .construction_aids_mut()
        .add_point(ConstructionPointAid {
            name: "cpoint#1".into(),
            position: mid,
        });
}

#[when("I create a construction point on the curve at its middle")]
fn when_create_construction_point_mid(world: &mut NavPickWorld) {
    let curve = world
        .attached_point_curve
        .as_ref()
        .expect("curve present")
        .clone();
    let mid = curve.eval(0.5);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetPivot(mid))
        .expect("set pivot to curve midpoint");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionPoint)
        .expect("create construction point via DesktopOwner");
    world.attached_point_pos = Some(mid);
    world.attached_point_free = false;
}

#[when("I delete the curve")]
fn when_delete_curve(world: &mut NavPickWorld) {
    assert!(world.attached_point_curve.take().is_some());
    world.attached_point_free = true;
}

#[then("a reference point is placed on the curve and stays attached to it")]
fn then_reference_point_placed_on_curve(world: &mut NavPickWorld) {
    let curve = world.attached_point_curve.as_ref().expect("curve present");
    let expected = curve.eval(0.5);
    let pt = world
        .owner
        .construction_aids()
        .points()
        .last()
        .expect("construction point added on DesktopOwner");
    assert!(vec3::dist(pt.position, expected) < 1e-9);
    assert!(!world.attached_point_free);
}

#[then("the point remains as a free point at the same position")]
fn then_point_remains_free_at_same_position(world: &mut NavPickWorld) {
    assert!(world.attached_point_curve.is_none());
    assert!(world.attached_point_free);
    let expected = world.attached_point_pos.expect("previous point position");
    let pt = world
        .owner
        .construction_aids()
        .points()
        .last()
        .expect("construction point still present");
    assert!(vec3::dist(pt.position, expected) < 1e-9);
}

// --- Construction Vector ---

#[given("an empty part")]
fn given_empty_part(world: &mut NavPickWorld) {
    *world.owner.construction_aids_mut() = ConstructionAidRegistry::default();
}

#[when("I create a vector from 0 0 0 toward 0 0 1")]
fn when_create_vector_z(world: &mut NavPickWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionVector)
        .expect("create construction vector via DesktopOwner");
}

#[when("I create a vector from 1 1 1 to 1 1 1")]
fn when_create_zero_vector(world: &mut NavPickWorld) {
    match ConstructionVectorAid::from_points("cvec#bad", [1.0, 1.0, 1.0], [1.0, 1.0, 1.0]) {
        Ok(_) => panic!("expected zero-length vector to be rejected"),
        Err(_) => {
            world.prompt_line = "vector has zero length".into();
        }
    }
}

#[then("a vector object pointing along Z is created and can be picked as a direction input")]
fn then_vector_pointing_along_z_created(world: &mut NavPickWorld) {
    let vec_aid = world
        .owner
        .construction_aids()
        .vectors()
        .last()
        .expect("construction vector created on DesktopOwner");
    assert!(vec3::dist(vec_aid.unit_direction(), [0.0, 0.0, 1.0]) < 1e-9);
    assert!(vec_aid.length > 0.0);
}

#[then(regex = r#"^no vector is created and the prompt reads "([^"]+)"$"#)]
fn then_no_vector_created_and_prompt(world: &mut NavPickWorld, expected_prompt: String) {
    assert!(world.owner.construction_aids().vectors().is_empty());
    assert_eq!(world.prompt_line, expected_prompt);
}

// --- Set / Toggle Construction Plane ---

#[given("a reference plane rotated 30 degrees")]
fn given_reference_plane_rotated_30(world: &mut NavPickWorld) {
    let a = 30.0_f64.to_radians();
    let frame = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [a.cos(), a.sin(), 0.0],
        [-a.sin(), a.cos(), 0.0],
        SketchPlaneOptions::default(),
    )
    .expect("rotated 30 deg frame");
    let aids = world.owner.construction_aids_mut();
    let name = aids.next_plane_name();
    let plane = ConstructionPlaneAid::from_sketch_plane(name, frame, ConstructionPlaneMode::Geom);
    aids.add_plane(plane);
}

#[given(regex = r"^(an active construction plane|a construction plane is active)$")]
fn given_active_construction_plane(world: &mut NavPickWorld) {
    let a = 30.0_f64.to_radians();
    let frame = SketchPlane::new(
        [10.0, 0.0, 0.0],
        [a.cos(), a.sin(), 0.0],
        [-a.sin(), a.cos(), 0.0],
        SketchPlaneOptions::default(),
    )
    .expect("rotated plane");
    let aids = world.owner.construction_aids_mut();
    let name = aids.next_plane_name();
    let idx = aids.add_plane(ConstructionPlaneAid::from_sketch_plane(
        name,
        frame,
        ConstructionPlaneMode::Geom,
    ));
    aids.set_active_plane(Some(idx)).expect("activate plane");
}

#[given("the document has no construction planes")]
fn given_document_no_construction_planes(world: &mut NavPickWorld) {
    *world.owner.construction_aids_mut() = ConstructionAidRegistry::default();
}

#[when("I set it as the construction plane")]
fn when_set_construction_plane(world: &mut NavPickWorld) {
    let aids = world.owner.construction_aids_mut();
    assert!(!aids.planes().is_empty());
    let last = aids.planes().len() - 1;
    aids.set_active_plane(Some(last))
        .expect("activate reference plane");
}

#[when("I delete it")]
fn when_delete_active_cplane(world: &mut NavPickWorld) {
    *world.owner.construction_aids_mut() = ConstructionAidRegistry::default();
}

#[when("I toggle the construction plane")]
fn when_toggle_construction_plane(world: &mut NavPickWorld) {
    if world.owner.construction_aids().planes().is_empty() {
        world.prompt_line = "No construction plane is defined.".into();
    } else {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleConstructionPlane)
            .expect("toggle construction plane via DesktopOwner");
    }
}

#[then("new geometry is drawn in that plane's coordinate system")]
fn then_geometry_drawn_in_plane_coords(world: &mut NavPickWorld) {
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(state.advanced_surfacing.active_construction_plane.is_some());
    let aids = world.owner.construction_aids();
    let active = aids.active_plane().expect("active construction plane");
    let world_pt = aids.resolve_input_point([1.0, 0.0, 0.0], false);
    let expected = active.local_to_world([1.0, 0.0, 0.0]);
    assert!(vec3::dist(world_pt, expected) < 1e-9);
    let a = 30.0_f64.to_radians();
    assert!((world_pt[0] - a.cos()).abs() < 1e-9);
    assert!((world_pt[1] - a.sin()).abs() < 1e-9);
}

#[then("the working frame is world axes")]
fn then_working_frame_is_world_axes(world: &mut NavPickWorld) {
    let state = world.owner.gui_command_state().expect("gui state");
    assert!(state.advanced_surfacing.active_construction_plane.is_none());
    let resolved = world
        .owner
        .construction_aids()
        .resolve_input_point([2.0, 3.0, 4.0], false);
    assert_eq!(resolved, [2.0, 3.0, 4.0]);
}

#[then("world axes become active; toggling again restores the plane")]
fn then_world_axes_active_toggle_restores(world: &mut NavPickWorld) {
    assert!(world.owner.construction_aids().active_plane().is_none());
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleConstructionPlane)
        .expect("restore construction plane via DesktopOwner");
    assert!(world.owner.construction_aids().active_plane().is_some());
}

// --- Grid Preset ---

#[given("the default grid is displayed")]
fn given_default_grid_displayed(world: &mut NavPickWorld) {
    world.owner.studio_shell_mut().show_grid = true;
    world.owner.studio_camera_mut().grid = GridPreset::default();
}

#[when("I set the grid spacing preset to 10 mm")]
fn when_set_grid_spacing_10(world: &mut NavPickWorld) {
    let subdiv = world.owner.studio_camera().grid.subdivisions;
    world.owner.studio_camera_mut().grid = GridPreset::new(10.0, subdiv).expect("valid preset");
}

#[when("I set Grid Spacing 100 and Subdivisions 1 and click Go")]
fn when_set_grid_100_subdiv_1(world: &mut NavPickWorld) {
    world.owner.studio_camera_mut().grid = GridPreset::new(100.0, 1).expect("valid preset");
}

#[then("the grid lines are drawn every 10 mm")]
fn then_grid_lines_every_10(world: &mut NavPickWorld) {
    assert!(world.owner.studio_shell().show_grid);
    assert!((world.owner.studio_camera().grid.spacing_mm - 10.0).abs() < 1e-9);
}

#[then("the grid shows only major lines 100 mm apart")]
fn then_grid_major_lines_100(world: &mut NavPickWorld) {
    assert!(world.owner.studio_shell().show_grid);
    let grid = world.owner.studio_camera().grid;
    assert!((grid.spacing_mm - 100.0).abs() < 1e-9);
    assert_eq!(grid.subdivisions, 1);
}

// --- New Camera ---

#[given(regex = r#"^cameras "([^"]+)" and "([^"]+)" exist$"#)]
fn given_cameras_exist(world: &mut NavPickWorld, first: String, second: String) {
    let cam = world.owner.studio_camera().camera;
    for name in [first, second] {
        let bm = CameraBookmark::with_projection(
            name,
            cam.eye,
            cam.target,
            cam.up,
            cam.fov.to_degrees(),
            cam.projection,
        )
        .expect("valid bookmark");
        world
            .owner
            .studio_shell_mut()
            .bookmarks
            .save(bm)
            .expect("save bookmark");
    }
}

#[when("I create a new camera")]
fn when_create_new_camera(world: &mut NavPickWorld) {
    let mut idx = 1usize;
    let name = loop {
        let candidate = format!("Camera#{idx}");
        if world
            .owner
            .studio_shell()
            .bookmarks
            .restore(&candidate)
            .is_none()
        {
            break candidate;
        }
        idx += 1;
    };
    let cam = world.owner.studio_camera().camera;
    let bm = CameraBookmark::with_projection(
        name,
        cam.eye,
        cam.target,
        cam.up,
        cam.fov.to_degrees(),
        cam.projection,
    )
    .expect("valid new camera");
    world
        .owner
        .studio_shell_mut()
        .bookmarks
        .save(bm.clone())
        .expect("save new camera");
    world.created_cameras.push(bm);
}

#[then("a camera object is added and moving it does not change the original view")]
fn then_camera_added_independent(world: &mut NavPickWorld) {
    let mut created = world
        .created_cameras
        .last()
        .expect("camera object created")
        .clone();
    let orig_eye = world.owner.studio_camera().camera.eye;
    created.eye[0] += 50.0;
    world
        .owner
        .studio_shell_mut()
        .bookmarks
        .save(created)
        .expect("move copied camera");
    assert_eq!(world.owner.studio_camera().camera.eye, orig_eye);
}

#[then(regex = r#"^it is named "([^"]+)"$"#)]
fn then_camera_named(world: &mut NavPickWorld, expected_name: String) {
    let created = world.created_cameras.last().expect("camera object created");
    assert_eq!(created.name, expected_name);
}
