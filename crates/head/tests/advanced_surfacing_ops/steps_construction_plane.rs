// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `construction-plane/construction-plane.feature` (#4248, #4261).

use super::{ActiveOptionModal, SurfacingOpsWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{
    ConstructionPlaneOptionsWindow, GuiAdvancedSurfacingAction, GuiConstructionPlaneMode,
};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::ConstructionPlaneAid;
use oblikovati_model::vec3;

#[given("an empty part")]
fn given_empty_part(world: &mut SurfacingOpsWorld) {
    let doc_id = world.active_doc_id();
    let features = world
        .owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("session")
        .snapshot()
        .work_geometry
        .features();
    assert!(
        features.is_empty(),
        "expected empty part, found {} features",
        features.len()
    );
}

#[when("I create a construction plane through three picked points")]
fn when_create_construction_plane_three_points(world: &mut SurfacingOpsWorld) {
    let p1 = [1.0, 2.0, 0.5];
    let p2 = [6.0, 2.0, 0.5];
    let p3 = [1.0, 5.0, 4.5];
    world.last_cplane_points = vec![p1, p2, p3];
    let name = world.construction_aids.next_plane_name();
    let plane =
        ConstructionPlaneAid::from_three_points(name, p1, p2, p3).expect("valid 3-pt plane");
    let idx = world.construction_aids.add_plane(plane.clone());
    world
        .construction_aids
        .set_active_plane(Some(idx))
        .expect("activate plane");
    world.last_cplane = Some(plane);

    // Also exercise DesktopOwner live construction-plane creation + promotion.
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionPlane(
            GuiConstructionPlaneMode::ThreePoint,
        ))
        .expect("owner create 3-pt construction plane");
}

#[then("a plane object passes through the three points and shows its own axes")]
fn then_plane_passes_through_three_points(world: &mut SurfacingOpsWorld) {
    let plane = world.last_cplane.as_ref().expect("construction plane");
    assert_eq!(world.last_cplane_points.len(), 3);
    for &pt in &world.last_cplane_points {
        let local = plane.world_to_local(pt);
        assert!(
            local[2].abs() < 1e-6,
            "point {pt:?} not on construction plane (z={})",
            local[2]
        );
    }
    let recipe = plane.frame.recipe();
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let z = plane.frame.normal();
    assert!((vec3::norm(x) - 1.0).abs() < 1e-9);
    assert!((vec3::norm(y) - 1.0).abs() < 1e-9);
    assert!((vec3::norm(z) - 1.0).abs() < 1e-9);
    assert!(vec3::dot(x, y).abs() < 1e-9);
    assert!(vec3::dot(x, z).abs() < 1e-9);
    assert!(vec3::dot(y, z).abs() < 1e-9);
    assert!(plane.show_name);
    let gui_state = world.owner.gui_command_state().expect("gui state");
    assert!(
        gui_state
            .advanced_surfacing
            .active_construction_plane
            .is_some()
    );
}

#[when("I open the Construction Plane option window")]
fn when_open_cplane_option_window(world: &mut SurfacingOpsWorld) {
    world.active_modal = Some(ActiveOptionModal::ConstructionPlane(
        ConstructionPlaneOptionsWindow::open_default(),
    ));
}

#[given("Creation type 3 Pt")]
fn given_creation_type_three_pt(world: &mut SurfacingOpsWorld) {
    world.cplane_mode = GuiConstructionPlaneMode::ThreePoint;
    world.last_cplane = None;
    world.prompt_line.clear();
}

#[when("I pick 0 0 0, 10 0 0 and 20 0 0")]
fn when_pick_collinear_points(world: &mut SurfacingOpsWorld) {
    assert_eq!(world.cplane_mode, GuiConstructionPlaneMode::ThreePoint);
    let before = world.construction_aids.planes().len();
    let name = world.construction_aids.next_plane_name();
    match ConstructionPlaneAid::from_three_points(
        name,
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [20.0, 0.0, 0.0],
    ) {
        Ok(plane) => {
            world.construction_aids.add_plane(plane.clone());
            world.last_cplane = Some(plane);
        }
        Err(err) => {
            assert!(
                err.contains("points are collinear"),
                "unexpected collinear error: {err}"
            );
            world.last_cplane = None;
            world.prompt_line = "points are collinear".into();
        }
    }
    assert_eq!(world.construction_aids.planes().len(), before);
}

#[then(r#"no plane is created and the prompt reads "points are collinear""#)]
fn then_no_plane_and_collinear_prompt(world: &mut SurfacingOpsWorld) {
    assert!(world.last_cplane.is_none());
    assert!(world.construction_aids.planes().is_empty());
    assert_eq!(world.prompt_line, "points are collinear");
}
